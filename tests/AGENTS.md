# Notes for agents working on the tests

This file is written for coding agents and is deliberately verbose. The
scripts and robots themselves carry no commentary; what each one is
for, what it needs and what it must never do is recorded here. People
should start with tests/README.md.

Rules that hold for every script here:

- Nothing rig-specific is in the repository. Hosts, accounts and PINs
  come from environment variables, and a missing one is an error.
- Never print a link URI, a PIN, a phone number or raw UART text. Count
  lines or quote a redacted form.
- On hardware the only flash command is the one flash-via-pi.sh runs.
  PDDB.REQFMT on the UART is a hard stop and is never answered.
- After a stop (exit 5 of tests/precursor/device-test.sh) send no key,
  flash nothing and do not remove the stop file. Report it to a person.
- Signal test accounts only. A fresh link uses one of five device slots.

What follows is the header each file used to carry, by path.

## .github/workflows/capability-parity.yml

```text
Weekly capability-parity check: Signal-Server DeviceCapability.java vs
the libsignal-service-rs fork rev pinned in Cargo.toml. Spec and
rationale: ignore/research-v0.4/fork-drift.md §5, this catches the
server-adds-a-preventDowngrade-capability class (2026-07 link 409)
before hardware does.

NOTE: GitHub only registers `schedule` triggers from the default
branch, this workflow does nothing on a cron until it lands on main.
`workflow_dispatch` works from any branch that has the file.
```

## .github/workflows/ci.yml

```text
CI for sigchat, mirroring betrusted-io/xous-core's gates
(build + rustfmt + whitespace) adapted to this repo's layout.

Every job that runs cargo needs the BUILDING.md sibling layout:
this repo and xous-core/ side by side, because the crate manifests
path-dep into ../../../xous-core/... (relative to crates/*/) at
manifest-load time.

The jobs call tests/ci/run.sh: rustfmt runs t0, which includes the
trailing whitespace check, hosted-tests runs t1, rv32-build t3, and
supply-chain installs cargo-deny and runs the deny tier.
SIGCHAT_TOOLCHAIN in the workflow env is the build toolchain pin;
renode-ci.yml repeats it. cargo xtask
install-toolkit needs a betrusted-io/rust release for that exact
rustc; 1.98.1 has one (1.98.1.1) and is the version the rv32 build
was checked with. Move the pin only to a version that has such a
release.

rustfmt has a pin of its own, a dated nightly: SIGCHAT_FMT_TOOLCHAIN
in ci.yml and the default in tests/ci/run.sh. Move the two together.
```

## .github/workflows/renode-ci.yml

```text
Renode CI for sigchat: boots the CANONICAL image (sigchat ELF features
pddb-real,precursor) under the CI-grade tests/renode/sigchat-ci.resc machine
(headless SoC + EC pair, per-run 0xFF flash scratch file) and runs the
smoke robot. Mirrors the proven two-job pattern of
tunnell/xous-core's .github/workflows/pddb-renode-ci.yml: artifact
handoff from a build job to an emulation job and a PINNED portable
Renode. The toolchain is the SIGCHAT_TOOLCHAIN pin of ci.yml, not the
latest betrusted-io/rust release: from cargo 1.100 a build script's
OUT_DIR sits one directory deeper, utralib writes SVD_PATH there, and
xtask app-image-xip stops with NotFound because it reads
target/<triple>/release/build/SVD_PATH.

v1 scope: only sigchat-smoke, the robot that boots the canonical image.
sigchat-pddb-unlock needs its own image bundle (image feature
pddb/smalldb, see the map in tests/renode/run-renode-tests.sh), so it
stays local-only via run-renode-tests.sh for now.
```

## tests/hosted/drive_compose.py

```text
(dismiss QR modal, or open
the Thread for the focused
contact row, or commit a
transient modal)
```

## tests/hosted/drive_link.py

