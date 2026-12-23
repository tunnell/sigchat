# xous-net-bridge

The network layer. libsignal-service's fork defines an `HttpClient`
interface; `SyncHttpClient` implements it with std sockets, rustls and
tungstenite. The versions and the trusted certificates are described in
[docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).

- `src/http.rs` starts a thread and opens a connection for each request.
- `src/ws_pump.rs` gives each WebSocket a reader and a writer thread and
  connects them to async code by channels. tungstenite cannot read and
  write at once, so the two threads share it behind a lock. The socket's
  read timeout of five seconds is what lets the writer in.
- `src/tls.rs` builds the TLS configuration. `webpki_roots` (the public
  authorities) and `signal_staging_roots` are not used by sigchat; the
  first serves tests and an example.
- `certs/` holds Signal's root certificates.
