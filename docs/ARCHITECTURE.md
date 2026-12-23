# Architecture

For someone who wants to read or change the code: the processes and
crates, how a message travels, what is stored, and what you trust when
you run sigchat.

## Processes

Xous is a microkernel: the network, the screen and the storage are
separate processes that answer messages. sigchat is one more process
beside them. Its crates, the Signal libraries and the TLS library are
all linked into it, so a fault in any of them is a fault in the process
that holds the account's keys.

The Signal libraries are three, one on top of the other. libsignal,
Signal's own, does the cryptography of the protocol.
libsignal-service-rs, whose crate is called libsignal-service, speaks to
Signal's servers. presage uses both to act as a client: it links,
receives, sends, and stores the results.

In the diagram, `gam` is the service through which apps draw on the
screen and get keys, `modals` shows dialogs, and `trng` hands out random
numbers from the hardware. A `Cmd` is an order from the main thread to
the worker, and an `Event` is what the worker reports back.

```
  sigchat process                             Xous services
  +--------------------------------------+
  | main thread: screens, keys           |--- gam, modals     screen, dialogs
  |     Cmd down, Event up               |
  | worker thread: presage, libsignal    |--- pddb            encrypted storage
  |     frames, HTTP requests            |--- trng            random numbers
  | network threads: WebSocket, TLS      |--- net, dns        TCP/IP, names, time
  +--------------------------------------+
         every thread                      --- log             serial log
```

