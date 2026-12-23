# Testing sigchat

There are four ways to test a change. They differ in how long they take
and how much of the real system they include.

| | What runs | Time | What it does not show |
|---|---|---|---|
| Unit tests | the logic of the crates, as ordinary Rust tests on your computer | seconds, once built | anything between processes: the screen, the PDDB (the Precursor's encrypted storage), linking |
| [Hosted mode](hosted/README.md) | Xous, its services and sigchat as Linux programs, with the screen in a window and the real Signal servers | minutes | the Precursor's processor, Wi-Fi chip, network code and timing |
| Renode | an image like the device's, in an emulator | minutes | the network: the robots, as test scripts for Renode are called, do not use it |
| [Precursor](precursor/README.md) | the device itself, watched over its serial port | about 30 minutes to build and flash, and you need a Precursor | the inside of the running program: there is no debugger, so you see the screen and, through a Raspberry Pi, the serial log |

Setting up each of them is described in [BUILDING.md](../BUILDING.md).

## The checks: `tests/ci/run.sh`

One script runs the checks that need no screen, emulator or Signal
account, and two that need a Precursor. CI calls the same script. It
takes one or more tiers and needs the xous-core checkout beside this
repository.

```sh
tests/ci/run.sh t0 t1
```

| Tier | What it does |
|---|---|
| `t0` | `cargo metadata --locked`, rustfmt on all five crates, trailing whitespace, shell syntax, and a check that no log call prints an account identifier or message text |
| `t1` | `cargo check` and the unit tests of every crate, with the feature `hosted` |
| `t3` | release build of sigchat for the device; needs the [Xous library](../BUILDING.md#pin-the-rust-toolchain) |
| `deny` | `cargo deny` on advisories, bans and sources, but not licences; skipped with a message if cargo-deny is not installed |
| `hw-preflight` | read-only look at the rig, a Raspberry Pi that carries the Precursor's debug board: is the device there, is the serial log running and free of panics, is nothing being flashed; needs `PI_HOST` |
| `hw-device` | flashes, through the rig, the image you built and runs the [device test](precursor/README.md#the-device-test); needs a device that is already linked, `PI_HOST`, `PIN_FILE` and `EXPECT_SHA256` |

Without arguments the script lists the tiers and the variables it reads.
There is no `t2`. Each step prints one line, `PASS` or `FAIL`, and
leaves its log in `target/ci/`.

`t0` checks the format with a dated nightly, because `rustfmt.toml` sets
options that stable rustfmt does not have. The script names the nightly;
install it with its rustfmt component.

On GitHub, `ci.yml` runs `t0`, `t1`, `t3` and `deny` for every pull
request and every push to `main`. Two more workflows run weekly and on
demand. `renode-ci.yml` builds an image and runs the smoke robot, which
checks only that the image boots and sigchat starts.
`capability-parity.yml` compares the capabilities that Signal's server
knows, the features a device can say it supports, with those sigchat
sends when it links.

## Hosted mode

This is where most work on the user interface and the logic is done.
[hosted/README.md](hosted/README.md) describes the scripts. The simplest
needs no Signal account: it starts sigchat and checks that the link
address, the text inside the QR code, reaches the screen.

A pass here is not proof for the device. The network code underneath is
Linux's, and some bugs of the device's own network code could not be seen
in hosted mode. Slow connections, idle websockets and memory allocation
behave differently too.

## Renode

```sh
bash tests/renode/run-renode-tests.sh          # the smoke robot
bash tests/renode/run-renode-tests.sh --all    # both robots
```

`sigchat-smoke` boots the image and waits until sigchat has started and
Xous asks for the unlock PIN. `sigchat-pddb-unlock` goes on from there: it
formats a small PDDB, sets an unlock PIN and waits for the mount. Neither
opens sigchat's screen or links an account.

Use Renode to see whether an image boots before you flash it.
[BUILDING.md](../BUILDING.md) says how to install the right version.

## Precursor

Only the device shows everything: its network code, the Wi-Fi chip, the
full PDDB and the real timing. Read "Brick prevention" in
[precursor/README.md](precursor/README.md) before you run any flash
command; [BUILDING.md](../BUILDING.md#flashing) describes flashing. With
the rig, `tests/precursor/device-test.sh` flashes an image and exchanges
messages with it.

## What a change needs

- Every change: `t0` and `t1`.
- Dependencies or build settings: also `t3` and `deny`.
- The user interface or the link flow: also a run in hosted mode.
- The network layer, the storage backend or the xous-core tag: also
  Renode, and a run on the device if you have one. Renode does not cover
  the network.

Say in the pull request what you ran and on which of these. If you have
no Precursor, say that; it is no obstacle to opening one.

## What a release has to pass

All of these, on the commit that is to be released:

1. The tiers `t0`, `t1`, `t3` and `deny`.
2. Both Renode robots.
3. The hosted link test, `tests/hosted/test_link_qr.sh`.
4. [BUILDING.md](../BUILDING.md), followed from an empty directory by
   someone who uses nothing but its text. This finds the steps that
   changed without the document.
5. On a Precursor, with an image built that way: link, receive a message,
   send a message. Linking is done by hand; the
   [device test](precursor/README.md#the-device-test) can do the other two.

Version 1.0.0 passed these without the linking of item 5: its test
device kept the link that an earlier build had made.

[RELEASING.md](../RELEASING.md) has the rest of the procedure.