```text
Key sequence, for sigchat: Home opens the system menu, Down and Enter
pick "Switch to App...", and one Down passes shellchat (item 0 of the
app list) to sigchat, Enter launches it. F1 opens the "Account and
settings" radio list (account_menu_labels in crates/sigchat/main.rs),
whose second entry is "Link new account". A radio list records the
choice on Enter and submits from its own [ Okay ] row below the six
entries: Down, Enter, five Downs, Enter. That opens the device-name
TextEntry modal; one more Enter takes the default name and the worker
logs `worker: Cmd::LinkDevice received`.

A blind key races the modal's render, so every key is checked against
`keyboard: injecting key` and every dialog against the focus change it
causes. The system menu and the app list log nothing when they open;
the two fixed sleeps are for them.
```

## tests/hosted/scan_receive.sh

```text
tests/hosted/scan_receive.sh

Hosted-mode receive test. signal-cli sends a uniquely-marked
message; sigchat's worker should pull it off the WS, decrypt, and
emit `Event::Message` (logged as "sigchat/gam_app: inbound message,
peer <id>").

*** PRECONDITION (hosted mode has no link persistence yet) ***

This script does NOT link sigchat, it assumes sigchat was just linked
in the *previous* run of this same kernel boot, and the worker is
still alive holding a Manager<Registered> in memory.

Practical workflow until hosted-PDDB-persistence lands (TESTING_SIGNAL_CLI.md):
  1. Boot hosted sigchat: cargo xtask run sigchat:.../target/release/sigchat
  2. Drive Link, scan QR with the test phone, accept on phone.
  3. While the SAME kernel is still up, run this script in another
     terminal. It will signal-cli send → and watch the kernel's
     stdout log file for the inbound message line.

Args: $1 = path to the kernel's stdout log file (e.g. the file
      cargo xtask is writing to).
      $2 = optional message body (default: "Test").

Exit codes:
  0 = inbound observed in log within timeout
  1 = no inbound seen; signal-cli send may have failed too
  2 = setup failure (env, prerequisites, log file missing)
```

## tests/hosted/test_helpers.sh

```text
Shared shell helpers for hosted-mode signal-cli tests.
Source from other tests/hosted/*.sh scripts; do not run directly.

Adapted from ~/workdir/xous-signal-client/tools/test-helpers.sh.
Trimmed to what sigchat's MVP tests actually exercise.
```

## tests/hosted/test_link_qr.sh

```text
Headless hosted-mode regression test: drive sigchat through the link
flow until either Event::LinkUrl is emitted (PASS) or a timeout
fires (FAIL).

Pass criterion: the worker logs `worker/link: URL received from
libsignal: sgnl://linkdevice?...` AND the app logs
`sigchat/gam_app: link URL = sgnl://linkdevice?...`. Both lines mean
the URL was generated and routed all the way to the UI's modal-
open path.

This test does NOT scan the QR (no real phone in headless CI),
so a successful `LinkComplete` is not expected. The test
specifically checks that the QR data made it to the UI; what
happens after (envelope arrival or timeout) is outside scope.

Prerequisites:
- xous-core checkout at $XOUS_CORE_DIR (default: the sibling
  <repo>/../xous-core), the tag BUILDING.md names checked out.
- sigchat binary built for hosted WITH `--features link-uri-uart` at
  target/release/sigchat (default $SIGCHAT_BIN_PATH): the URL log lines
  this test greps are behind that default-off feature (default
  builds log only the URL length, the URL is the link credential
  and would otherwise leak on UART).
  `cargo build --release -p sigchat \
    --features pddb-real,hosted,link-uri-uart`
- X11 display reachable as $DISPLAY (default localhost:10.0;
  the test launches Xous with this DISPLAY exported and uses
  XSendEvent via Python ctypes for keystroke injection).
- python3 + libX11.so.6 available.

Exit codes:
  0, pass
  1, generic failure
  2, Xous never finished booting
  3, could not find Precursor X11 window
  4, link URL never emitted within $LINK_TIMEOUT seconds
```

## tests/hosted/test_send_receive.sh

```text
Hosted-mode send/receive integration test.

