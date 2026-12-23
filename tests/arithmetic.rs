//! ADD / ADC / SUB / SBC / CP with every kind of operand, focused on the
//! carry-in edge cases. (The basic ADD A, B / SUB A, B flag cases are in flags.rs.)
//!
//! Tests that need the carry flag set start with
//!     LD A, $FF / LD B, $01 / ADD A, B
//! which leaves A = $00 and flags Z-HC (20 T-cycles). Every other test starts
//! with all flags clear, since that's how the registers start.
//!
//! Each test runs `tests/asm/<test name>.asm`.

mod common;

use common::{assert_flags, run_rom};

// ---- ADD ----

/// ADD A, A: $88 + $88 = $110. Both nibbles carry.
#[test]
fn add_a_to_itself() {
    run_rom("add_a_to_itself", |gb| {
        assert_eq!(gb.registers().a, 0x10);
        assert_flags(gb, false, false, true, true);
        assert_eq!(gb.cycles(), 12); // 8 + 4
    });
}

/// ADD A, C/D/E/H/L in a row: 1 + 1 + 2 + 3 + 4 + 5 = $10.
/// The last one ($0B + $05) carries out of bit 3.
#[test]
fn add_from_every_register() {
    run_rom("add_from_every_register", |gb| {
        assert_eq!(gb.registers().a, 0x10);
        assert_flags(gb, false, false, true, false);
        assert_eq!(gb.cycles(), 68); // 6 * 8 + 5 * 4
    });
}

/// ADD A, [HL]: $01 + $0F = $10, and the memory read costs 8 cycles.
#[test]
fn add_from_hl_memory() {
    run_rom("add_from_hl_memory", |gb| {
        assert_eq!(gb.registers().a, 0x10);
        assert_flags(gb, false, false, true, false);
        assert_eq!(gb.cycles(), 40); // 12 + 12 + 8 + 8
    });
}

/// Carry set, then ADD (not ADC): $01 + $01 must be $02, not $03.
#[test]
fn add_ignores_carry_in() {
    run_rom("add_ignores_carry_in", |gb| {
        assert_eq!(gb.registers().a, 0x02);
        assert_flags(gb, false, false, false, false);
    });
}

// ---- ADC ----

/// Carry clear: ADC is just ADD. $0E + $01 + 0 = $0F.
#[test]
fn adc_without_carry_is_add() {
    run_rom("adc_without_carry_is_add", |gb| {
        assert_eq!(gb.registers().a, 0x0F);
        assert_flags(gb, false, false, false, false);
    });
}

/// $01 + $FF + 1 = $101. Folding the carry into the value first ($FF + 1)
/// would wrap to $00 and lose both carries.
#[test]
fn adc_carry_in_with_value_ff() {
    run_rom("adc_carry_in_with_value_ff", |gb| {
        assert_eq!(gb.registers().a, 0x01);
        assert_flags(gb, false, false, true, true);
    });
}

/// $FF + $00 + 1 = $100. Only the carry-in pushes it over.
#[test]
fn adc_carry_in_alone_overflows() {
    run_rom("adc_carry_in_alone_overflows", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, false, true, true);
    });
}

/// $0F + $00 + 1 = $10. Only the carry-in causes the half carry.
#[test]
fn adc_carry_in_alone_half_carry() {
    run_rom("adc_carry_in_alone_half_carry", |gb| {
        assert_eq!(gb.registers().a, 0x10);
        assert_flags(gb, false, false, true, false);
    });
}

/// ADC A, [HL] with carry set: $20 + $10 + 1 = $31.
#[test]
fn adc_from_hl_memory() {
    run_rom("adc_from_hl_memory", |gb| {
        assert_eq!(gb.registers().a, 0x31);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 60); // 20 + 12 + 12 + 8 + 8
    });
}

// ---- SUB ----

/// SUB A, A is always 0, with no borrows.
#[test]
fn sub_a_from_itself() {
    run_rom("sub_a_from_itself", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, true, false, false);
    });
}

/// SUB A, [HL]: $10 - $01 = $0F, borrowing from bit 4.
#[test]
fn sub_from_hl_memory() {
    run_rom("sub_from_hl_memory", |gb| {
        assert_eq!(gb.registers().a, 0x0F);
        assert_flags(gb, false, true, true, false);
        assert_eq!(gb.cycles(), 40); // 12 + 12 + 8 + 8
    });
}

/// Carry set, then SUB (not SBC): $05 - $05 must be $00, not $FF.
#[test]
fn sub_ignores_carry_in() {
    run_rom("sub_ignores_carry_in", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, true, false, false);
    });
}

// ---- SBC ----

/// Carry clear: SBC is just SUB. $05 - $03 - 0 = $02.
#[test]
fn sbc_without_carry_is_sub() {
    run_rom("sbc_without_carry_is_sub", |gb| {
        assert_eq!(gb.registers().a, 0x02);
        assert_flags(gb, false, true, false, false);
    });
}

/// $10 - $0F - 1 = $00. The low nibble borrows ($0 - $F - 1), the full value doesn't.
#[test]
fn sbc_carry_in_makes_zero() {
    run_rom("sbc_carry_in_makes_zero", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, true, true, false);
    });
}

