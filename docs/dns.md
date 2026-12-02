# DNS notes

Orbit is a learning project for understanding how a DNS resolver works at a
low and high level.

The implementation uses Hickory, a library that provides DNS message encoding,
decoding, and network transport. I chose not to implement those pieces myself,
and instead document how they work at the low level while using Hickory in the
code.

## Building a DNS query: `build_a_query`

Orbit currently constructs one DNS query for an IPv4 (`A`) record (more record
types may be added later). On the wire, a DNS message is a sequence of bytes
with a header followed by one or more sections. The code in Orbit represents that
message with Hickory's `hickory_proto::op::Message` type, then serializes it
into bytes before sending it.

### Create the message header

The header is always 12 bytes and contains six 16-bit fields.

- `ID` identifies the request and should be copied into the response.
- `Flags` describe whether the message is a query or response and whether it
  was truncated, authoritative, or recursive.
- `QDCOUNT` is the number of questions.
- `ANCOUNT`, `NSCOUNT`, and `ARCOUNT` count answers, authority records, and
  additional records.

`Message::new` creates this header. Orbit uses transaction ID `0x1234` for now;
production resolvers generate a random ID for every query.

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

Orbit uses the first address in Hickory's IANA root-server list and connects to
UDP port 53.

`query_server` receives the serialized query bytes, parses them back into a
Hickory `Message`, and wraps that message in a `DnsRequest`. The
`UdpClientStream` sends the request and waits for a response. Hickory then parses the
received bytes into a `DnsResponse`, including its header, question, and
resource-record sections.

Orbit currently prints the complete response. It does not yet inspect those
records to choose the next nameserver.

TODO: add more once Orbit goes to the next part (sending to appropriate TLD server)
