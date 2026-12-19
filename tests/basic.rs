//! General check that loading, fetching, executing, writing memory and cycle
//! counting all work together.

mod common;

use common::{assert_flags, run_program};

#[test]
fn load_add_and_store() {
    let program = [
        0x3E, 0x05,       // LD A, $05
        0x06, 0x03,       // LD B, $03
        0x80,             // ADD A, B         A = $08
        0xEA, 0x00, 0xC0, // LD [$C000], A
        0x00,             // NOP
    ];

    let gb = run_program(&program);

    assert_eq!(gb.registers().a, 0x08);
    assert_eq!(gb.registers().b, 0x03);
    assert_eq!(gb.pc(), 0x0009);
    assert_eq!(gb.read(0xC000), 0x08);
    assert_eq!(gb.cycles(), 40); // 8 + 8 + 4 + 16 + 4
    assert_flags(&gb, false, false, false, false);
}
