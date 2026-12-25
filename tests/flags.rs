//! Flag behaviour of the arithmetic instructions (DMG / SM83).
//!
//! Flags live in the top 4 bits of F:  Z N H C
//!   Z: result was 0
//!   N: last operation was a subtraction
//!   H: carry out of bit 3 (or borrow into bit 4 for subtraction)
//!   C: carry out of bit 7 (or borrow, for subtraction)
//!
//! Also the flag instructions: CPL (flips A, sets N and H), SCF (sets C),
//! CCF (flips C). SCF and CCF clear N and H. None of them touch Z.
//!
//! Each test runs `tests/asm/<test name>.asm`.

mod common;

use common::{assert_flags, run_rom};

/// One instruction setting all four flags at once.
///
/// N=1 means it has to be a subtraction, but a plain SUB that gives 0 means
/// A == B, so nothing borrowed and H and C stay 0. SBC also subtracts the
/// carry flag, which gets around this: $00 - $FF - 1 = -$100, which is $00
/// in 8 bits, and both nibbles borrow. So all four flags end up set.
#[test]
fn all_four_flags_at_once() {
    run_rom("all_four_flags_at_once", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_eq!(gb.registers().f, 0xF0);
        assert_flags(gb, true, true, true, true);
        assert_eq!(gb.cycles(), 32); // 8 + 8 + 4 + 8 + 4
    });
}

// ---- ADD A, B ----

/// $0F + $01 = $10, carry out of bit 3.
#[test]
fn add_half_carry_only() {
    run_rom("add_half_carry_only", |gb| {
        assert_eq!(gb.registers().a, 0x10);
        assert_flags(gb, false, false, true, false);
    });
}

/// $FF + $01 = $100, wraps to $00.
#[test]
fn add_overflow_sets_zero_half_carry_and_carry() {
    run_rom("add_overflow_sets_zero_half_carry_and_carry", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, false, true, true);
    });
}

/// $F0 + $20 = $110: carry out of bit 7, low nibbles 0 + 0.
#[test]
fn add_carry_without_half_carry() {
    run_rom("add_carry_without_half_carry", |gb| {
        assert_eq!(gb.registers().a, 0x10);
        assert_flags(gb, false, false, false, true);
    });
}

/// First ADD sets Z-HC, then $01 + $01 = $02 must clear every flag again.
#[test]
fn add_clears_flags_from_previous_add() {
    run_rom("add_clears_flags_from_previous_add", |gb| {
        assert_eq!(gb.registers().a, 0x02);
        assert_flags(gb, false, false, false, false);
    });
}

// ---- SUB A, B ----

/// $05 - $05 = $00.
#[test]
fn sub_equal_values_sets_zero_and_subtract() {
    run_rom("sub_equal_values_sets_zero_and_subtract", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, true, false, false);
    });
}

/// $10 - $01 = $0F, low nibble 0 - 1 borrows from bit 4.
#[test]
fn sub_half_borrow() {
    run_rom("sub_half_borrow", |gb| {
        assert_eq!(gb.registers().a, 0x0F);
        assert_flags(gb, false, true, true, false);
    });
}

/// $01 - $02 = -1, wraps to $FF.
#[test]
fn sub_full_borrow_sets_carry() {
    run_rom("sub_full_borrow_sets_carry", |gb| {
        assert_eq!(gb.registers().a, 0xFF);
        assert_flags(gb, false, true, true, true);
    });
}

/// SUB leaves ZN--, then $01 + $05 = $06 must put N back to 0.
#[test]
fn add_after_sub_clears_subtract_flag() {
    run_rom("add_after_sub_clears_subtract_flag", |gb| {
        assert_eq!(gb.registers().a, 0x06);
        assert_flags(gb, false, false, false, false);
    });
}

/// CPL flips every bit of A and sets N and H.
#[test]
fn cpl_flips_every_bit() {
    run_rom("cpl_flips_every_bit", |gb| {
        assert_eq!(gb.registers().a, 0xCA); // !$35
        assert_flags(gb, false, true, true, false);
        assert_eq!(gb.cycles(), 12); // 8 + 4
    });
}

/// CPL leaves Z and C alone. $FF + $01 sets Z, H and C; after CPL A is $FF
/// but Z is still set, because CPL doesn't recalculate it.
#[test]
fn cpl_keeps_zero_and_carry() {
    run_rom("cpl_keeps_zero_and_carry", |gb| {
        assert_eq!(gb.registers().a, 0xFF);
        assert_flags(gb, true, true, true, true);
        assert_eq!(gb.cycles(), 24); // 8 + 8 + 4 + 4
    });
}

/// DEC A from $00 sets N and H. SCF sets C and clears both.
#[test]
fn scf_clears_subtract_and_half_carry() {
    run_rom("scf_clears_subtract_and_half_carry", |gb| {
        assert_eq!(gb.registers().a, 0xFF);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 12); // 4 + 4 + 4
    });
}

/// XOR A sets Z. SCF leaves it set.
#[test]
fn scf_keeps_zero() {
    run_rom("scf_keeps_zero", |gb| {
        assert_flags(gb, true, false, false, true);
        assert_eq!(gb.cycles(), 8); // 4 + 4
    });
}

/// XOR A clears C, so CCF sets it. Z stays set.
#[test]
fn ccf_sets_carry_when_clear() {
    run_rom("ccf_sets_carry_when_clear", |gb| {
        assert_flags(gb, true, false, false, true);
        assert_eq!(gb.cycles(), 8); // 4 + 4
    });
}

/// $FF + $01 sets Z, H and C. CCF clears C and H, and leaves Z.
#[test]
fn ccf_clears_carry_when_set() {
    run_rom("ccf_clears_carry_when_set", |gb| {
        assert_flags(gb, true, false, false, false);
        assert_eq!(gb.cycles(), 24); // 8 + 8 + 4 + 4
    });
}

/// DEC A from $00 sets N and H with C clear. CCF sets C and clears N and H.
#[test]
fn ccf_clears_subtract_and_half_carry() {
    run_rom("ccf_clears_subtract_and_half_carry", |gb| {
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 12); // 4 + 4 + 4
    });
}

/// SCF then CCF: set, then flipped back to clear.
#[test]
fn scf_then_ccf_clears_carry() {
    run_rom("scf_then_ccf_clears_carry", |gb| {
        assert_flags(gb, true, false, false, false);
        assert_eq!(gb.cycles(), 12); // 4 + 4 + 4
    });
}