Drives the full sigchat lifecycle against `signal-cli` as the test peer:
boot → #14 PDDB-truncate guard → link → receive 5 → idle for one
server-side reauth cycle → post-idle receive proof.

Phases run sequentially; first failure exits with a per-phase code
so a wrapper can attribute the failure to a specific path.

Prerequisites, see tests/hosted/test_env.example. Both
TEST_PEER_NUMBER and TEST_SIGCHAT_NUMBER must be Signal accounts that
signal-cli is registered on (`signal-cli -a $N listDevices` works
for both). The test uses TEST_PEER_NUMBER as the sender and
TEST_SIGCHAT_NUMBER as the primary that approves the sigchat link.

Exit codes:
  0, all phases passed
  1, generic / setup failure
  2, #14 PDDB-truncate regression
  3, link flow failed (URL never emitted, or signal-cli addDevice
      errored, or no LinkComplete within timeout)
  4, receive failed (fewer than RECEIVE_COUNT messages surfaced)
  5, Stage I idle path broke (indefinite 403 loop without
      SignalAuthExpired emit)
  6, post-idle receive proof failed

Send-from-sigchat (Phase 4 in the design doc) is not yet implemented ,
requires a keystroke driver for the compose UI. Documented inline.
```

## tests/hosted/test_signal_cli_echo.sh

```text
Phase 0: signal-cli bidirectional echo. Catches bad account state
BEFORE we waste cycles on sigchat. Two directions, one marker each,
timed.

See tests/hosted/test_env.example for TEST_PEER_NUMBER (NL peer)
and TEST_SIGCHAT_NUMBER (US primary that sigchat links to as a secondary).
Both must be registered + operational on local signal-cli; see
`signal-cli --output=plain-text listAccounts`.

Exit codes:
  0, both directions PASS (<10 s)
  1, only NL→US PASS
  2, only US→NL PASS
  3, neither direction PASS
  64, setup / prerequisite failure
```

## tests/hosted/test_sigchat_round_trip.py

```text
---------------------------------------------------------------- config
```

## tests/hosted/test_sigchat_round_trip_pcap.py

```text
Drop privileges to $USER after capture starts; that lets us
SIGINT later without sudo. Same pattern as the morning's
tcpdump runs.
```

## tests/precursor/build-and-bundle.sh

```text
Build sigchat + bundle a kernel image for Precursor PVT2 hardware.

Output: <xous-core>/target/<target>/release/xous.img

Env vars (defaults shown):
  XOUS_CORE_DIR=../xous-core
  XOUS_TARGET=riscv32imac-unknown-xous-elf
  BUILD_LOG=/tmp/xous-build-$(date +%s).log

Safe to re-run; cargo will skip unchanged crates.
```

## tests/precursor/flash-direct.sh

```text
Flash a built xous.img to a Precursor PVT2 directly from this host
(no Raspberry Pi). Use this when you don't have the Pi rig.

Prerequisites:
  - Precursor connected via USB to THIS host
  - lsusb shows 1209:5bf0
  - bash tests/precursor/build-and-bundle.sh has produced xous.img
  - You have permission to talk to USB device 1209:5bf0
    (a udev rule is the right long-term answer; sudo is the
     short-term escape hatch)

SAFETY:
  - Kernel-only flash (-k). Recoverable via USB if it is interrupted.
    Do not edit this script to add -l or --soc/--factory-reset
    without reading tests/precursor/README.md "Brick prevention" first.
  - This ties up your laptop for ~25 minutes. The Pi-rig variant
    (flash-via-pi.sh) frees the laptop during the flash.

Env vars (defaults shown):
  XOUS_CORE_DIR=../xous-core
  XOUS_TARGET=riscv32imac-unknown-xous-elf
  FLASH_LOG=/tmp/flash-$(date +%s).log
```

## tests/precursor/flash-via-pi.sh

```text
Flash a built xous.img to a Precursor PVT2 via a Raspberry Pi rig.

