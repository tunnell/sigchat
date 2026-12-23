# Crates

sigchat is one program, built from five crates. Four of them are
libraries that only `sigchat` uses.

| Crate | What it is for |
|---|---|
| [sigchat](sigchat/) | The program: screens, keys, message requests, the clock check, the log filter. Draws with the chat library of xous-core. |
| [xous-signal-worker](xous-signal-worker/) | The thread that runs presage: linking, receiving, sending, retries. |
| [xous-net-bridge](xous-net-bridge/) | TLS, HTTP and WebSocket over blocking sockets, in the form libsignal-service asks for. Holds Signal's root certificates. |
| [presage-store-pddb](presage-store-pddb/) | Storage: presage's storage traits, written against the PDDB. |
| [xous-pddb-ipc](xous-pddb-ipc/) | A small client for the PDDB service. |

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) explains how they work
together, why they are separate, what is stored and what is trusted.
The changed versions of presage and the other libraries are not in this
repository; see [docs/FORKS.md](../docs/FORKS.md).
