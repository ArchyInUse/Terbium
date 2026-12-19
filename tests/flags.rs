//! Flag behaviour of the arithmetic instructions (DMG / SM83).
//!
//! Flags live in the top 4 bits of F:  Z N H C
//!   Z: result was 0
//!   N: last operation was a subtraction
//!   H: carry out of bit 3 (or borrow into bit 4 for subtraction)
//!   C: carry out of bit 7 (or borrow, for subtraction)
//!
//! Opcodes used here besides the loads:
//!   $80 ADD A, B   $90 SUB A, B   $98 SBC A, B   (4 T-cycles each)

mod common;

use common::{assert_flags, run_program};

/// One instruction setting all four flags at once.
///
/// N=1 means it has to be a subtraction, but a plain SUB that gives 0 means
/// A == B, so nothing borrowed and H and C stay 0. SBC also subtracts the
/// carry flag, which gets around this: $00 - $FF - 1 = -$100, which is $00
/// in 8 bits, and both nibbles borrow. So all four flags end up set.
#[test]
fn all_four_flags_at_once() {
    let program = [
        0x3E, 0xFF, // LD A, $FF
        0x06, 0x01, // LD B, $01
        0x80,       // ADD A, B    A = $00, flags Z-HC: sets the carry SBC needs
        0x06, 0xFF, // LD B, $FF   (loads don't touch flags)
        0x98,       // SBC A, B    $00 - $FF - 1 = $00, flags ZNHC
    ];

    let gb = run_program(&program);

    assert_eq!(gb.registers().a, 0x00);
    assert_eq!(gb.registers().f, 0xF0);
    assert_flags(&gb, true, true, true, true);
    assert_eq!(gb.cycles(), 32); // 8 + 8 + 4 + 8 + 4
}

// ---- ADD A, B ----

#[test]
fn add_half_carry_only() {
    let program = [
        0x3E, 0x0F, // LD A, $0F
        0x06, 0x01, // LD B, $01
        0x80,       // ADD A, B    $0F + $01 = $10, carry out of bit 3
    ];

    let gb = run_program(&program);

    assert_eq!(gb.registers().a, 0x10);
    assert_flags(&gb, false, false, true, false);
}

#[test]
fn add_overflow_sets_zero_half_carry_and_carry() {
    let program = [
        0x3E, 0xFF, // LD A, $FF
        0x06, 0x01, // LD B, $01
        0x80,       // ADD A, B    $FF + $01 = $100, wraps to $00
    ];

    let gb = run_program(&program);

    assert_eq!(gb.registers().a, 0x00);
    assert_flags(&gb, true, false, true, true);
}

#[test]
fn add_carry_without_half_carry() {
    let program = [
        0x3E, 0xF0, // LD A, $F0
        0x06, 0x20, // LD B, $20
        0x80,       // ADD A, B    $F0 + $20 = $110: carry out of bit 7, low nibbles 0 + 0
    ];

    let gb = run_program(&program);

    assert_eq!(gb.registers().a, 0x10);
    assert_flags(&gb, false, false, false, true);
}

#[test]
fn add_clears_flags_from_previous_add() {
    let program = [
        0x3E, 0xFF, // LD A, $FF
        0x06, 0x01, // LD B, $01
        0x80,       // ADD A, B    flags Z-HC
        0x3E, 0x01, // LD A, $01
        0x80,       // ADD A, B    $01 + $01 = $02, every flag must be cleared again
    ];

    let gb = run_program(&program);

    assert_eq!(gb.registers().a, 0x02);
    assert_flags(&gb, false, false, false, false);
}

// ---- SUB A, B ----

#[test]
fn sub_equal_values_sets_zero_and_subtract() {
    let program = [
        0x3E, 0x05, // LD A, $05
        0x06, 0x05, // LD B, $05
        0x90,       // SUB A, B    $05 - $05 = $00
    ];

    let gb = run_program(&program);

    assert_eq!(gb.registers().a, 0x00);
    assert_flags(&gb, true, true, false, false);
}

#[test]
fn sub_half_borrow() {
    let program = [
        0x3E, 0x10, // LD A, $10
        0x06, 0x01, // LD B, $01
        0x90,       // SUB A, B    $10 - $01 = $0F, low nibble 0 - 1 borrows from bit 4
    ];

    let gb = run_program(&program);

    assert_eq!(gb.registers().a, 0x0F);
    assert_flags(&gb, false, true, true, false);
}

#[test]
fn sub_full_borrow_sets_carry() {
    let program = [
        0x3E, 0x01, // LD A, $01
        0x06, 0x02, // LD B, $02
        0x90,       // SUB A, B    $01 - $02 = -1, wraps to $FF
    ];

    let gb = run_program(&program);

    assert_eq!(gb.registers().a, 0xFF);
    assert_flags(&gb, false, true, true, true);
}

#[test]
fn add_after_sub_clears_subtract_flag() {
    let program = [
        0x3E, 0x05, // LD A, $05
        0x06, 0x05, // LD B, $05
        0x90,       // SUB A, B    flags ZN--
        0x3E, 0x01, // LD A, $01
        0x80,       // ADD A, B    $01 + $05 = $06, N must go back to 0
    ];

    let gb = run_program(&program);

    assert_eq!(gb.registers().a, 0x06);
    assert_flags(&gb, false, false, false, false);
}
