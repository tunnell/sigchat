# Building and installing sigchat

This page goes from an empty machine to sigchat on a Precursor. You can
stop on the way: [hosted mode](#hosted-mode) runs sigchat in a window on
your computer and needs no device.

sigchat runs on Xous, the Precursor's operating system, and is built
into one image with it. So you build both, and flashing the image
replaces the system on the device. Read the [README](README.md) first
for what sigchat can do and how far to trust it.

## What has been tried

As of 23 December 2026:

- The steps from "Clone the two repositories" to "Build the device
  image" were followed in an empty home directory on Arch Linux, by a
  script that takes its commands from this page; the last time with the
  Xous library downloaded as written, release 1.98.1.2. The unit tests
  and both Renode tests passed, and the image that came out ran on a
  Precursor, where it kept its link and held a conversation of twenty
  messages. One thing was not as it will be for you: the two
  repositories came from local copies, because this version was not
  public yet.
- Hosted mode was started by the project's tests, not by the commands
  here.
- Seven images were flashed to one Precursor through a Raspberry Pi,
  eight times in all, with the script named under
  [Flashing](#flashing): two of code from before this version, and five
  of this version's code at different points. The last is the one built
  from an empty home directory, and has everything but later changes to
  documents and workflow files. Each time the device started, took the
  unlock PIN, kept its link and exchanged a message each way. The last
  three flashes also held a conversation of twenty messages.
- The [device test](tests/precursor/README.md#the-device-test) ran once
  from its first step to its last on that Precursor.
- Not tried: the Debian package list, a flash directly over USB, linking
  with this version, setting up Wi-Fi from the keyboard, and the return
  to the stock system.

Where something has not been tried, the text says so. "By the source"
means read in the source, not seen on a device.

## What you need

For building and hosted mode:

- A Linux computer with about 30 GB of free disk. The builds so far were
  made on Arch Linux. The Debian list below has not been tried from
  start to finish.
- For hosted mode, an X11 display. XWayland will do.

For the device, also:

- A Precursor. All device tests so far used one of the hardware revision
  PVT2; other revisions have not been tried.
- A phone with Signal on it, and a 2.4 GHz Wi-Fi network.
- A Raspberry Pi with the Precursor debug board, or only a USB data
  cable. [Flashing](#flashing) compares the two.

Packages:

- Arch: `base-devel git rustup pkgconf protobuf python libx11 libxcursor
  libxkbcommon xdotool xorg-xset curl openssh usbutils`. Do not install
  the `rust` package next to rustup.
- Debian and Ubuntu: `build-essential git pkg-config protobuf-compiler
  python3 python3-dev python3-venv libx11-6 libxcursor1
  libxkbcommon-dev xdotool x11-xserver-utils curl openssh-client
  usbutils`, and rustup from [rustup.rs](https://rustup.rs).

`protobuf` provides `protoc`, without which the Signal libraries do not
build. `xdotool` and `xset` are only for the scripts in `tests/hosted`.

## Clone the two repositories

sigchat finds xous-core by a relative path, so the two clones must lie
side by side:

```sh
mkdir -p ~/code && cd ~/code
git clone https://github.com/betrusted-io/sigchat.git
git clone https://github.com/tunnell/xous-core.git
git -C xous-core checkout sigchat-v1.0
```

The second is a fork, at the tag that this version of sigchat is built
and tested against. The original xous-core will not do;
[docs/FORKS.md](docs/FORKS.md) says why. The other changed libraries are
fetched by cargo.

Keep the path short: the folder that holds both clones should have fewer
than 60 characters. The log service of Xous stops for good when it gets
a message from a source file whose path is longer than 128 bytes. Every
program that logs after that waits for ever, and nothing starts. This
was seen in hosted mode.

## Pin the Rust toolchain

Use Rust 1.98.1 exactly. The Precursor's target,
`riscv32imac-unknown-xous-elf`, is not part of rustup: its standard
library comes from
[betrusted-io/rust](https://github.com/betrusted-io/rust/releases), and
each release of it fits one compiler version.

```sh
rustup toolchain install 1.98.1 --profile minimal
rustup override set 1.98.1 --path ~/code/sigchat
rustup override set 1.98.1 --path ~/code/xous-core
cd ~/code/xous-core
cargo xtask install-toolkit --force --no-verify
cat "$(rustc --print sysroot)/lib/rustlib/riscv32imac-unknown-xous-elf/RUST_VERSION"
```

The last line must print 1.98.1. On a new machine the installer first
prints "Outdated toolchain installed."; that is normal here. The
overrides are needed because `rust-toolchain.toml` asks for the current
stable version. If the variable `RUSTUP_TOOLCHAIN` is set in your shell,
it wins over them.

`--no-verify` skips a check that compares some of xous-core's own crates
with their published copies on crates.io. It has nothing to do with the
library.

Two warnings appear in many of the builds on this page and do no harm:
"unused manifest key `lints.cargo`", and "Local package does not match
the published source" for `utralib`.

There are two releases of the library for 1.98.1. The installer takes the
later one, 1.98.1.2. The last image that ran on a Precursor was built
with it, the earlier ones with 1.98.1.1; `RUST_VERSION` is the same for
both. You need not do anything about this unless a build fails. If you
then ask for help, say which release was installed: the installer
prints the address it downloads from.

Hosted mode needs the library too: `cargo xtask run` looks for it before
it builds anything.

## Create the app list

xous-core generates a list of the apps in an image, and sigchat does not
compile without it. The first time, write it by hand:

```sh
cat > ~/code/xous-core/services/gam/src/apps.rs <<'END'
pub const APP_NAME_SIGCHAT: &'static str = "signal";
pub const APP_MENU_0_SIGCHAT: &'static str = "signal Submenu 0";

pub const EXPECTED_APP_CONTEXTS: &[&'static str] = &[
    APP_NAME_SIGCHAT,
    APP_MENU_0_SIGCHAT,
];
END
```

Every step that builds an image writes the file again: `cargo xtask run`
in hosted mode, and the bundling in the scripts under `tests/renode` and
`tests/precursor`. With sigchat in the image the list has the same
content, so you need not check it. If you build an image without
sigchat in this clone, the list changes and sigchat stops compiling;
write it again.

## Build and unit tests

```sh
cd ~/code/sigchat
cargo test --locked --workspace --features hosted
cargo build --locked --release -p sigchat --features pddb-real,hosted
```

The first build downloads about 350 crates. The second command alone took
72 seconds on a 24-core computer; expect several minutes on a laptop. It
makes the program, `target/release/sigchat`.

The unit tests need no device, account or display.
[tests/README.md](tests/README.md) describes the other tests and says
which of them a change needs.

## Hosted mode

In hosted mode Xous and sigchat run as ordinary Linux programs:

```sh
export XOUS_EXTRA_LOCALES=$HOME/code/sigchat/locales
cd ~/code/xous-core
WAYLAND_DISPLAY= cargo xtask run sigchat:$HOME/code/sigchat/target/release/sigchat
```

The first variable tells xous-core where sigchat's translations are. You
need it whenever you run `cargo xtask` yourself; the scripts under
`tests/renode` and `tests/precursor` set it. The empty `WAYLAND_DISPLAY`
makes the window an X11 window, which the scripts in `tests/hosted` need.

A window named "Precursor" opens and shows Shellchat, the system's
command line. The Home key or the backquote key opens the main menu, the
arrow keys move and Enter selects. Choose "Switch to App...", then
"sigchat". Hosted mode does not ask for an unlock PIN. Warnings about time
offsets and about the version of the EC are normal here. The EC, or
embedded controller, is a second processor in the Precursor.

Linking works as on the device and uses your real account; see
[FAQ.md](FAQ.md#linking). The account's keys are then in
`xous-core/tools/pddb-images/hosted.bin`, unprotected. To start again
with an empty store, stop the program, delete that file, and remove the
linked device on your phone.

## Renode

Renode emulates the Precursor's processor and runs the same kind of
image as the device, but without Wi-Fi. Nothing later on this page
depends on it.

Use this exact build of Renode, because others can behave differently:

```sh
mkdir -p ~/tools/renode_portable && cd ~/tools
curl -fL -o renode.tar.gz https://dl.antmicro.com/projects/renode/builds/renode-1.16.1+20260417git9d55b4e69.linux-portable-dotnet.tar.gz
tar -xzf renode.tar.gz --strip-components=1 -C renode_portable
python3 -m venv ~/.venvs/renode
~/.venvs/renode/bin/pip install -r renode_portable/tests/requirements.txt
```

Then:

```sh
export PATH=$HOME/.venvs/renode/bin:$HOME/tools/renode_portable:$PATH
cd ~/code/sigchat
bash tests/renode/run-renode-tests.sh --all
```

The script builds sigchat and the images and runs two tests. One starts
the system until it asks for the unlock PIN. The other also formats the
storage and unlocks it. Their serial logs are in `target/sigchat-ci/`,
with a 128 MiB file for each test that you can delete, and the test
reports are in `tests/renode/renode-results/`.

These images are for the emulator only. The script writes them to the
same place as the image for the device, and the one for the second test
has a smaller storage area that does not fit a device's storage. So
after a Renode run, always build the device image again before you flash.

## Build the device image

The image carries a version string. The builds that ran on a device used
the version of that device's gateware, the configuration of its main
chip. What another string does has not been tested. To see yours, run
`ver soc` in Shellchat on the Precursor. For a device that shows
`v0.9.14-0-gd6be7b4c`, the commands are:

```sh
cd ~/code/sigchat
export GIT_DESCRIBE=v0.9.14-0-gd6be7b4c GIT_REV=d6be7b4c
bash tests/precursor/build-and-bundle.sh
```

`GIT_REV` is the part after the `g`. If you leave the two out, the
script uses the version of another device without telling you.

The script prints the path, the size and the sha256 of the image,
`xous.img`. It should have about 12 MB. Note the sha256; the flash
script asks for it. Two builds of the same source have different hashes,
because the image contains the time of the build and a signature.

Keep a copy of every image that works, with its hash. You cannot read
the present one back from the device with these scripts.

### What the image contains and replaces

It contains the Xous kernel, the system's services (storage, network,
display, keyboard, USB and others), Shellchat and sigchat. It has no
other apps, so the vault, the Precursor's password manager, is missing
while it is installed.

Flashing it replaces the kernel, all services and all apps. It does not
write to the loader that starts the kernel, the gateware, the EC
firmware, or the PDDB, the encrypted storage that holds your data.

## Before you flash

- Read "Brick prevention" in
  [tests/precursor/README.md](tests/precursor/README.md).
- [Back up the device](https://github.com/betrusted-io/betrusted-wiki/wiki/Backups).
- Set up the device's passwords under the stock system, if you have not
  done so. The stock system is Xous as its own project releases it. Its
  main menu has "Setup passwords...", which asks for the root password,
  the one that authorises system updates. The other password is the unlock
  PIN, which you choose when Xous then formats the storage and enter at
  every start. By the source, a device without a root password may install a
  waiting gateware update by itself when it first starts the new image,
  and that must not be interrupted.
- Check the versions. Nobody has established the oldest ones that work.
  The one device used so far had gateware v0.9.14 and EC firmware
  v0.9.15-1. By the source, Wi-Fi needs EC firmware v0.9.6 or later
  (`ver ec` in Shellchat), and the loader must be from January 2024 or
  later. The loader shows its version on the screen at start; the one in
  this source calls itself v0.9.6. Whether this version's kernel starts
  under an older loader has not been tried.
- Connect the Precursor to USB power and leave it there. `lsusb`, on the
  computer or Pi that it is plugged into, must show `1209:5bf0`. If it
  shows `1209:3613`, run `pddb sync` and then `usb debug` in Shellchat.

## Flashing

There are two ways. Both write only the image, and in both the device
stands still, with a frozen screen, for the 18 minutes or so it takes;
earlier versions of the script took up to 26. Do not interrupt it.

- Through a Raspberry Pi. This is the complete way, and its script did
  every flash so far. It checks the image before and after copying, a
  lost connection does not stop the flash, and the Pi records the
  Precursor's serial output.
- Directly over USB. The script is short and no run of it is on record.
  It checks neither the hash nor the size of the image, and there is no
  serial output to look at when something goes wrong.

### Through a Raspberry Pi

The Pi needs the debug board, the Precursor on one of its USB ports,
`screen`, and an SSH key of yours. The one used so far ran Raspberry Pi
OS 11.

The debug board sits on the Pi's 40-pin header and connects to the
Precursor's debug connector. Switch the Pi's serial port on with
`raspi-config`: the serial login shell off, the serial hardware on. The
README of
[betrusted-scripts](https://github.com/betrusted-io/betrusted-scripts)
and the wiki page linked under [Going back](#going-back) describe the
board.

Set it up once:

```sh
export PI_HOST='pi@<pi-address>'
ssh "$PI_HOST" 'mkdir -p ~/xous-flash ~/uart-logs'
scp ~/code/xous-core/tools/usb_update.py "$PI_HOST":xous-flash/
ssh "$PI_HOST" 'python3 -m pip install pyusb progressbar2 pycryptodome'
ssh "$PI_HOST" 'python3 -c "import usb.core, progressbar.bar, Crypto.Cipher"'
ssh "$PI_HOST" 'screen -dmS uart -L -Logfile ~/uart-logs/precursor-uart.log /dev/ttyAMA0 115200,cs8,-ixon,-ixoff'
```

Newer systems may refuse the `pip install`; the packages must be there
for the plain `python3` of the Pi, not in a virtual environment. The
command with `import usb.core` tests that, and must print nothing. The
`screen` command starts the recording and has to be repeated when the Pi
restarts. If the log stays empty, the serial port may have another name,
such as `/dev/ttyS0`.

Then flash, with the hash that the build printed:

```sh
cd ~/code/sigchat
EXPECT_SHA256='<sha256>' bash tests/precursor/flash-via-pi.sh
```

It ends with "Flash complete (FLASH_RC=0)". Meanwhile, or afterwards,
`bash tests/precursor/watch-uart.sh` shows the serial output. Read it
before you give it to anyone.

### Directly over USB

```sh
python3 -m venv ~/.venvs/precursor
. ~/.venvs/precursor/bin/activate
pip install pyusb progressbar2 pycryptodome
cd ~/code/sigchat
sha256sum ../xous-core/target/riscv32imac-unknown-xous-elf/release/xous.img
bash tests/precursor/flash-direct.sh
```

Compare the hash with the one the build printed before you start the
last command. The image must be smaller than 20,967,424 bytes: the 4 KiB
after that are reserved, and then the PDDB begins. Keep the computer from
going to sleep.

The script names its log file in `/tmp` when it starts. It succeeded
only if it ends with "Flash complete". If it stops without that line,
the reason is in the log.

If the log says that access was denied, your user may not talk to the
device. Put this line into `/etc/udev/rules.d/70-precursor.rules`, run
`sudo udevadm control --reload`, and plug the device in again:

```text
SUBSYSTEM=="usb", ATTR{idVendor}=="1209", ATTR{idProduct}=="5bf0", TAG+="uaccess"
```

### If the flash fails

These scripts write only the image. A flash of it that stopped half way
leaves a device that does not start, but the loader still works, so flash
the same image again in the same way. This has happened once, through the
Pi, and the second flash repaired it.
[tests/precursor/README.md](tests/precursor/README.md#if-a-flash-is-interrupted)
has the details.

The loader and the gateware are different. The updater for the stock
system writes them too, and if that write is interrupted, repairing the
device can need a JTAG adapter, a tool wired to the chip itself.

## First boot

The device restarts by itself after the flash.

1. The loader checks the image's signature. By the source it shows
   "DEVELOPER KEY DETECTED", because your image is signed with the
   public developer key of xous-core and not with a key of your own.
2. Enter your unlock PIN, the one you used before. After three wrong
   ones the device restarts, or goes to sleep if it is not on USB power.
3. To make sure that the new image is running, enter `ver xous` in
   Shellchat. It shows the version string and the time of the build. On
   the serial line, look for `Built on`.

If a device that was set up before says "The PDDB needs to be
cryptographically formatted", stop. It means that the new system cannot
read your storage. "Okay" is selected at first, and it erases
everything. Do not confirm it; go [back](#going-back) to the image you
had. This has not happened in the flashes so far.

### Wi-Fi

If the network was saved before, the device joins it by itself.
Otherwise enter in Shellchat:

```text
wlan off
wlan on
ssid scan
wlan setssid <name>
wlan setpass <password>
wlan save
wlan status
```

Repeat the last one until it says that you are connected, then try
`net ping 1.1.1.1`. The Precursor sees only 2.4 GHz networks.

### Start sigchat and link it

Press the centre key for the main menu, choose "Switch to App...", then
"sigchat". Soon after its start sigchat compares the clock with a time
server and may ask you about it. [FAQ.md](FAQ.md) explains that
question, how to [link sigchat](FAQ.md#linking) to your account, and the
keys.

## Going back

To an image you built earlier: copy it over `xous.img` under
`xous-core/target/riscv32imac-unknown-xous-elf/release/` and flash it
like a new one. This has been done with earlier, unreleased builds, and
the account was still linked. It has not been tried on a device from
this version, whose kernel is newer. In the Renode emulator such an
earlier image still opened the storage and found the link after an
image with this version's kernel had written to it.

To the stock system: follow
[Updating your device](https://github.com/betrusted-io/betrusted-wiki/wiki/Updating-Your-Device)
in the Precursor wiki. That updater writes the loader, the gateware and
the EC firmware as well as the kernel, so do not interrupt it. This has
not been tried from a sigchat build. sigchat's data stays in the PDDB,
so use "Wipe and quit" in sigchat first if you want it gone, and remove
the linked device on your phone.

## Features that put private data into the log

Two features of the `sigchat` crate are off by default. They are for
finding faults, with a test account:

- `verbose-pii` writes message text, names, whole identifiers and typed
  keys to the log; [The serial log](docs/ARCHITECTURE.md#the-serial-log)
  says what the log holds with and without it.
- `link-uri-uart` writes the link address, the text inside the QR code, to
  the log. Anyone who reads it while you link can link a device of their
  own.
  `tests/hosted/test_link_qr.sh` needs it.

For hosted mode, add them to the list after `--features`. The script
that builds the device image has no option for them.

## Translations

The texts are in `locales/i18n.json`. The French, Japanese and Chinese
ones are mostly English, marked `*EN*`. `auto_i18n.py`, run from the top
of the repository, adds such a placeholder for each new text.

## Troubleshooting

| What you see | What to do |
|---|---|
| `failed to read '.../xous-core/services/gam/Cargo.toml'` | The two clones are not side by side. |
| `pathspec 'sigchat-v1.0' did not match` | Your xous-core is older than the tag or a clone of the original. Run `git -C ~/code/xous-core fetch https://github.com/tunnell/xous-core.git tag sigchat-v1.0`. |
| `file not found for module 'apps'`, or `cannot find value APP_NAME_SIGCHAT` | Write the [app list](#create-the-app-list) again. |
| `Outdated toolchain installed`, `Version upgrade`, or `Toolchain ... not found` | The compiler and the Xous library do not match. Repeat [Pin the Rust toolchain](#pin-the-rust-toolchain). |
| `can't find crate for 'core'` or `'std'`, for the target `riscv32imac-unknown-xous-elf` | The Xous library is not installed for this compiler. Repeat [Pin the Rust toolchain](#pin-the-rust-toolchain). |
| `Missing translation` | Set `XOUS_EXTRA_LOCALES` as under [Hosted mode](#hosted-mode), run `touch ~/code/xous-core/locales/build.rs` and build again. |
| Hosted mode hangs at the start and the log stops | The path of the clones may be [too long](#clone-the-two-repositories). |
| Hosted mode, after hours: `ThreadNotAvailable`, then "no connection to Signal, still trying" | The emulator has run out of threads. Start it again. |
| Renode stops with an error about ICU | `export DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1` |
| `lsusb` does not show the Precursor at all | It is off, or the cable carries only power. Hold the left-side button while you plug in USB, and let go after 2 seconds. |
| `memory allocation of ... bytes failed` while linking | The image was built without `--kernel-feature big-heap`. Use `build-and-bundle.sh`. |
| `invalid peer certificate: NotValidYet` | The device's clock is wrong. See [Why does sigchat ask "Change the clock?"](FAQ.md#why-does-sigchat-ask-change-the-clock) |

If a step on this page does not work as written, please open an
[issue](https://github.com/betrusted-io/sigchat/issues).