The Pi-side flash runs DETACHED (screen + nohup), so a dropped SSH
connection cannot HUP a mid-write flash. This pattern was verified on
hardware 2026-07-31: 22.5 min kernel-only flash, launch connection
closed immediately, polled to completion, FLASH_RC=0, device booted.
(usb_update.py's -k path never reads stdin, its input() prompts are
only on the --enable-boot-wipe/--soc/--factory-new paths, so running
it under nohup with stdin on /dev/null is safe.)

Prerequisites:
  - PI_HOST set (e.g., pi@10.0.0.42)
  - usb_update.py already copied to $PI_FLASH_DIR on the Pi (see
    BUILDING.md, "Through a Raspberry Pi")
  - screen installed on the Pi (apt-get install screen)
  - Precursor on the Pi's USB: lsusb there shows 1209:5bf0. A running
    device has that id; no loader window is needed
  - bash tests/precursor/build-and-bundle.sh has produced xous.img

This script:
  1. Refuses an image that is not EXPECT_SHA256 or would reach the PDDB,
     scp's xous.img to the Pi and checks the hash of that copy
  2. Launches `python3 usb_update.py -k xous.img --bounce` on the Pi
     inside a detached screen session, output to $FLASH_LOG, with an
     `echo FLASH_RC=$?` sentinel appended when the flash exits. The
     session takes $PI_FLASH_DIR/flash.lock and checks the hash once
     more; if either fails nothing is flashed and there is no sentinel
  3. Polls session liveness + log tail every $POLL_INTERVAL seconds
  4. Recovers the exit status from the FLASH_RC sentinel

SAFETY:
  - ONLY -k (kernel-only). Kernel-only is recoverable via USB. Never
    edit this script to add -l or --soc/--factory-reset without
    reading tests/precursor/README.md "Brick prevention" first.
  - The flash takes ~25 minutes. Don't unplug the Precursor.
  - This script NEVER kills a flash session, not on timeout, not on
    poll failure. Interrupting a mid-write flash leaves the device
    unbootable until reflashed. If a previous flash session is still
    alive, the script refuses to start (it does not reap it). Any session
    named sigchat_flash_* or xas_flash_* counts, so a person can hold the
    device with `screen -dmS sigchat_flash_hold sleep 100000`. The check
    runs before the copy and again before the launch.

Env vars (defaults shown):
  PI_HOST=          (required)
  EXPECT_SHA256=    (required)
  PI_FLASH_DIR=~/xous-flash
  XOUS_CORE_DIR=../xous-core
  XOUS_TARGET=riscv32imac-unknown-xous-elf
  FLASH_LOG=$PI_FLASH_DIR/flash-<time>_<pid>.log   (on the Pi; /tmp is
                    tmpfs on Raspberry Pi OS, logs there die on reboot)
  FLASH_TIMEOUT=2700   seconds to poll before giving up (flash keeps
                       running on the Pi regardless)
  POLL_INTERVAL=30
```

## tests/precursor/watch-uart.sh

```text
Tail the UART log captured by a long-running screen session on the Pi.

Prerequisites:
  - PI_HOST set
  - A screen session named 'uart' already running on the Pi against
    the UART tty (e.g., /dev/ttyAMA0) writing to $PI_UART_LOG.
    Set this up once on the Pi:
      mkdir -p ~/uart-logs
      screen -dmS uart -L -Logfile ~/uart-logs/precursor-uart.log /dev/ttyAMA0 115200,cs8,-ixon,-ixoff

Env vars (defaults shown):
  PI_HOST=         (required)
  PI_UART_LOG=~/uart-logs/precursor-uart.log
  FOLLOW=1         (1 = tail -f, 0 = print last 200 lines and exit)
```

## tests/renode/run-renode-tests.sh

```text
Renode test runner wrapper for the sigchat suite.

For each requested robot, builds the sigchat rv32 ELF with the FEATURE
SET THAT ROBOT EXPECTS (see the map below), re-bundles
loader.bin/xous.img into the xous-core checkout ONLY when the (features,
ELF) pair actually changed, then invokes `renode-test` against the
robot. All robots boot the CI-grade tests/renode/sigchat-ci.resc machine
(headless SoC + EC pair, per-run 0xFF flash scratch file, file-backed
UART logs under target/sigchat-ci/). The bundle is sigchat alone, as on the
device.

