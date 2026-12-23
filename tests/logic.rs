//! AND / XOR / OR.
//!
//! Only Z depends on the values. The rest are fixed:
//!   AND: N=0 H=1 C=0      XOR / OR: N=0 H=0 C=0
//! Tests that check flags get cleared start with
//!     LD A, $FF / LD B, $01 / ADD A, B
//! which leaves flags Z-HC.
//!
//! Each test runs `tests/asm/<test name>.asm`.

mod common;

use common::{assert_flags, run_rom};

/// Carry set beforehand. $F0 & $3C = $30: H set, C cleared.
#[test]
fn and_sets_half_carry_clears_carry() {
    run_rom("and_sets_half_carry_clears_carry", |gb| {
        assert_eq!(gb.registers().a, 0x30);
        assert_flags(gb, false, false, true, false);
    });
}

/// $F0 & $0F = $00: Z and H.
#[test]
fn and_to_zero() {
    run_rom("and_to_zero", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, false, true, false);
    });
}

/// AND A, A leaves A unchanged, but still sets H.
#[test]
fn and_a_with_itself() {
    run_rom("and_a_with_itself", |gb| {
        assert_eq!(gb.registers().a, 0x5A);
        assert_flags(gb, false, false, true, false);
    });
}

/// Flags Z-HC beforehand. XOR A, A always gives 0 and clears everything but Z.
#[test]
fn xor_a_with_itself_clears_a() {
    run_rom("xor_a_with_itself_clears_a", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, false, false, false);
    });
}

/// $FF ^ $0F = $F0.
#[test]
fn xor_flips_bits() {
    run_rom("xor_flips_bits", |gb| {
        assert_eq!(gb.registers().a, 0xF0);
        assert_flags(gb, false, false, false, false);
    });
}

/// Flags Z-HC beforehand. $F0 | $0F = $FF, and every flag gets cleared.
#[test]
fn or_combines_and_clears_flags() {
    run_rom("or_combines_and_clears_flags", |gb| {
        assert_eq!(gb.registers().a, 0xFF);
        assert_flags(gb, false, false, false, false);
    });
}

/// $00 | $00 = $00: Z only.
#[test]
fn or_zero() {
    run_rom("or_zero", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, false, false, false);
    });
}

/// AND / XOR / OR A, [HL] with [HL] = $0F:
/// $FF & $0F = $0F, $0F ^ $0F = $00, $00 | $0F = $0F.
#[test]
fn logic_on_hl_memory() {
    run_rom("logic_on_hl_memory", |gb| {
        assert_eq!(gb.registers().a, 0x0F);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 56); // 12 + 12 + 8 + 3 * 8
    });
}

// ---- n8 operands ----

/// AND A, n8: $F0 & $3C = $30.
#[test]
fn and_n8() {
    run_rom("and_n8", |gb| {
        assert_eq!(gb.registers().a, 0x30);
        assert_flags(gb, false, false, true, false);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// XOR A, n8: $FF ^ $FF = $00.
#[test]
fn xor_n8() {
    run_rom("xor_n8", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, false, false, false);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// OR A, n8: $F0 | $0F = $FF.
#[test]
fn or_n8() {
    run_rom("or_n8", |gb| {
        assert_eq!(gb.registers().a, 0xFF);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}
