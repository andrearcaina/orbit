use hickory_net::{
    runtime::TokioRuntimeProvider,
    udp::UdpClientStream,
    xfer::{DnsHandle, FirstAnswer},
};
use hickory_proto::{
    ProtoError,
    op::{DnsRequest, DnsRequestOptions, Message, MessageType, OpCode, Query},
    rr::{Name, RecordType},
};
use std::{error::Error, io};
use url::Url;

pub struct Resolver {
    server: String,
}

impl Resolver {
    pub fn new() -> Self {
        Resolver {
            server: hickory_proto::ROOTS[0].to_string(),
        }
    }

    pub async fn resolve(&self, input: &str) -> Result<String, Box<dyn Error>> {
        // first thing to do is to extract domain and parse it
        let domain = Self::domain_from_input(input)?;
        // then, send the domain to build a DNS query for it
        // so far it uses the record type A
        // TODO: add a flag to specify the record type, defaulting to A
        let query = Self::build_a_query(&domain)?;
        // afterwards, send the query (vector) to a root server and wait for the response
        // TODO: can rotate through the root servers (if one times out), but for now just use the first one
        let response = self.query_server(&query).await?;

        // return a formatted string with the built DNS query, root server used, and response from the server
        Ok(format!(
            "Built a {}-byte DNS query for {} using server {}, and received response: \n\n{}",
            query.len(),
            domain,
            self.server,
            *response,
        ))
    }

    fn domain_from_input(input: &str) -> Result<String, Box<dyn Error>> {
        if input.contains("://") {
            return Ok(Url::parse(input)?
                .host_str()
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "URL has no hostname"))?
                .to_owned());
        }

        Ok(input.trim_end_matches('.').to_owned())
    }

    fn build_a_query(domain: &str) -> Result<Vec<u8>, ProtoError> {
        let name = Name::from_ascii(domain)?;
        let mut message = Message::new(0x1234, MessageType::Query, OpCode::Query);
        message.add_query(Query::query(name, RecordType::A));

        message.to_vec()
    }

    async fn query_server(
        &self,
        query: &[u8],
    ) -> Result<hickory_proto::op::DnsResponse, Box<dyn Error>> {
        let server = format!("{}:53", self.server).parse::<std::net::SocketAddr>()?;
        let client = UdpClientStream::builder(server, TokioRuntimeProvider::default()).exchange();
        let message = Message::from_vec(query)?;
        let request = DnsRequest::new(message, DnsRequestOptions::default());
        let response = client.send(request).first_answer().await?;

        Ok(response)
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
            "example.com"
        );
    }

    #[test]
    fn accepts_domain_and_removes_trailing_dot() {
        assert_eq!(
            Resolver::domain_from_input("example.com.").unwrap(),
            "example.com"
        );
    }

    #[test]
    fn rejects_url_without_hostname() {
        let error = Resolver::domain_from_input("file:///tmp/example").unwrap_err();
        assert_eq!(error.to_string(), "URL has no hostname");
    }
}
