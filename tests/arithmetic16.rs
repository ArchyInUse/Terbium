//! 16-bit arithmetic: ADD HL, r16 and ADD SP, e8.
//!
//! ADD HL, r16: Z untouched, N=0, H = carry out of bit 11, C = carry out of bit 15.
//! ADD SP, e8:  Z=0, N=0. The operand is signed for the addition, but H and C
//!              come from adding the low byte of SP and the raw operand byte as
//!              unsigned 8-bit numbers (carry out of bit 3 and bit 7).
//!
//! Tests that need flags set beforehand start with
//!     LD A, $FF / LD B, $01 / ADD A, B
//! which leaves flags Z-HC.
//!
//! Each test runs `tests/asm/<test name>.asm`.

mod common;

use common::{assert_flags, run_rom};
use terbium::cpu::registers::RegisterPairs;

fn hl(gb: &terbium::gameboy::GameBoy) -> u16 {
    gb.registers().get_register_pair(RegisterPairs::HL)
}

// ---- ADD HL, r16 ----

/// $1234 + $1111 = $2345, no carries anywhere.
#[test]
fn add_hl_bc() {
    run_rom("add_hl_bc", |gb| {
        assert_eq!(hl(gb), 0x2345);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 32); // 12 + 12 + 8
    });
}

/// $0FFF + $0001 = $1000: carry out of bit 11 is the 16-bit half carry.
#[test]
fn add_hl_half_carry_from_bit_11() {
    run_rom("add_hl_half_carry_from_bit_11", |gb| {
        assert_eq!(hl(gb), 0x1000);
        assert_flags(gb, false, false, true, false);
    });
}

/// $F000 + $1000 = $10000, wraps to $0000. C set, but Z stays clear
/// because ADD HL never touches it.
#[test]
fn add_hl_carry_from_bit_15() {
    run_rom("add_hl_carry_from_bit_15", |gb| {
        assert_eq!(hl(gb), 0x0000);
        assert_flags(gb, false, false, false, true);
    });
}

/// ADD HL, HL: $8888 + $8888 = $11110. Both carries.
#[test]
fn add_hl_to_itself() {
    run_rom("add_hl_to_itself", |gb| {
        assert_eq!(hl(gb), 0x1110);
        assert_flags(gb, false, false, true, true);
        assert_eq!(gb.cycles(), 20); // 12 + 8
    });
}

/// ADD HL, SP: $FFFF + $0001 = $0000. SP is only read.
#[test]
fn add_hl_sp() {
    run_rom("add_hl_sp", |gb| {
        assert_eq!(hl(gb), 0x0000);
        assert_eq!(gb.registers().sp, 0x0001);
        assert_flags(gb, false, false, true, true);
    });
}

/// Flags Z-HC beforehand. $0001 + $0001: H and C get cleared, but Z must stay set.
#[test]
fn add_hl_keeps_zero_flag() {
    run_rom("add_hl_keeps_zero_flag", |gb| {
        assert_eq!(hl(gb), 0x0002);
        assert_flags(gb, true, false, false, false);
    });
}

/// SUB leaves N set, then ADD HL must clear it.
#[test]
fn add_hl_clears_subtract() {
    run_rom("add_hl_clears_subtract", |gb| {
        assert_eq!(gb.registers().a, 0x04);
        assert_eq!(hl(gb), 0x0002);
        assert_flags(gb, false, false, false, false);
    });
}

// ---- ADD SP, e8 ----

/// $D000 + $10 = $D010.
#[test]
fn add_sp_positive() {
    run_rom("add_sp_positive", |gb| {
        assert_eq!(gb.registers().sp, 0xD010);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 28); // 12 + 16
    });
}

/// $D000 + (-1) = $CFFF. The byte is $FF, but it must subtract 1, not add 255.
/// Flags: $0 + $F and $00 + $FF don't carry.
#[test]
fn add_sp_negative() {
    run_rom("add_sp_negative", |gb| {
        assert_eq!(gb.registers().sp, 0xCFFF);
        assert_flags(gb, false, false, false, false);
    });
}

/// $D005 + (-1) = $D004. SP goes down, but the flags come from the unsigned
/// bytes: $5 + $F carries out of bit 3, $05 + $FF carries out of bit 7.
#[test]
fn add_sp_negative_sets_flags() {
    run_rom("add_sp_negative_sets_flags", |gb| {
        assert_eq!(gb.registers().sp, 0xD004);
        assert_flags(gb, false, false, true, true);
    });
}

/// $000F + $01 = $0010: half carry only.
#[test]
fn add_sp_half_carry_only() {
    run_rom("add_sp_half_carry_only", |gb| {
        assert_eq!(gb.registers().sp, 0x0010);
        assert_flags(gb, false, false, true, false);
    });
}

/// $00F0 + $10 = $0100: the low byte carries even though the full 16-bit
/// value doesn't overflow.
#[test]
fn add_sp_carry_only() {
    run_rom("add_sp_carry_only", |gb| {
        assert_eq!(gb.registers().sp, 0x0100);
        assert_flags(gb, false, false, false, true);
    });
}

/// $D080 + (-128) = $D000. -128 is $80, and $80 + $80 carries out of bit 7.
#[test]
fn add_sp_most_negative() {
    run_rom("add_sp_most_negative", |gb| {
        assert_eq!(gb.registers().sp, 0xD000);
        assert_flags(gb, false, false, false, true);
    });
}

/// Flags Z-HC beforehand. $FFFF + 1 wraps to $0000, and Z must be cleared
/// even though the result is 0.
#[test]
fn add_sp_wraps_and_clears_zero() {
    run_rom("add_sp_wraps_and_clears_zero", |gb| {
        assert_eq!(gb.registers().sp, 0x0000);
        assert_flags(gb, false, false, true, true);
    });
}
