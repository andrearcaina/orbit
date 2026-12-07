# DNS notes

Orbit uses Hickory to encode DNS queries, decode responses, and handle UDP.
Orbit decides which nameserver to query next.

## Building a DNS query: `build_a_query`

Orbit builds a query for an IPv4 (`A`) record using Hickory's
`hickory_proto::op::Message` type. On the wire, the message starts with a
header followed by the question and any other sections.

### Create the message header

The header is always 12 bytes and contains six 16-bit fields.

- `ID` identifies the request and should be copied into the response.
- `Flags` describe whether the message is a query or response and whether it
  was truncated, authoritative, or recursive.
- `QDCOUNT` is the number of questions.
- `ANCOUNT`, `NSCOUNT`, and `ARCOUNT` count answers, authority records, and
  additional records.

`Message::new` creates this header. Orbit sets the transaction ID to `0x1234`
when it builds the message.

### Add the question

The question contains a domain name, a record type, and a record class. Orbit
asks for an `A` record in the `IN` class.

Domain names are encoded as length-prefixed labels, ending in a zero byte. For
example, `example.com` is encoded conceptually as:

```text
07 example 03 com 00
```

The question then contains two 16-bit values:

```text
QTYPE   = 1  (A, IPv4 address)
QCLASS  = 1  (IN, Internet)
```

Hickory performs this encoding when `build_a_query` serializes the `Message`
with `message.to_vec()`. The result is the complete DNS query as a `Vec<u8>`.

## Sending a DNS query: `query_server`

Orbit starts with the first address in Hickory's IANA root-server list.
`query_server` sends each query to the selected server on UDP port 53.

`query_server` receives the serialized query bytes, parses them back into a
Hickory `Message`, and wraps that message in a `DnsRequest`. The
`UdpClientStream` sends the request and waits for a response. Hickory then parses the
received bytes into a `DnsResponse`, including its header, question, and
resource-record sections.

## Following the root referral

For `example.com`, the root server normally returns a referral for `com.`.
The authority section lists the `NS` records for that zone. Those records
name the TLD servers. The additional section can include their addresses,
called glue records.

Orbit matches the names from the referral to `A` or `AAAA` records in the
additional section. It picks the first matching IPv4 address, or the first
matching IPv6 address if there is no IPv4 glue. It sends the original
`example.com` query to that address and prints the TLD response. If the root
returns a referral without matching glue, Orbit reports an error. If the
root returns a terminal response, such as `NXDOMAIN`, Orbit prints it directly.

## Next step: query the authoritative server

For `example.com`, the TLD response normally contains a delegation for
`example.com.` in its authority section. The next milestone is to read
that delegation, find an address for one of its nameservers, and send the
original query there. When the referral has no usable glue, Orbit will
need to resolve a nameserver's hostname before it can query that server.
Returning the final answer to the caller is the following Roadmap item.
