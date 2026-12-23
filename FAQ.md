# Questions about sigchat

For someone who has sigchat installed. The [README](README.md) says what
it can and cannot do, and [BUILDING.md](BUILDING.md) how to install it.

The answers are taken from the source. On a Precursor this version has
been seen to start, keep its link, check its clock and exchange
messages; the dialogs described here were not on its screen then, so
what you see may differ in detail.

## Linking

### How do I link sigchat to my account?

You need a phone with Signal on it, and the Precursor must be on Wi-Fi.

1. In sigchat press F1 and choose "Link new account".
2. Give the device a name. Your phone will list it under that name. The
   suggestion is "xous".
3. Wait for the QR code. On the phone, open Signal's settings, then
   Linked devices, then link a new device, and scan the code.
4. Press a key on the Precursor to close the code, and wait. Linking can
   take a few minutes after the scan, so leave the device switched on.
   When it is done, sigchat shows the conversation list and, briefly,
   "Linked to Signal account" at the top.

Messages from before the link do not appear.

### Linking failed. What now?

sigchat says "Failed to link this device" and asks whether to delete the
account details. Either answer will do. Then try again. Common causes:

- The code expired. Scan it soon after it appears.
- The account already has five linked devices, which is Signal's limit.
  Remove one on your phone.
- There is no [connection](#sigchat-does-not-connect-what-can-i-check).

If sigchat says that settings from a previous link are still stored, use
["Wipe and quit"](#how-do-i-remove-my-account-from-the-precursor) in the
F1 menu, as it tells you, and link again.

### What does "Signal refuses this device" mean?

Usually that the device is no longer linked to your account. Either
somebody removed it on your phone, or Signal removed it because it was
offline too long. The source of Signal's server allows a linked device 45
days. The message appears once the server has refused the device several
times over at least three minutes. Nothing is deleted.

Look under Linked devices in Signal on your phone:

- If the device is still listed, wait. sigchat tries again every ten
  minutes and says so when Signal accepts it.
- If it is not listed, press F1 and choose "Link new account". sigchat
  asks "Link again?". Yes deletes the old account, keys, contacts and
  messages from the Precursor and closes sigchat. Restart the Precursor
  and link as above. If sigchat says "Already linked." instead, it has
  been restarted in the meantime: wait until the message about the
  refusal comes back.

## Keys and menus

### What do the keys do?

| Key | What it does |
|---|---|
| F1 | Account and settings |
| F2 | Conversation list |
| F3 | New message |
| F4 | Help |
| Up, down | Move through the list, or through the messages of a conversation |
| Right | Open the selected conversation |
| Enter | Open the selected conversation, or send what you typed |
| Left | sigchat's own menu, or the cursor if you have typed something |
| Centre key | The system's main menu |

The newest conversation is at the bottom of the list, and Enter opens it
unless you have selected another. In a
[message request](#what-is-a-message-request) the arrow keys answer it.

### What is in the menus?

F1 opens "Account and settings". "Profile info" shows your phone number,
the device name and your account identifier (`aci`). "Link new account"
and "Wipe and quit" are described on this page. "Server address",
"Switch Account (Plausible Deniability)" and "Stranger danger" only show
a note about a plan.

The left arrow opens a menu with "Conversations...", "Link device",
"Help" and "Close menu". "Link device" does the same as "Link new
account" under F1. After you type something or press Enter, the left
arrow moves the cursor instead; press up, and it opens the menu again.
The "Help" there is outdated and says that the function keys do nothing.
Use F4.

## Messages

### How do I write to someone new?

Press F3 and enter a Signal username, such as `name.1234`, or an account
identifier. A phone number does not work. Usernames have not been tried
on the device.

### What is a message request?

A first message from a person or group arrives as a request, marked with
`?` in the list. This includes people you already know, until you write
to them from sigchat or, once it is linked, from your phone.

Open the request, then press right to accept it, down to delete it, or
up to see who is asking. Replying to a person also accepts. When you
delete a request, sigchat asks whether to block the sender, but blocking
does not work yet: they can write again.

### Why do I see `uuid:` and some letters instead of a name?

sigchat does not know the name yet. It takes the name from the sender's
Signal profile, which it fetches when a message from them arrives. If
that fails, you see the phone number if sigchat has it, or `uuid:` and
the first eight characters of the account identifier. sigchat tries
again when they next write.

sigchat does not ask your phone for your contacts, so do not expect the
names you gave people there.

### Where are my older messages?

sigchat shows only the five most recent messages, counted across all
conversations. After a restart the list is empty until something new
arrives, and requests you had not answered are gone from it too. The
messages stay stored on the device, but sigchat cannot show them.

### Why did a message not arrive?

- It had no text. Pictures, voice notes, stickers and reactions are not
  shown.
- It was a first message from someone who has only your phone number.
  Write to them first.
- It is waiting as a message request.
- sigchat is not [connected](#sigchat-does-not-connect-what-can-i-check).

Messages to a group are shown, but you cannot reply to them.

### What do the marks on my messages mean?

| In a conversation | In the list | Meaning |
|---|---|---|
| no mark | sending | Not confirmed yet |
| one check mark | sent | Signal's server has it |
| two check marks | delivered | The other person's device has it |
| cross, "not sent" | NOT SENT | It failed, or could not be confirmed |

sigchat never shows whether a message was read. Sending is slow: in
the tests of this version a message took up to 11 seconds to arrive,
and in tests of earlier builds up to 97. A message marked "not
sent" may still have arrived if the connection broke at the wrong
moment, so ask before you send it twice.

## Connection and clock

### sigchat does not connect. What can I check?

The first screen shows "signal status", which should go from "connecting"
to "connected".

- Wi-Fi is set up in Shellchat, the system's command line, not in sigchat.
  [BUILDING.md](BUILDING.md#wi-fi) has the commands. `wlan status` shows
  whether you are connected, and `net ping chat.signal.org` whether
  Signal's server can be found. The Precursor sees only 2.4 GHz networks.
- If the [clock](#why-does-sigchat-ask-change-the-clock) is far off, every
  connection fails, because Signal's certificate looks invalid. With a
  clock that is behind, the serial log says
  `invalid peer certificate: NotValidYet`.
- "Receive: no connection to Signal, still trying" means that sigchat
  has been offline for some minutes. It tries again every two minutes,
  and at once when you send something. You need not restart it.

### Why does sigchat ask "Change the clock?"

At each start on a Precursor it compares the clock with the time server
`time.google.com`. If they differ by more than five minutes, it shows both
times and asks.

- Yes sets the clock to the network's time.
- No, which is selected at first, leaves the clock alone. sigchat does
  not ask again until its next start.

The server's answer is not authenticated. Whoever controls the network
can choose the time it offers, within limits: not before sigchat was
built, and not more than five years after that. So compare it with a
watch. The times are in UTC; allow for your time zone. If you are not
sure, choose No.

A clock that was never set is set without a question, and sigchat tells
you the new time. To set it by hand, open the main menu, then
Preferences, then "Set time".

While the server gives no usable answer, sigchat tries again, at least
every ten minutes.

### Why do the times end in Z?

They are in UTC, because the device has no time zone set or its zone is
UTC. Choose "Set timezone" in Preferences.

## Wiping

### How do I remove my account from the Precursor?

Press F1, choose "Wipe and quit" and answer Yes. No is selected at
first. This deletes the account, its keys, contacts, profiles, all
stored messages and your answers to message requests, and it cannot be
undone. Then sigchat closes. Restart the Precursor before you use it
again. If sigchat says that the wipe did not fully complete, repeat it.

The wipe does not tell Signal. Remove the device under Linked devices on
your phone as well.

### What if I lose the Precursor?

Remove it under Linked devices on your phone. It can then no longer send
or receive as you. Messages already stored on it stay there, protected
by the unlock PIN that you enter when the Precursor starts.

## Reporting a bug

Open an issue at
[betrusted-io/sigchat](https://github.com/betrusted-io/sigchat/issues)
and say:

- which version you run. The first screen shows it after "sigchat v".
  The number does not change with every build, so add the commit you
  built;
- whether you use a Precursor or hosted mode;
- what you did, what you expected and what happened, with the exact text
  of any error.

Leave out phone numbers, account identifiers, your unlock PIN, passwords
and pictures of the QR code. Read the serial log before you attach it, because it can hold
private data; [The serial log](docs/ARCHITECTURE.md#the-serial-log) says
which.

Do not report a security problem in a public issue.
[CONTRIBUTING.md](CONTRIBUTING.md) says how to report one.
