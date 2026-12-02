# orbit

A toy DNS resolver CLI/TUI tool for learning DNS, networking fundamentals, and idiomatic Rust.

## DNS resolution flow

(will be updated)

The current implementation builds an A-record query, sends it to the first IANA root server, and prints the complete response:

```plaintext
Orbit CLI
    -> extract hostname: example.com
    -> build A-record DNS query
    -> root server (198.41.0.4:53)
    <- DNS response (answers, authorities, additionals)
Orbit prints the response
```

The next stages are to follow referrals from the root server to the relevant 
TLD server and then to the domain's authoritative server.

For the low-level DNS message and UDP exchange details, see
[`docs/dns.md`](docs/dns.md).

## Roadmap

- [x] Initialize Rust CLI with `clap`
- [x] Build DNS query messages and parse responses
- [x] Query a root server and print the response
- [ ] Extract the TLD referral and query a TLD server
- [ ] Extract the authoritative referral and query its server
- [ ] Return the final answer to the user
- [ ] Cache successful answers according to their TTL
- [x] Add unit and integration tests along the way
- [ ] Add a Ratatui/Crossterm TUI