Usage:
  tests/renode/run-renode-tests.sh                        # sigchat-smoke.robot
  tests/renode/run-renode-tests.sh sigchat-pddb-unlock    # one robot
  tests/renode/run-renode-tests.sh --all                  # both, serially,
                                                          # with a summary
                                                          # table; ends by
                                                          # restoring the
                                                          # canonical image

Feature map (robot -> cargo features for the sigchat ELF):
  sigchat-smoke ............... pddb-real,precursor   (canonical)
  sigchat-pddb-unlock ......... pddb-real,precursor   (canonical)
                                + IMAGE feature pddb/smalldb: an
                                8 MiB PDDB region, so the first-boot
                                format the robot drives takes seconds
                                instead of erasing ~98 MiB. Emulator
                                only: a smalldb image cannot read a
                                full-size PDDB

Environment (defaults shown):
  RENODE=renode-test         , renode-test binary
  RENODE_CI_MODE=YES         , exported; keeps any showAnalyzer-style
                                path headless (sigchat-ci.resc is headless
                                by construction, but CI mode is the
                                right default everywhere)
  XOUS_CORE_DIR=<repo>/../xous-core
                             , xous-core checkout to bundle into and
                                boot; exported so the robots and
                                sigchat-ci.resc resolve the same tree. The
                                bundle regenerates its apps.rs for
                                sigchat alone, so do not point this at
                                a checkout another build is using
  SIGCHAT_FEATURES=<map>         , override the feature map (single-robot
                                runs only; ignored with a warning under
                                --all, which needs per-robot features)
  GIT_DESCRIBE / GIT_REV     , passed to xtask so xous-sign-image
                                doesn't fail on `git describe` in a
                                tag-less fork checkout
  SKIP_BUNDLE=1              , boot the existing xous.img as-is (no
                                ELF build, no bundle; only safe when
                                the bundled image already matches the
                                robot's expected features)
  ROBOT_TIMEOUT_SECS=900     , hard WALL-clock cap per robot (final
                                backstop via timeout(1); each robot
                                additionally carries a 10-minute robot
                                `Test Timeout`)
  RUSTUP_TOOLCHAIN           , honored if set (hosts whose stable
                                rustc has a stale rv32 sysroot need a
                                pinned toolchain for ALL rv32 builds)

The xous-core checkout must hold a services/gam/src/apps.rs that
already names APP_NAME_SIGCHAT before the first bundle (the wrapper
checks it; a fresh clone has none, copy one in or write it as
BUILDING.md shows). A xous-core clone nested inside this repository
does not bundle: cargo in its locales crate finds this workspace's
Cargo.toml and stops with "current package believes it's in a
workspace when it's not". Clone it beside the repository or outside it.
The `usage` function prints lines 2 to 69 of the script, which held
this header before the comments were moved here; it now prints code.
```

## tests/renode/sigchat-ci-common.resource

```text
xous-core checkout that holds the bundled loader.bin/xous.img (and the
emulation/ tree). run-renode-tests.sh exports XOUS_CORE_DIR; the default
is the sibling xous-core checkout (BUILDING.md), matching
sigchat-ci.resc's own $ORIGIN-relative default.
```

## tests/renode/sigchat-ci.resc

```text
CI-grade machine definition for the renode suite (headless SoC + EC
pair). Derived from xous-core's emulation/tests/pddb-ci.resc, the
upstream CI pattern validated by the pddb-fs suite, NOT from the
interactive-dev emulation/betrusted.resc.

The EC machine is MANDATORY: without it the SoC's first COM transaction
null-derefs in ComConnector and takes down the whole Renode process, and
the PDDB mount path spin-waits on EC readiness. Do not remove it.

Deliberately absent vs. betrusted.resc: gdb servers, socket terminals and
analyzers (no fixed listen ports -> parallel CI jobs cannot collide;
headless by construction, no RENODE_CI_MODE dependency for the display),
and the persistent tools/pddb-images/renode.bin flash backing (cross-run
state pollution, the empirically confirmed cause of the boot-gate hangs;
see scratch-notes/renode-battery-2026-07-25.md).
```

## tests/renode/sigchat-pddb-unlock.robot

```text
Virtual-time seconds. pddb-fs.robot budgets 600 for the smalldb
format; the same margin is kept here.
```

## tests/renode/sigchat-smoke.robot

```text
A failed run's emulation snapshot (2 machines + 128 MiB file-backed
flash) is huge and useless for triage; the console/kernel logs under
target/sigchat-ci/ suffice. Overrides the renode-keywords default.

