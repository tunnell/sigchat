# sigchat

sigchat is an unofficial Signal client for the
[Precursor](https://www.crowdsupply.com/sutajio-kosagi/precursor), an
open-hardware handheld that runs the
[Xous](https://github.com/betrusted-io/xous-core) operating system. It
joins your Signal account as a linked device, as Signal Desktop does,
and sends and receives text messages. Your phone remains the primary
device. To run it you build a Xous image yourself and flash it to the
device.

This is version 1.0.0. It is a prototype. It has had no independent
security review, and in several ways it protects you less than Signal's
own apps do; the [Security](#security) section lists them. Signal
neither makes nor supports it.

## Why it exists

A Precursor is built so that its owner can inspect what it runs.
sigchat tries to extend that to a messenger: a Signal client in which
the part that is new is small enough for one person to read.

It does not implement the Signal protocol. The protocol and its
cryptography come from Signal's own
[libsignal](https://github.com/signalapp/libsignal), reached through
the Whisperfish project's
[presage](https://github.com/whisperfish/presage) and
[libsignal-service-rs](https://github.com/whisperfish/libsignal-service-rs).

What sigchat adds is in five crates of its own, about 14,000 lines of
Rust, tests included. They contain three things: storage in the PDDB,
the Precursor's encrypted storage; a network layer that works without
tokio, the usual Rust async runtime; and the user interface.

sigchat also needs changes to four other projects, listed under
[Changed dependencies](#changed-dependencies). And the code beneath it
is not small: with everything it depends on, the program is built from
about 350 crates.

## What works

Seen on a Precursor on 23 December 2026, in test runs read from the
device's serial log with nobody at the screen. The last two runs used
this version's code, and for one of them the image was built from an
empty home directory as [BUILDING.md](BUILDING.md) says. Only documents
and workflow files have changed since.

- sigchat kept the link to an account that a build from September had
  stored. The device was not linked again.
- In a conversation of twenty text messages, ten each way, every one
  arrived, in order, and was drawn in its conversation. A message to
  the device took between 6 and 17 seconds, a message from it between
  5 and 11 seconds to reach the other account.
- Nearly every message from the device went out twice, nine of ten in
  one run and ten of ten in the next: the first attempt failed and
  sigchat sent the message again; see
  [What does not work](#what-does-not-work).
- At start sigchat compared the device's clock with a time server and
  found it right.
- The serial log held nothing of the messages' text, and no account
  identifier or phone number in full.

Seen on 7 September and 11 November 2026 with earlier, unreleased
builds, and not tried again since:

- Linking to your account as a second device.
- Starting a conversation by account identifier, the long code Signal
  gives every account. Usernames can be entered too, but that has not
  been tried on the device.
- Accepting a first message from someone new.

By the source, messages sent to a group are shown and cannot be
answered. "By the source" means read in the source, not seen on a
device.

Three things have only unit tests behind them, because the test device
gave no occasion for them. If you remove the Precursor under Linked
devices on your phone, sigchat says after a few minutes that
[Signal refuses it](FAQ.md#what-does-signal-refuses-this-device-mean).
When it starts and finds the clock far off, it
[asks before it changes it](FAQ.md#why-does-sigchat-ask-change-the-clock),
because with such a clock it cannot connect to Signal. And after a long
time without network it goes on trying, every two minutes.

## What does not work

- History. sigchat shows only the five most recent messages, counted
  across all conversations, and by the source starts with an empty list
  after a restart. The messages themselves stay in the PDDB.
- A first message from someone who has only your phone number does not
  arrive. Once you have written to that person, their messages do.
- A message is often sent twice. On the test device the first attempt
  of nearly every send failed and sigchat repeated it. The copy has the
  same time stamp, and Signal's own apps appear to discard such a copy;
  that was not tried, and other clients may show the message twice.
- Disappearing messages: sigchat ignores the timer (see
  [Security](#security)).
- Anything but text: attachments, voice notes, stickers, reactions,
  stories and calls.
- Typing indicators and read receipts, shown or sent.
- Finding someone by phone number, because the Signal service for that
  needs a library that does not build for the Precursor's processor.
- Registering a new account. sigchat can only be linked to an account
  that a phone already has, and it holds one account.

## Security

What sigchat relies on:

- The Signal protocol code is libsignal v0.91.0, unchanged. Signal says
  of that library: "Use outside of Signal is unsupported." The
  curve25519-dalek crate beneath it is a fork; see
  [Changed dependencies](#changed-dependencies).
- Keys and session state are kept in the PDDB, which your unlock PIN
  opens when the device starts.
- Connections to Signal's servers accept only two root certificates,
  both Signal's own, and not the public certificate authorities.

Known weaknesses:

- By the source, sigchat accepts a contact's new identity key and tells
  you nothing. Signal's apps show that the safety number has changed.
  sigchat cannot show or compare safety numbers at all.
- Every message you send or receive is written to the PDDB and stays
  there, disappearing messages included. Apart from messages that the
  sender deletes for everyone, only a wipe removes them: "Wipe and
  quit" in the F1 menu, or linking again after Signal has refused the
  device. A wipe also removes the link from the device; remove it on
  your phone as well.
- Whoever has the unlocked device, or the device and its unlock PIN, has
  the account's keys and can read and send as you. The remedy is to
  remove the device under Linked devices in Signal on your phone.
  Messages already on the device stay readable.
- The time server's answer in the clock check is not authenticated, so
  whoever controls the network can choose the time it offers;
  [FAQ.md](FAQ.md#why-does-sigchat-ask-change-the-clock) says within
  which limits, and when sigchat asks you first.
- sigchat writes a log to the serial port, and whoever reads it learns
  when you write and how much; [The serial
  log](docs/ARCHITECTURE.md#the-serial-log) says what else it holds.
- The changes sigchat makes to other projects, listed below, have had
  no independent review either.
- Signal does not support unofficial clients, and a change to its
  servers can break sigchat without notice. The Signal libraries it
  uses date from April 2026.

Use sigchat to experiment, not for conversations that matter.

To report a vulnerability, use "Report a vulnerability" on the Security
tab of this repository. If that is not available, open an issue that
says only "security contact requested". Do not put details in a public
issue.

## Before you try it

You can try sigchat without a Precursor. In hosted mode Xous and
sigchat run as ordinary programs on Linux, with the display in a
window. It links your real account all the same, and the account's keys
are then [unprotected on the computer](BUILDING.md#hosted-mode). Remove
the linked device on your phone when you are done.

To run it on the device you need a Precursor, a phone with Signal on it,
a 2.4 GHz Wi-Fi network, and a Linux computer with about 30 GB of free
disk. All device tests so far used one Precursor of the hardware
revision PVT2; other revisions have not been tried. A Raspberry Pi with
the debug board, an add-on that connects the Pi to the Precursor's debug
connector, is the better way to flash; a USB cable alone will also do.
Linking takes one of the five linked-device places of your account.

There is no ready-made image. You build one, and flashing it replaces
the Precursor's system software and every app, the password manager
included; BUILDING.md lists
[what is replaced and what is not](BUILDING.md#what-the-image-contains-and-replaces).
An interrupted flash of this image can be repeated, but an interrupted
write of the loader, which starts the system, or of the gateware, the
configuration of the main chip, can need a JTAG adapter, a tool wired to
the chip itself; the updater for the stock system writes those two as
well, as [If the flash fails](BUILDING.md#if-the-flash-fails) explains.

[BUILDING.md](BUILDING.md) goes from a clean machine to a linked
device, by way of hosted mode and the Renode emulator. It also says
what to do [before you flash](BUILDING.md#before-you-flash), a backup
included, and [how to go back](BUILDING.md#going-back).

## Changed dependencies

sigchat needs changed versions of four projects. For each it uses a
fork, kept under [github.com/tunnell](https://github.com/tunnell): the
original at a fixed commit plus a few commits, about 30 in the case of
xous-core.

| Project | What is changed, and why |
|---|---|
| xous-core, the operating system | Network fixes, without which sigchat cannot reach Signal's servers reliably, and a fix for a crash when Wi-Fi drops. Additions to the chat screen library and to the build, without which it does not compile. |
| presage | Runs without tokio, which does not build for Xous. |
| libsignal-service-rs | Uses sigchat's own network code in place of reqwest and tokio, and allows for a slow connection and slow flash memory. |
| curve25519-dalek | The Xous project's fork, plus one module copied unchanged from Signal's fork. libsignal needs it. |

libsignal itself is not changed.

[docs/FORKS.md](docs/FORKS.md) says what the commits in each fork
change, links to a comparison of each fork with its original, and
records what has been offered upstream.

## Documentation

- [BUILDING.md](BUILDING.md): building, hosted mode, Renode, flashing,
  linking.
- [FAQ.md](FAQ.md): common questions.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): how sigchat is built
  up, and what it trusts.
- [crates/README.md](crates/README.md): what each of the five crates
  does.
- [tests/README.md](tests/README.md): how sigchat is tested and what a
  release has to pass.

## Contributing

Pull requests go to `main`. [CONTRIBUTING.md](CONTRIBUTING.md) says how
issues, pull requests and commit messages should read.
[BUILDING.md](BUILDING.md) is the place to start; its sections up to
"Build and unit tests" need no Precursor. Bugs and ideas go to the
[issue tracker](https://github.com/betrusted-io/sigchat/issues).

Code written with an agent is welcome if you can explain it. Text
written by one is not, except in a collapsed block of the pull request
description, because people have to be able to audit this client;
[CONTRIBUTING.md](CONTRIBUTING.md#ai-assisted-work) has the rule.

## Licence

sigchat's own source is offered under AGPL-3.0-only or Apache-2.0, at
your choice (`SPDX-License-Identifier: AGPL-3.0-only OR Apache-2.0`).
The texts are in [LICENSE-AGPL](LICENSE-AGPL) and
[LICENSE-APACHE](LICENSE-APACHE).

A built sigchat contains libsignal, which Signal licenses under
AGPL-3.0, so the AGPL applies to the program as a whole. The Apache-2.0
option is there so that parts of sigchat that do not depend on
libsignal can be reused in other Xous projects.

## Earlier work

The sigchat code of 2023 and 2024 is kept on the branch
[legacy](https://github.com/betrusted-io/sigchat/tree/legacy) of this
repository. The releases v0.1 to v0.4 are in the
[earlier repository](https://github.com/tunnell/xous-app-signal/releases).
