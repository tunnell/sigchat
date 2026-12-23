# sigchat

The program. To build and run it, follow
[BUILDING.md](../../BUILDING.md). How it works with the other crates is in
[docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).

| File | What it holds |
|---|---|
| `main.rs` | The main loop, the screens, sending and receiving as the user sees them, the wipe |
| `lib.rs`, `api.rs` | Wrappers around the chat library and the dialogs; message numbers |
| `store.rs`, `dialogue.rs` | The messages in memory and the conversation list made from them |
| `msgreq.rs` | Message requests: which senders are accepted |
| `clock.rs` | The check of the clock at start |
| `log_filter.rs` | What reaches the serial log |
| `convert.rs` | Conversion between stored and displayed messages; not used yet |

Cargo features:

| Feature | Effect |
|---|---|
| `hosted` or `precursor` | The target. One of the two is needed. |
| `pddb-real` | Stores in the PDDB. Without it, everything is in memory only. |
| `link-uri-uart` | Prints the link address, the text inside the QR code, to the log, for automated linking. |
| `verbose-pii` | Prints message text, names, whole identifiers and typed keys to the log; see [The serial log](../../docs/ARCHITECTURE.md#the-serial-log). |
| `verbose-upstream-logs` | Also prints the info lines of the Signal libraries. Has no effect in hosted mode, where they are not filtered. |

The screen texts are in `locales/i18n.json` at the top of the repository
and, for many dialogs, in `main.rs`.
