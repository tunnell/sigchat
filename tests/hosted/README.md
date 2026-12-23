# Hosted tests

In hosted mode Xous, its services and sigchat run as Linux programs, with
the Precursor's screen in a window. The scripts here start it, press keys
in that window and read the log.
[BUILDING.md](../../BUILDING.md) explains how to build and run hosted
mode by hand, and [tests/README.md](../README.md) what it can and cannot
show.

## Before you run them

- Follow BUILDING.md as far as a working hosted run. In the shell for the
  tests, export `XOUS_EXTRA_LOCALES` as it says there, and
  `WAYLAND_DISPLAY=` with nothing after the equals sign: the scripts find
  the window and send keys through X11.
- `xset q` must succeed, and `xdotool` and `python3` must be installed.
- Build sigchat with the feature that writes the link address, the text
  inside the QR code, to the log. The tests that link read it there:

  ```sh
  cargo build --release -p sigchat --features pddb-real,hosted,link-uri-uart
  ```

- Close any window named "Precursor". The tests refuse to start while one
  is open, because their keys could land in it.

Hosted mode keeps its storage in `tools/pddb-images/hosted.bin` in the
xous-core checkout. If you linked a hosted sigchat by hand, that file
holds its keys and messages, and four of the tests can overwrite or
delete it.

What they do depends on `hosted_backup.bin`, a store that you can put in
the same folder as the starting state for the tests, for example a copy of
a `hosted.bin` that was never linked. No script makes or changes that
file, so if you have not made one, the last column applies to you:

| Test | `hosted_backup.bin` is in the same folder | There is no backup |
|---|---|---|
| `test_link_qr.sh` | copies it over `hosted.bin` | uses `hosted.bin` as it is, and fails if it is linked |
| `test_send_receive.sh`, `test_sigchat_round_trip.py`, `test_sigchat_round_trip_pcap.py` | copy it over `hosted.bin` | delete `hosted.bin` |
| `test_signal_cli_echo.sh`, `scan_receive.sh` | leave `hosted.bin` alone | leave it alone |

What was in `hosted.bin` is then gone, and nothing puts it back. The
account itself is not harmed, but your phone still lists the lost device
under Linked devices; remove it there. To keep the file, copy it to
another folder first.

`WIPE_PDDB=0` turns the copying and the deleting off. The tests then run
on `hosted.bin` as it is and write to it, and they cannot link if it is
linked already.

The link address is a credential, and logs can also contain phone
numbers. Do not post the output of these tests. Logs go to a directory
under `/tmp`, which is deleted at the end unless `KEEP_LOGS=1` is set.

## The link test

```sh
bash tests/hosted/test_link_qr.sh
```

It needs the network but no Signal account. It starts sigchat, picks
"Link new account" and passes when the link address has come from
Signal's server and reached the screen. Nothing is linked. It last passed
on 23 December 2026, with an older xous-core than the one that BUILDING.md
names. With the present one, `test_send_receive.sh` passed that day; its
first part goes through the same steps and then links.

| Exit code | Meaning |
|---|---|
| 0 | passed |
| 1 | the binary or the display is missing, a "Precursor" window is already open, or sigchat did not answer the keys as expected, for example because it is already linked |
| 2 | Xous did not start within `BOOT_TIMEOUT` seconds (180) |
| 3 | the window was not found |
| 4 | the link address did not reach the screen |

The first run also compiles Xous, so give it more time, for example
`BOOT_TIMEOUT=600`. With `INSPECT_HOLD=900` the window stays open for 900
seconds after the result, so that you can scan the code with a phone and
watch the rest. That does link the account.

## Tests with Signal accounts

