//! The accumulator rotates: RLCA, RRCA, RLA, RRA.
//!
//! RLCA / RRCA rotate A by itself: the bit that falls off one end comes back
//! in at the other end, and is also copied into C.
//! RLA / RRA rotate through the carry: the old C goes in, the bit that falls
//! off becomes the new C. That's a 9-bit rotation, so 9 of them is a no-op.
//!
//! All four always clear Z, N and H, even when A ends up as 0. All take 4 cycles.
//!
//! Tests that need C set beforehand start with LD A, $FF / LD B, $01 /
//! ADD A, B (20 cycles). OR A, A is used to make sure C is clear.
//!
//! Each test runs `tests/asm/<test name>.asm`.

mod common;

use common::{assert_flags, run_rom};

/// $85 = 1000_0101 -> 0000_1011, bit 7 also goes into C.
#[test]
fn rlca_moves_bit7_to_bit0_and_carry() {
    run_rom("rlca_moves_bit7_to_bit0_and_carry", |gb| {
        assert_eq!(gb.registers().a, 0x0B);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 12); // 8 + 4
    });
}

/// SUB A, A leaves A = 0 with Z and N set. RLCA keeps A at 0 but clears Z and N.
#[test]
fn rlca_clears_zero_even_when_a_is_zero() {
    run_rom("rlca_clears_zero_even_when_a_is_zero", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 8); // 4 + 4
    });
}

/// AND sets H. RLCA clears it.
#[test]
fn rlca_clears_half_carry() {
    run_rom("rlca_clears_half_carry", |gb| {
        assert_eq!(gb.registers().a, 0x80);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 16); // 8 + 4 + 4
    });
}

/// 8 RLCAs bring A back to where it started. C ends up as bit 0 of $A5.
#[test]
fn rlca_eight_times_is_identity() {
    run_rom("rlca_eight_times_is_identity", |gb| {
        assert_eq!(gb.registers().a, 0xA5);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 40); // 8 + 8 * 4
    });
}

/// $01 -> $80, bit 0 also goes into C.
#[test]
fn rrca_moves_bit0_to_bit7_and_carry() {
    run_rom("rrca_moves_bit0_to_bit7_and_carry", |gb| {
        assert_eq!(gb.registers().a, 0x80);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 12); // 8 + 4
    });
}

/// C starts set, but RRCA ignores the old C: $3C -> $1E and C = old bit 0 = 0.
#[test]
fn rrca_even_value_clears_carry() {
    run_rom("rrca_even_value_clears_carry", |gb| {
        assert_eq!(gb.registers().a, 0x1E);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 32); // 20 + 8 + 4
    });
}

/// C starts set: $05 -> 0000_1010 plus the old carry in bit 0 = $0B. New C = 0.
#[test]
fn rla_shifts_carry_into_bit0() {
    run_rom("rla_shifts_carry_into_bit0", |gb| {
        assert_eq!(gb.registers().a, 0x0B);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 32); // 20 + 8 + 4
    });
}

/// C starts clear: $80 -> $00 and bit 7 goes into C only. Z stays clear.
#[test]
fn rla_bit7_goes_to_carry_only() {
    run_rom("rla_bit7_goes_to_carry_only", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 16); // 8 + 4 + 4
    });
}

/// RLA is a 9-bit rotation through C, so 9 of them give back $A5 with C clear.
#[test]
fn rla_nine_times_is_identity() {
    run_rom("rla_nine_times_is_identity", |gb| {
        assert_eq!(gb.registers().a, 0xA5);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 48); // 8 + 4 + 9 * 4
    });
}

/// C starts set: $0A -> 0000_0101 plus the old carry in bit 7 = $85. New C = 0.
#[test]
fn rra_shifts_carry_into_bit7() {
    run_rom("rra_shifts_carry_into_bit7", |gb| {
        assert_eq!(gb.registers().a, 0x85);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 32); // 20 + 8 + 4
    });
}

/// C starts clear: $01 -> $00 and bit 0 goes into C only. Z stays clear.
#[test]
fn rra_bit0_goes_to_carry_only() {
    run_rom("rra_bit0_goes_to_carry_only", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 16); // 8 + 4 + 4
    });
}

/// 9 RRAs give back $A5 with C clear.
#[test]
fn rra_nine_times_is_identity() {
    run_rom("rra_nine_times_is_identity", |gb| {
        assert_eq!(gb.registers().a, 0xA5);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 48); // 8 + 4 + 9 * 4
    });
}
