# orbit

A toy DNS resolver CLI/TUI tool for learning DNS, networking fundamentals, and idiomatic Rust.

## DNS resolution flow

Orbit sends an A-record query to the first IANA root server, follows its
referral to a TLD server, and prints the TLD response.

```plaintext
Orbit CLI
    -> extract hostname: example.com
    -> build A-record DNS query
    -> root server (198.41.0.4:53)
    <- root response with TLD nameservers and glue addresses
    -> send the same query to a TLD server
    <- TLD response
Orbit prints the TLD response
```

The next step is to follow the TLD server's referral to the domain's
authoritative server.

For DNS message, UDP exchange, and referral details, see
[`docs/dns.md`](docs/dns.md).

## Roadmap

- [x] Initialize Rust CLI with `clap`
- [x] Build DNS query messages and parse responses
- [x] Query a root server and print the response
- [x] Extract the TLD referral and query a TLD server
- [ ] Extract the authoritative referral and query its server
- [ ] Return the final answer to the user
- [ ] Cache successful answers according to their TTL
- [x] Add unit and integration tests along the way
- [ ] Add a Ratatui/Crossterm TUI

