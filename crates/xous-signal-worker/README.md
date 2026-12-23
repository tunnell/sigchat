# xous-signal-worker

The thread that runs presage. `run_signal_worker` starts it;
`src/cmd.rs` defines the `Cmd` values it accepts and the `Event` values
it sends back. [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md) follows
a message through it.

- presage's `Manager` belongs to one task, `manager_task`, which either
  receives or carries out one operation. A send or a lookup therefore
  closes the receive stream and opens it again afterwards.
- A panic during a send is caught and reported as `Event::SendError`.
  This crate catches no other panic.
- `src/refusal.rs` decides when repeated refusals by the server mean that
  the device has been removed: five in a row, over at least three
  minutes.
