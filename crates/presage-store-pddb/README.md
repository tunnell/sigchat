# presage-store-pddb

presage's storage traits, written against the PDDB. The list of
dictionaries and keys is in
[docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md), "What is stored".

- `src/state.rs`, `src/content.rs` and `src/protocol/` implement the
  traits: account, messages and contacts, protocol keys and sessions.
- They write through the trait `KvBackend`. `PddbBackend` is the real one
  and needs the feature `pddb-backend`; `MockBackend` keeps everything in
  memory, for tests and for builds of sigchat without `pddb-real`.
- `BufferingBackend` collects the writes of one send.
- `src/redact.rs` has the functions that shorten identifiers and texts
  for the log. The other crates use them too.

A linked device holds data in these formats. A change to a dictionary
name, a key or an encoding has to read what is already there, or users
must link again.
