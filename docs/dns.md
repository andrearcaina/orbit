# DNS notes

Orbit uses Hickory for DNS encoding, decoding, and UDP. Orbit chooses which
nameserver to query.

## Building a DNS query: `build_a_query`

Orbit creates a Hickory `Message` for an IPv4 (`A`) lookup.

### Header

Every DNS message starts with a 12-byte header containing six 16-bit fields:

- `ID`: identifies the query (`0x1234` in Orbit);
- `Flags`: describe the message;
- `QDCOUNT`: number of questions;
- `ANCOUNT`, `NSCOUNT`, and `ARCOUNT`: counts for the response sections.

### Question

The question contains the domain, record type, and class. Orbit uses:

```text
QTYPE   = 1  (A, IPv4)
QCLASS  = 1  (IN, Internet)
```

DNS encodes `example.com` as length-prefixed labels:

```text
07 example 03 com 00
```

Hickory serializes the `Message` with `message.to_vec()`. The result is the
DNS query as `Vec<u8>`.

## Sending a DNS query: `query_server`

Orbit starts with the first IANA root-server address and sends the query to
UDP port 53. `query_server` parses the bytes into a Hickory `Message`, wraps it
in a `DnsRequest`, and sends it through `UdpClientStream`. Hickory parses the
response into a `DnsResponse`.

## Following the root referral

The root response normally contains `NS` records for the `.com` delegation in
its authority section. Its additional section may contain the addresses of
those nameservers. These addresses are called glue records.

### Finding the TLD server: `find_tld_server`

`find_tld_server` reads the root response and:

1. finds the relevant `NS` records;
2. matches them to additional `A` or `AAAA` records;
3. returns the first IPv4 address, or an IPv6 address if no IPv4 exists.

It returns `None` when there is no referral and an error when a referral has no
usable address. Orbit sends the original query to the selected TLD server.

## Next step: query the authoritative server

For `example.com`, the TLD response normally contains a delegation for
`example.com.` in its authority section. The next milestone is to read
that delegation, find an address for one of its nameservers, and send the
original query there. When the referral has no usable glue, Orbit will
need to resolve a nameserver's hostname before it can query that server.
Returning the final answer to the caller is the following Roadmap item.
