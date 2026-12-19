//! General check that loading, fetching, executing, writing memory and cycle
//! counting all work together.

mod common;

use common::{assert_flags, run_rom};

#[test]
fn load_add_and_store() {
    run_rom("load_add_and_store", |gb| {
        assert_eq!(gb.registers().a, 0x08);
        assert_eq!(gb.registers().b, 0x03);
        assert_eq!(gb.pc(), 0x0009);
        assert_eq!(gb.read(0xC000), 0x08);
        assert_eq!(gb.cycles(), 40); // 8 + 8 + 4 + 16 + 4
        assert_flags(gb, false, false, false, false);
    });
}

/// A loop: LD A, 5, then DEC A / JR NZ back to the DEC until A hits 0.
/// The jump is taken 4 times and falls through on the 5th.
#[test]
fn countdown() {
    run_rom("countdown", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_eq!(gb.pc(), 0x0005);
        assert_eq!(gb.cycles(), 84); // 8 + 5 * 4 (DEC) + 4 * 12 (JR taken) + 8 (JR not taken)
        assert_flags(gb, true, true, false, false); // last DEC: 1 - 1 = 0, no half borrow, C untouched
    });
}
