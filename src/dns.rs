use hickory_net::{
    runtime::TokioRuntimeProvider,
    udp::UdpClientStream,
    xfer::{DnsHandle, FirstAnswer},
};
use hickory_proto::{
    ProtoError,
    op::{DnsRequest, DnsRequestOptions, DnsResponse, Message, MessageType, OpCode, Query},
    rr::{DNSClass, Name, RData, RecordType},
};
use std::{
    error::Error,
    io,
    net::{IpAddr, SocketAddr},
};
use url::Url;

pub struct Resolver {
    root_server: IpAddr,
}

impl Resolver {
    pub fn new() -> Self {
        Resolver {
            root_server: hickory_proto::ROOTS[0],
        }
    }

    pub async fn resolve(&self, input: &str) -> Result<String, Box<dyn Error>> {
        // first thing to do is to extract domain and parse it (then convert it to a Name)
        let domain = Self::domain_from_input(input)?;
        // then, send the domain to build a DNS query for it
        // so far it uses the record type A
        // TODO: add a flag to specify the record type, defaulting to A
        let query = Self::build_a_query(&domain)?;
        // afterwards, send the query (vector) to a root server and wait for the response
        // TODO: can rotate through the root servers (if one times out), but for now just use the first one
        let root_response = Self::query_server(self.root_server, &query).await?;

        let tld_server = match Self::find_tld_server(&domain, &root_response)? {
            Some(server) => server,
            None => return Ok(root_response.to_string()),
        };

        let tld_response = Self::query_server(tld_server, &query).await?;
        Ok(tld_response.to_string())
    }

    fn domain_from_input(input: &str) -> Result<Name, Box<dyn Error>> {
        if input.contains("://") {
            let url = Url::parse(input)?;
            let hostname = url.host_str().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "URL has no hostname")
            })?;
            return Ok(Name::from_ascii(hostname)?);
        }

        Ok(Name::from_ascii(input.trim_end_matches('.'))?)
    }

    fn build_a_query(name: &Name) -> Result<Vec<u8>, ProtoError> {
        let mut message = Message::new(0x1234, MessageType::Query, OpCode::Query);
        message.add_query(Query::query(name.clone(), RecordType::A));

        message.to_vec()
    }

    async fn query_server(server: IpAddr, query: &[u8]) -> Result<DnsResponse, Box<dyn Error>> {
        let server = SocketAddr::new(server, 53);
        let client = UdpClientStream::builder(server, TokioRuntimeProvider::default()).exchange();
        let message = Message::from_vec(query)?;
        let request = DnsRequest::new(message, DnsRequestOptions::default());
        let response = client.send(request).first_answer().await?;

        Ok(response)
    }

    fn find_tld_server(domain: &Name, response: &Message) -> io::Result<Option<IpAddr>> {
        let mut nameservers = Vec::new();
        for record in &response.authorities {
            if record.dns_class != DNSClass::IN
                || record.name.num_labels() != 1
                || !record.name.zone_of(domain)
            {
                continue;
            }

            if let RData::NS(nameserver) = &record.data {
                nameservers.push(&nameserver.0);
            }
        }

        if nameservers.is_empty() {
            return Ok(None);
        }

        let mut ipv6_fallback = None;
        for record in &response.additionals {
            if record.dns_class != DNSClass::IN || !nameservers.contains(&&record.name) {
                continue;
            }

            match record.data {
                RData::A(address) => return Ok(Some(IpAddr::V4(address.0))),
                RData::AAAA(address) => {
                    ipv6_fallback.get_or_insert(IpAddr::V6(address.0));
                }
                _ => {}
            }
        }

        ipv6_fallback
            .map(Some)
            .ok_or_else(|| io::Error::other("root referral has no TLD nameserver glue address"))
    }
}

impl Default for Resolver {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_hostname_from_url() {
        assert_eq!(
            Resolver::domain_from_input("https://example.com/docs").unwrap(),
            Name::from_ascii("example.com").unwrap()
        );
    }

    #[test]
    fn accepts_domain_and_removes_trailing_dot() {
        assert_eq!(
            Resolver::domain_from_input("example.com.").unwrap(),
            Name::from_ascii("example.com").unwrap()
        );
    }

    #[test]
    fn rejects_url_without_hostname() {
        let error = Resolver::domain_from_input("file:///tmp/example").unwrap_err();
        assert_eq!(error.to_string(), "URL has no hostname");
    }
}