These need [signal-cli](https://github.com/AsamK/signal-cli) 0.14.7 or
newer and two Signal accounts made for testing. Older versions fail
against the present server: with 0.14.3 every `receive` ended in an
error. Copy `test_env.example` to `test_env`, which git ignores, and fill
in the first two numbers. The third, `TEST_DEVICE_NUMBER`, is only for the
[device test](../precursor/README.md#the-device-test).

- `TEST_SIGCHAT_NUMBER`, the account sigchat is linked to. signal-cli has
  to be its primary device, because the test approves the link with it.
- `TEST_PEER_NUMBER`, the account that writes to it. signal-cli on the
  same computer has to be registered or linked for it too.

Run the first of these before the others. It tests the accounts, not
sigchat.

| Script | What it does |
|---|---|
| `test_signal_cli_echo.sh` | Sends one message each way between the two accounts, with signal-cli only. Each has to arrive within 30 seconds. |
| `test_send_receive.sh` | Checks that the PDDB shortens a record when it is overwritten, links sigchat, receives five messages, waits seven minutes, receives one more. It does not test sending. |
| `test_sigchat_round_trip.py` | Links sigchat, then exchanges eight messages, four in each direction, and prints how long each took. It types sigchat's messages itself. |
| `test_sigchat_round_trip_pcap.py` | The same, while `sudo tcpdump` records the connections to Signal. Needs `PCAP=1` and a `sudo` that does not ask for a password, and always keeps its logs. |

`test_send_receive.sh` passed on 23 December 2026. There is no record of
a complete run of the two round trip tests in their present form.

A failing test names the step that failed and exits with a non-zero code.

### Linked devices

Three tests link sigchat: `test_send_receive.sh`,
`test_sigchat_round_trip.py`, and `test_sigchat_round_trip_pcap.py`,
which runs the second. Each run takes one of the five places for linked
devices of the account in `TEST_SIGCHAT_NUMBER`, and the test frees it at
the end. It removes a device only if that is the only new one and has the
app's default name, `xous`. If it could not, it says so; the two round
trip scripts can still exit with 0 then.

All three refuse to run if that account has other linked devices, such as
a sigchat you linked by hand, and never remove those.
`ALLOW_OTHER_LINKED_DEVICES=1` runs the tests all the same and leaves
those devices linked, but `hosted.bin` is still replaced as described
[above](#before-you-run-them).

## The other files

- `drive_link.py` is called by the tests that link. It presses the keys up
  to the request for a link address, the default device name included, and
  checks each step in the log. `drive_compose.py` types a message.
- `test_helpers.sh` holds functions the shell scripts share.
- `scan_receive.sh <kernel log>` sends one message to a sigchat you have
  linked and left running, and waits for it in the log. It fails even
  when the message arrives, because it looks for a log line that sigchat
  no longer writes.

## Settings

| Variable | Default | Meaning |
|---|---|---|
| `XOUS_CORE_DIR` | `../xous-core` beside this repository | the xous-core checkout |
| `SIGCHAT_BIN_PATH` | `target/release/sigchat` | the binary to test |
| `XOUS_RUN` | `cargo xtask run` | the command that starts Xous, for example to put it in a sandbox. It gets `sigchat:<binary>` as its last argument and must pass on `DISPLAY`, `SIGCHAT_PDDB_TRUNCATE_TEST` and the app's output. |
| `BOOT_TIMEOUT`, `LINK_TIMEOUT` | 180, 90 | seconds to wait for the start, and for the link address and each later step of linking |
| `WIPE_PDDB` | 1 | `0` leaves [`hosted.bin`](#before-you-run-them) as it is |
| `KEEP_LOGS` | 0 | `1` keeps the directory with the logs |
| `INSPECT_HOLD` | off | seconds for which `test_link_qr.sh` keeps the window open after the result |
| `ALLOW_OTHER_LINKED_DEVICES` | 0 | `1` runs the tests that link although the account has [other linked devices](#linked-devices) |
| `PCAP` | off | `1` lets `test_send_receive.sh` and `test_sigchat_round_trip_pcap.py` record packets with `sudo tcpdump` |

With `SIGCHAT_PDDB_TRUNCATE_TEST` set, sigchat only checks that a long
record in the PDDB is shortened when a short one overwrites it, logs the
result and ends; `test_send_receive.sh` sets it for its first step.

The tests stop only the processes they started. If one was killed hard,
stop the hosted Xous it left behind yourself.