/// $00 - $00 - 1 = $FF. Only the carry-in causes both borrows.
#[test]
fn sbc_carry_in_alone_borrows() {
    run_rom("sbc_carry_in_alone_borrows", |gb| {
        assert_eq!(gb.registers().a, 0xFF);
        assert_flags(gb, false, true, true, true);
    });
}

/// $FF - $FF - 1 = $FF. Value + carry is $100, which doesn't fit in a u8.
#[test]
fn sbc_carry_in_with_value_ff() {
    run_rom("sbc_carry_in_with_value_ff", |gb| {
        assert_eq!(gb.registers().a, 0xFF);
        assert_flags(gb, false, true, true, true);
    });
}

// ---- CP ----

/// Equal values: Z set, and A is left alone.
#[test]
fn cp_equal() {
    run_rom("cp_equal", |gb| {
        assert_eq!(gb.registers().a, 0x42);
        assert_flags(gb, true, true, false, false);
    });
}

/// A < value: C set (A would have to borrow), A unchanged.
#[test]
fn cp_less_than() {
    run_rom("cp_less_than", |gb| {
        assert_eq!(gb.registers().a, 0x10);
        assert_flags(gb, false, true, false, true);
    });
}

/// A > value: only N set, A unchanged.
#[test]
fn cp_greater_than() {
    run_rom("cp_greater_than", |gb| {
        assert_eq!(gb.registers().a, 0x20);
        assert_flags(gb, false, true, false, false);
    });
}

/// CP shares bit 3 with SBC, but must never subtract the carry. With carry
/// set, $05 vs $05 is still equal: Z set, C clear.
#[test]
fn cp_ignores_carry_in() {
    run_rom("cp_ignores_carry_in", |gb| {
        assert_eq!(gb.registers().a, 0x05);
        assert_flags(gb, true, true, false, false);
    });
}

/// CP A, n8: $3C vs $3D. Both the low nibble and the full value borrow.
#[test]
fn cp_n8_half_borrow() {
    run_rom("cp_n8_half_borrow", |gb| {
        assert_eq!(gb.registers().a, 0x3C);
        assert_flags(gb, false, true, true, true);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// CP A, [HL] with equal values.
#[test]
fn cp_hl_memory() {
    run_rom("cp_hl_memory", |gb| {
        assert_eq!(gb.registers().a, 0x80);
        assert_flags(gb, true, true, false, false);
        assert_eq!(gb.cycles(), 40); // 12 + 12 + 8 + 8
    });
}

// ---- n8 operands ----

/// ADD A, n8: $0F + $01 = $10.
#[test]
fn add_n8() {
    run_rom("add_n8", |gb| {
        assert_eq!(gb.registers().a, 0x10);
        assert_flags(gb, false, false, true, false);
        assert_eq!(gb.pc(), 0x0004);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// ADD A, n8: $F0 + $20 = $110, carry without half carry.
#[test]
fn add_n8_overflow() {
    run_rom("add_n8_overflow", |gb| {
        assert_eq!(gb.registers().a, 0x10);
        assert_flags(gb, false, false, false, true);
    });
}

/// ADC A, n8 with carry set: $01 + $FF + 1 = $101.
#[test]
fn adc_n8_with_carry() {
    run_rom("adc_n8_with_carry", |gb| {
        assert_eq!(gb.registers().a, 0x01);
        assert_flags(gb, false, false, true, true);
        assert_eq!(gb.cycles(), 36); // 20 + 8 + 8
    });
}

/// SUB A, n8: $10 - $01 = $0F.
#[test]
fn sub_n8() {
    run_rom("sub_n8", |gb| {
        assert_eq!(gb.registers().a, 0x0F);
        assert_flags(gb, false, true, true, false);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// SBC A, n8 with carry set: $10 - $0F - 1 = $00.
#[test]
fn sbc_n8_with_carry() {
    run_rom("sbc_n8_with_carry", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, true, true, false);
    });
}

/// SBC A, n8 with carry clear: $05 - $03 - 0 = $02.
#[test]
fn sbc_n8_without_carry() {
    run_rom("sbc_n8_without_carry", |gb| {
        assert_eq!(gb.registers().a, 0x02);
        assert_flags(gb, false, true, false, false);
    });
}

/// Every ALU n8 instruction in a row, each with $04 as its operand. $04 is
/// also the opcode for INC B, so if any of them doesn't fetch its operand,
/// the CPU runs it as an instruction and B ends up non-zero.
///
/// A: 0 +4 = 4, +4 (no carry) = 8, -4 = 4, -4 (no carry) = 0, &4 = 0, ^4 = 4, |4 = 4, CP 4 (equal).
#[test]
fn alu_n8_operands_are_not_executed() {
    run_rom("alu_n8_operands_are_not_executed", |gb| {
        assert_eq!(gb.registers().b, 0x00);
        assert_eq!(gb.registers().a, 0x04);
        assert_flags(gb, true, true, false, false); // from the CP
        assert_eq!(gb.pc(), 0x0012);
        assert_eq!(gb.cycles(), 72); // 8 + 8 * 8
    });
}
