//! DAA: corrects A after adding or subtracting two BCD numbers.
//!
//! After an addition (N = 0): add $06 if H is set or the low digit is above 9,
//! and add $60 (setting C) if C is set or A is above $99.
//! After a subtraction (N = 1): subtract $06 if H is set, subtract $60 if C is set.
//! C is never cleared. Z comes from the result, H is cleared, N is kept.
//!
//! Each test does LD A / LD B / ADD or SUB / DAA (24 cycles) unless it says otherwise.
//!
//! Each test runs `tests/asm/<test name>.asm`.

mod common;

use common::{assert_flags, run_rom};

/// 12 + 34 = 46: valid BCD already, nothing to fix.
#[test]
fn daa_after_add_no_adjust_needed() {
    run_rom("daa_after_add_no_adjust_needed", |gb| {
        assert_eq!(gb.registers().a, 0x46);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 24);
    });
}

/// 15 + 27: binary gives $3C, the low digit is above 9, so +$06 gives 42.
#[test]
fn daa_after_add_low_digit_over_9() {
    run_rom("daa_after_add_low_digit_over_9", |gb| {
        assert_eq!(gb.registers().a, 0x42);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 24);
    });
}

/// 09 + 09: binary gives $12 with H set, so +$06 gives 18.
#[test]
fn daa_after_add_half_carry() {
    run_rom("daa_after_add_half_carry", |gb| {
        assert_eq!(gb.registers().a, 0x18);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 24);
    });
}

/// 90 + 20: binary gives $B0, above $99, so +$60 gives $10 with C set (110).
#[test]
fn daa_after_add_high_digit_over_9() {
    run_rom("daa_after_add_high_digit_over_9", |gb| {
        assert_eq!(gb.registers().a, 0x10);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 24);
    });
}

/// 90 + 70: binary gives $00 with C set. DAA adds $60, which doesn't overflow,
/// but C must stay set (the answer is 160).
#[test]
fn daa_after_add_keeps_carry() {
    run_rom("daa_after_add_keeps_carry", |gb| {
        assert_eq!(gb.registers().a, 0x60);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 24);
    });
}

/// 99 + 01: binary gives $9A, both fixes apply, $9A + $66 wraps to $00. Z and C set (100).
#[test]
fn daa_after_add_wraps_to_zero() {
    run_rom("daa_after_add_wraps_to_zero", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, false, false, true);
        assert_eq!(gb.cycles(), 24);
    });
}

/// 42 - 15: binary gives $2D with H set, so -$06 gives 27. N stays set.
#[test]
fn daa_after_sub_half_borrow() {
    run_rom("daa_after_sub_half_borrow", |gb| {
        assert_eq!(gb.registers().a, 0x27);
        assert_flags(gb, false, true, false, false);
        assert_eq!(gb.cycles(), 24);
    });
}

/// 10 - 20: binary gives $F0 with C set, so -$60 gives 90 (as in 110 - 20).
/// The subtraction doesn't underflow, but C must stay set.
#[test]
fn daa_after_sub_keeps_carry() {
    run_rom("daa_after_sub_keeps_carry", |gb| {
        assert_eq!(gb.registers().a, 0x90);
        assert_flags(gb, false, true, false, true);
        assert_eq!(gb.cycles(), 24);
    });
}

/// 25 - 25 = 00: nothing to fix, Z and N stay set.
#[test]
fn daa_after_sub_to_zero() {
    run_rom("daa_after_sub_to_zero", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, true, false, false);
        assert_eq!(gb.cycles(), 24);
    });
}

/// Counts from 0 in BCD with ADD A, 1 / DAA, 100 times. 99 + 1 wraps to 00
/// with C set. The final DEC B then sets Z and N and clears H, but leaves C.
#[test]
fn daa_bcd_counter() {
    run_rom("daa_bcd_counter", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_eq!(gb.registers().b, 0x00);
        assert_flags(gb, true, true, false, true);
        // 8 (LD B) + 4 (XOR) + 100 * (8 ADD + 4 DAA + 4 DEC) + 99 * 12 + 8 (JR)
        assert_eq!(gb.cycles(), 2808);
    });
}