Boot reaches sigchat's own code ("sigchat: starting"), the worker
("sigchat: worker started") and the PDDB password prompt ("Requesting
login password"), with no "PANIC in PID" anywhere in the console log.

It replaces three sigchat robots that asserted the same lines and differed
only in what a pass was meant to prove:
 - sigchat-bulk-write-boot: a canonical build boots far enough that PDDB
   finishes service registration and reaches the password prompt, so
   no ServerNotFound cascade in llio, trng, modals or susres from an
   app that talks to a service before xous-names has it registered.
   "Requesting login password" fires before the first-boot format
   prompt, so reaching it on fresh 0xFF flash needs no key injection.
 - sigchat-selective-sync: the PDDB dirty-set tracking in
   xous-core/services/pddb/src/backend/basis.rs is on the boot path;
   every PDDB-internal sync before mount goes through
   BasisCacheEntry::sync(cleanup=false), so a broken HashSet
   construction or mark_dirty call site wedges boot short of the
   prompt. The n_dicts=1 assertion needs a mounted PDDB and
   `pddb bulk_probe 1` in shellchat on hardware; not covered here.
 - sigchat-instrument-noise: the perf/* log lines compiled into xous-core
   do not crash boot. perf/pddb lines fire only when a client issues an
   opcode after unlock, so they are not asserted; the hardware
   cold-send run covers them.
```

## tests/ci/run.sh

```text
The one entry point for the checks. People, a local timer and the
GitHub workflows are meant to call it so that they cannot drift.
`tests/ci/run.sh` without arguments prints the tiers and the
environment variables. It needs a sibling ../xous-core checkout. Each
step prints one PASS or FAIL line and writes its output to
$SIGCHAT_CI_LOG/<step>.log; a failing step also prints that log, so
a CI job shows why it failed. The exit status is non-zero on any FAIL.
The whitespace step of t0 checks every tracked *.rs, *.toml, *.md,
*.sh, *.py, *.robot, *.resc and *.yml file, so it covers at least what
the trailing-whitespace job of ci.yml used to grep on its own.
The shell-syntax step checks a *.sh file whose first line starts with
#!/bin/sh with `sh -n` (dash on the GitHub runner) and every other
*.sh file, including the sourced tests/hosted/test_helpers.sh, with
`bash -n`.
cargo runs with --locked, so a stale Cargo.lock fails t0. t3 needs the
toolchain the xous toolkit is unpacked in. The deny tier runs
`cargo deny check advisories bans sources` with deny.toml; it fetches
the advisory database, so it needs the network. With
SIGCHAT_DENY_OFFLINE set (to anything) it passes `--offline` and uses
the cached database, which must already exist. When `cargo deny` does
not run at all it prints one SKIP line and does not fail. Not covered
yet: the hosted link test, the Renode robots, hosted send and receive.
hw-device runs tests/precursor/device-test.sh with the options in
SIGCHAT_DEVICE_ARGS. When that ends with a stop, run.sh ends at once with
5 and runs no further tier; any other failure counts as 1.
```

## tests/precursor/preflight.sh

```text
Read-only check that the rig is in a state where a flash or a test may
start. It sends nothing to the device and writes nothing on the Pi.
One ssh call asks: is the Precursor on USB (1209:5bf0), is the screen
session `uart` alive and its log recent, is no flash session running,
is no stop file in $PI_CI_DIR, does the whole UART log hold no
PDDB.REQFMT and do its last $UART_WINDOW lines hold no panic. After a
PDDB.REQFMT the check fails until a person starts a new log. With
EXPECT_IMG_SHA set, the staged xous.img on the Pi must have that
sha256. UART text is never printed, only counted, because it can hold
key echoes. If the Pi does not answer the script fails and does not
look for it. A stop file is cleared by a person, never by a script.
Environment: PI_HOST (required), PI_UART_LOG, PI_FLASH_DIR, PI_CI_DIR,
EXPECT_IMG_SHA, UART_WINDOW.
```

## tests/precursor/device-test.sh

```text
The device test: preflight, sync, flash, boot, unlock, link, to-device,
from-device and, with --talk, talk. README.md there describes the steps,
the exit codes and what a person does after a stop. Here is why it is
built as it is. The device holds a link to a Signal account that cannot
be restored if the storage is formatted, and Enter confirms the format.

Rules that no change may weaken:
  - The PIN is typed once, and only at an open prompt of the boot under
    test. A wrong PIN is a stop, not a second try.
  - Every key waits for its echo. A missing echo ends the step; nothing
    is sent twice, and no Enter follows.
  - A line in stop-patterns.txt ends everything. It wins over the line
    that was waited for, also when it came later in the same read.
  - Every look is as old as the last write of the log, so the test tells
    screen to write it every second.
  - A log that cannot be read is never taken for "nothing found". Before
    the flash or the PIN it is a failure, after that a stop.
  - Nothing here ends a flash session. At T_FLASH, or at Ctrl-C, only the
    script on this side ends, and the outcome is "not known": a stop.
  - No way back is taken by the script. A person flashes the old image.

Where the steps look:
  - A new boot is the first "Signature check passed" after the mark taken
    before the flash, then "Built on" with the build time found in the
    image. Stop patterns count from that boot. Before the flash halts it,
    the old image may still write, and a half written kernel prints
    "Signature check passed" again and again.
  - The middle lines of the boot come in no fixed order.
  - The image must hold exactly one build time in the form
    "Tue, 22 Dec 2026 10:00:00 +0100", or the test refuses it.
  - sync types only when sigchat is known to be behind Shellchat: the last
    ChatOp::GamChangeFocus has no "Event Focus" after it. Otherwise "pddb
    sync" could go to a conversation.
  - to-device opens the newest conversation, which is the peer's because
    it has just written. If somebody else wrote in between, the message is
    not in the conversation that opens, and nothing is typed.
  - A clock question of sigchat ends the test: the key that answers it
    would also confirm a format.

flash-via-pi.sh ends with 1 for a refusal, a lost connection and a failed
flash alike, so its output decides: without "Launching detached" nothing
was flashed (exit 1); "Flash FAILED" and everything else after it is a
stop.

A stop writes $PI_CI_DIR/stop-device-test on the Pi. preflight.sh and
inject.sh refuse while a file stop* is there. flash-via-pi.sh does not
look at it, so that a person can go back to an older image.

The flock on the script itself keeps two tests on one computer apart. It
does not see a test started from another clone or computer.

Time limits in seconds, from the environment:
  T_LOG_GROWS=120  T_SYNC_FOCUS=3  T_SYNC=60  T_FLASH=3000  T_BOOT=180
  T_UNLOCK=420  T_LINK=300  T_ECHO=15
  PROMPT_TIMEOUT=180  FOCUS_DELAY=5  RESULT_TIMEOUT=180  POLL=2
  T_TO_DEVICE=420  T_INBOUND=120  T_FOCUS=10  T_RENDER=15
  T_FROM_DEVICE=600  T_SENDING=15  T_SENT=240  T_PEER=240
  T_TALK=3300  T_TALK_TO_DEVICE=120  T_TALK_TO_PEER=240
  T_TALK_SETTLE=120
```

## tests/precursor/serial.sh and stop-patterns.txt

```text
A small Python program runs on the Pi and reads the whole log for each
look. Message texts and names are cut there, so they never leave the Pi;
what comes back goes through mask.sh. A message text is kept only if it
holds TOKEN. A <line> is a mark, a number of whole lines; half a line
counts for stop patterns only.

Each row of stop-patterns.txt: how many matching lines make a stop, its
kind, whether the previous image could help (it only chooses the advice
that device-test.sh prints), and a Python pattern. "boots+1" is one more
than STOP_BOOTS, the boots that belong to the run. When sigchat changes a
log line that is matched here, in device-test.sh or in messages.sh,
change both together.
```

## tests/precursor/keys.sh and inject.sh

```text
keys.sh knows MENU, DOWN, ENTER and TEXT and nothing else, so F1, whose
menu holds "Wipe and quit", F3, Up, Left and Right cannot be sent. A
second menu key in an open menu chooses the marked item, and the first
one is "sleep", so MENU is refused while an earlier menu key of this boot
was not followed by two Enters. A menu opened by hand is not seen.

inject.sh sends the bytes and refuses unless the storage is mounted and
nothing has panicked or restarted since. It looks on the Pi in the same
call that sends, because the look of keys.sh is a second or two old. It
escapes ^, \ and $ because `stuff` of screen turns ^Q and \021 into
control bytes and replaces $NAME. It refuses the bytes of F1 and F3; F3
is also XOFF, which can stop the serial line.
```

## tests/precursor/unlock.sh and inject-pin.sh

```text
unlock.sh waits for the prompt, types the PIN once through inject-pin.sh
and then only reads. The PIN goes from its file to ssh on standard input,
on the Pi into a file in /dev/shm and a register of screen, and both are
cleared. It is in no argument list. The prompt counts only if "Requesting
login password" comes before ROOTKEY.BOOTPW in the same boot, with no key
since: the root key service prints that marker for other callers too.
<log>.typed on the Pi holds the last prompt that was typed at, and a lock
on the log keeps two runs apart, so one prompt gets the PIN once. If the
local side is killed, the PIN may still be typed on the Pi.

A panic or a restart closes the prompt for inject-pin.sh until the next
request for a password. With STOP_FROM set, as device-test.sh does,
unlock.sh also looks for stop patterns just before it types, so that the
prompt of a restart nobody asked for does not get the PIN.
```

## tests/precursor/messages.sh, peer.py and conversation.txt

```text
peer.py keeps one signal-cli in JSON-RPC mode, so no number is in an
argument list. It can list accounts, subscribe and send from
TEST_PEER_NUMBER to TEST_DEVICE_NUMBER, nothing else. It takes both from
test_env and prints neither.

messages.sh types only while the peer's conversation is known to be in
front, and looks again before Enter. Each call starts and ends its own
peer. to-device leaves messages.state in OUT_DIR, which the other two
need; talk writes conversation.tsv there. Exit codes are at its top.

A message from the device that reaches the peer twice with one timestamp
passes with a note: the app sends again when a connection closed under a
send, and a phone shows one. Two timestamps for one line fail, and so does
any double on the device.

The coprocess is not called PEER, because bash would then set and unset
PEER_PID, which the script uses itself.

In conversation.txt "after <s>" waits until the line before has arrived
and then <s> seconds; "now" sends at once. The peer's lines must differ in
length, because the log shows only the length of a text, by which a
message that came twice is found. Letters are a-z, digits and . , ? !

mask.sh hides the PIN's digits wherever they stand. If the timestamp or
the token of a message happens to hold them, a message step fails
although the message went through, about once in a thousand messages with
a PIN of four digits.
```

## tests/precursor/mask.sh

```text
A filter for log text. It needs PIN_FILE and prints nothing without it;
PIN_FILE=/dev/null says that there is no PIN to hide. It hides the PIN,
key echoes, phone numbers, account identifiers, link URIs, addresses and
Wi-Fi names in the forms the system logs today. It cannot know new ones.
```
