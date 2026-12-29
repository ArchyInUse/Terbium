//! CPU tests: every instruction, the flags, cycle counts, interrupts and HALT.
//!
//! One program, so `cargo test` reports all of them in one summary. They run
//! on the bus picked by `TERBIUM_BUS` (see `common`).

#[path = "../common/mod.rs"]
mod common;

mod arithmetic;
mod arithmetic16;
mod basic;
mod cb_bits;
mod cb_shifts;
mod daa;
mod flags;
mod halt;
mod inc_dec;
mod interrupts;
mod jumps;
mod load;
mod logic;
mod rotate;
mod stack;