TLS ends inside sigchat. The network services see two things in the
clear: the names of the servers, and the time request of the
[clock check](#the-clock) with its answer. Everything else that sigchat
sends and receives passes through them encrypted.

In hosted mode the same processes run as programs on Linux.

## Crates

The five crates are `sigchat`, `xous-signal-worker`, `xous-net-bridge`,
`presage-store-pddb` and `xous-pddb-ipc`;
[crates/README.md](../crates/README.md) has a table of what each is for.
They all run in the sigchat process. The split is for reading and
testing, not for protection:

- The user interface is synchronous and must not wait for the network,
  while presage is async. So presage has a thread of its own, and the
  interface reaches it only through the types `Cmd` and `Event`
  (`xous-signal-worker/src/cmd.rs`).
- Storage and network are behind traits that presage and
  libsignal-service define, so each can be tested without a device.
- `xous-pddb-ipc` spares the store a dependency on xous-core's `pddb`
  crate and all that it pulls in. `sigchat` itself does use that crate.

[FORKS.md](FORKS.md) says what is changed in the Signal libraries and in
the kernel fork, xous-core.

## An incoming message

1. A reader thread (`xous-net-bridge/src/ws_pump.rs`) takes a frame from
   the TLS connection to `chat.signal.org` and puts it in a channel.
2. libsignal-service decodes the envelope and acknowledges it to the
   server. This happens before the message is decrypted or stored, so a
   crash at this point can lose it.
3. presage has libsignal decrypt it, writes it to the PDDB, and passes
   it on.
4. The worker (`process_received` in `xous-signal-worker/src/lib.rs`)
   reduces it to sender, text and time and sends an `Event::Message`.
   Content without text, such as a reaction, stops here.
5. A small thread in `sigchat` queues the event and wakes the main loop.
6. The main loop (`handle_worker_event`, `deliver_message`) shows it. If
   the sender's name is not known yet, the message is held for up to
   five seconds while the profile is fetched. A sender you have not
   accepted goes to the message requests.

The main loop keeps the five newest messages in memory, and up to five
for each open message request. It never reads older ones back from the
PDDB.

## An outgoing message

1. Enter in a conversation reaches `handle_compose`. The message is
   shown as "sending", and a `Cmd::SendMessage` goes to the worker.
2. The worker calls presage. For a first message to someone,
   libsignal-service fetches that person's prekeys, public keys left on
   the server so that others can write first, and starts a session.
   libsignal encrypts.
3. A writer thread sends the result over the WebSocket. The reader and
   the writer share one connection behind a lock. The reader holds the
   lock while it waits for a frame, for five seconds at most, so a send
   can wait about that long.
4. When the server accepts the message, presage writes it to the PDDB and
   the display changes to "sent". A delivery receipt changes it to
   "delivered".

If the connection closes during a send, the worker tries up to six
times, with growing pauses. If the last attempt fails the same way, it
waits 30 seconds for a delivery receipt before it reports "NOT SENT".
Any other error is reported at once.

## What is stored

Everything sigchat keeps is in the PDDB, which encrypts it; sigchat adds
no encryption of its own. `<id>` is `aci` or `pni`, the two identities
of a Signal account: `aci` stands for the account itself, `pni` for its
phone number.

| Dictionary | Keys | Content |
|---|---|---|
| `signal.state` | `registration`, `aci_identity_key_pair`, `pni_identity_key_pair`, `sender_certificate`, `master_key` | The account: phone number, identifiers, server password, private identity keys |
| `signal.protocol.<id>.session` | the contact | Session state |
| `signal.protocol.<id>.identity` | contact and device number | Contacts' identity keys |
| `signal.protocol.<id>.prekey_bundle` | `all` | One-time prekeys |
| `signal.protocol.<id>.signed_prekey`, `.kyber_prekey`, `.kyber_meta` | numbers | The other prekeys and their use |
| `signal.protocol.<id>.sender_key` | sender, device and distribution | Group keys |
| `signal.threads.<hash>` | time sent, in hexadecimal | Messages, one dictionary for each conversation |
| `signal.contacts`, `signal.profile_keys` | account identifier | Names, numbers, profile keys |
| `signal.profiles`, `signal.profile_avatars` | a hash | Profiles and pictures |
| `signal.groups`, `signal.group_avatars` | the group's master key | Groups and pictures |
| `signal.sticker_packs` | pack identifier | Sticker packs that your phone announces |
| `signal.request_state` | account identifier, or one derived from the group's master key | One letter: pending, accepted or rejected |
| `sigchat.dialogue` | conversation identifier | An empty record for each conversation or screen opened, made by the chat library; no messages |

When you change this:

- Session state is kept in memory first. It is written after a successful
  send and when the server says that its queue is empty, not after each
  message received.
- During a send, writes are collected and made at the end, or dropped if
  the send fails.
- "Wipe and quit" deletes all of the above except `signal.sticker_packs`.
- Without the feature `pddb-real`, and also if the PDDB service cannot be
  reached at start, the store is in memory only and is gone when the app
  ends.

## Trust

### The connection

TLS is rustls 0.22.4, with version 0.17.7 of ring as ported by the Xous
project. TLS 1.2 and 1.3 are accepted.

For every Signal server sigchat accepts only the two root certificates
in `xous-net-bridge/certs/signal-production.pem`, not the public
certificate authorities:

- Signal's RSA root of 2022, valid to January 2032.
- Signal's Ed25519 root of June 2026, valid to June 2036.

In December 2026 Signal's own library began to trust a third root, with
a post-quantum key (ML-DSA-87). sigchat leaves it out because rustls
0.22.4 with ring cannot verify such signatures. If Signal's servers move
to that root alone, sigchat stops connecting until its TLS library is
replaced. Which root the servers use today has not been checked.

### Contacts' identity keys

sigchat trusts the first identity key it sees for a contact, as Signal's
apps do. When that key changes, it accepts and stores the new one and
tells you nothing. The setting is `OnNewIdentity::Trust` in
`presage-store-pddb/src/lib.rs`. A changed key usually means a new phone,
but it is also what happens when someone, the server included, gets
between you and the contact. No screen shows or compares safety numbers.

### The clock

TLS needs the right time to judge certificates, and messages carry the
device's time, so at each start on the device `sigchat/clock.rs` checks
the system clock against a time server whose answer is not authenticated;
[FAQ.md](../FAQ.md#why-does-sigchat-ask-change-the-clock) says what it
changes and when it asks.

### The serial log

The device writes a log to its serial port, in clear text. By default
the sigchat process writes:

- when a message was sent or received, its direction and its length
- the last four characters of account identifiers, phone numbers and
  usernames
- names of PDDB dictionaries, sizes, times, durations and errors
- the servers contacted and the start of each request path

It does not write message text, contacts' names, the device name, typed
keys or the link address, the text inside the QR code. Where a text would
stand, the log has its length.

Someone who reads the log still learns when you write and how much.

- The feature `verbose-pii` puts back the text, contacts' names, the
  device name, whole identifiers and typed keys. The feature
  `link-uri-uart`, made for automated tests, prints the link address. Use
  neither in a build for yourself.
- The filter for typed keys, for identifiers inside error texts and for
  the Signal libraries' own messages (`sigchat/log_filter.rs`) works only
  on the device. A hosted run prints typed keys in its terminal.
- It covers only the sigchat process. The keyboard service logs keys that
  are typed in over the serial port, the unlock PIN included, and, with
  the Braille layout, every key pressed.

### Everything else

- libsignal for the protocol, and the forks in [FORKS.md](FORKS.md).
- Xous and the hardware, which supply the random numbers (the `trng`
  service) and the PDDB's encryption.
- Signal's server, for delivery. It sees your account, your network
  address and when you connect, but not what you write.
