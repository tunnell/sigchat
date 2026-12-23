# xous-pddb-ipc

A client for the PDDB service with only the calls that
`presage-store-pddb` needs. It exists so that the store does not depend
on xous-core's own `pddb` crate, which brings many other services with
it.

The numbers and structures in `src/api.rs` are copies of those in
xous-core's `services/pddb/src/api.rs` and must stay equal to them.
Nothing checks this when you build, and the crate has no tests of its
own. Compare the two files whenever the xous-core fork moves.

One call has no counterpart: xous-core's service does not know
`WriteKeyBatch` (57). It fails, and the store then writes the entries one
by one.
