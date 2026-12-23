//! INC r8 / DEC r8 (including [HL]) and INC r16 / DEC r16.
//!
//! The 8-bit ones never touch the carry flag: it keeps whatever it was before,
//! even when the value wraps round. The 16-bit ones don't touch any flags at all.
//!
//! Tests that need carry set start with
//!     LD A, $FF / LD B, $01 / ADD A, B
//! which leaves flags Z-HC.
//!
//! Each test runs `tests/asm/<test name>.asm`.

mod common;

use common::{assert_flags, run_rom};
use terbium::cpu::registers::RegisterPairs;

/// Every register starts at 0, INC each one once.
#[test]
fn inc_every_register() {
    run_rom("inc_every_register", |gb| {
        let r = gb.registers();
        assert_eq!([r.b, r.c, r.d, r.e, r.h, r.l, r.a], [0x01; 7]);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 28); // 7 * 4
    });
}

/// Every register starts at 0, DEC each one once: all wrap to $FF.
#[test]
fn dec_every_register() {
    run_rom("dec_every_register", |gb| {
        let r = gb.registers();
        assert_eq!([r.b, r.c, r.d, r.e, r.h, r.l, r.a], [0xFF; 7]);
        assert_flags(gb, false, true, true, false);
        assert_eq!(gb.cycles(), 28); // 7 * 4
    });
}

/// $0F + 1 = $10: carry out of bit 3.
#[test]
fn inc_half_carry() {
    run_rom("inc_half_carry", |gb| {
        assert_eq!(gb.registers().e, 0x10);
        assert_flags(gb, false, false, true, false);
    });
}

/// $FF + 1 wraps to $00, but INC never sets carry.
#[test]
fn inc_overflow_does_not_set_carry() {
    run_rom("inc_overflow_does_not_set_carry", |gb| {
        assert_eq!(gb.registers().d, 0x00);
        assert_flags(gb, true, false, true, false);
    });
}

/// Carry set beforehand, then INC wraps: carry must still be set afterwards.
#[test]
fn inc_overflow_keeps_carry() {
    run_rom("inc_overflow_keeps_carry", |gb| {
        assert_eq!(gb.registers().c, 0x00);
        assert_flags(gb, true, false, true, true);
    });
}

/// $10 - 1 = $0F: borrow from bit 4.
#[test]
fn dec_half_borrow() {
    run_rom("dec_half_borrow", |gb| {
        assert_eq!(gb.registers().h, 0x0F);
        assert_flags(gb, false, true, true, false);
    });
}

/// $01 - 1 = $00, no borrows.
#[test]
fn dec_to_zero() {
    run_rom("dec_to_zero", |gb| {
        assert_eq!(gb.registers().l, 0x00);
        assert_flags(gb, true, true, false, false);
    });
}

/// $00 - 1 wraps to $FF, but DEC never sets carry.
#[test]
fn dec_underflow_does_not_set_carry() {
    run_rom("dec_underflow_does_not_set_carry", |gb| {
        assert_eq!(gb.registers().b, 0xFF);
        assert_flags(gb, false, true, true, false);
    });
}

/// Carry set beforehand, then DEC wraps: carry must still be set afterwards.
#[test]
fn dec_underflow_keeps_carry() {
    run_rom("dec_underflow_keeps_carry", |gb| {
        assert_eq!(gb.registers().a, 0xFF);
        assert_flags(gb, false, true, true, true);
    });
}

/// INC [HL] then DEC [HL] on $FF: back to $FF, and each costs 12 cycles.
#[test]
fn inc_dec_hl_memory() {
    run_rom("inc_dec_hl_memory", |gb| {
        assert_eq!(gb.read(0xC000), 0xFF);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC000);
        assert_flags(gb, false, true, true, false);
        assert_eq!(gb.cycles(), 48); // 12 + 12 + 12 + 12
    });
}

/// INC [HL] on $FF wraps the byte in memory to $00.
#[test]
fn inc_hl_memory_wraps() {
    run_rom("inc_hl_memory_wraps", |gb| {
        assert_eq!(gb.read(0xC000), 0x00);
        assert_flags(gb, true, false, true, false);
        assert_eq!(gb.cycles(), 36); // 12 + 12 + 12
    });
}

// ---- INC r16 / DEC r16 ----

/// Every pair starts at 0, INC each one once (including SP).
#[test]
fn inc_r16_every_pair() {
    run_rom("inc_r16_every_pair", |gb| {
        let r = gb.registers();
        assert_eq!(r.get_register_pair(RegisterPairs::BC), 0x0001);
        assert_eq!(r.get_register_pair(RegisterPairs::DE), 0x0001);
        assert_eq!(r.get_register_pair(RegisterPairs::HL), 0x0001);
        assert_eq!(r.sp, 0x0001);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 32); // 4 * 8
    });
}

/// Every pair starts at 0, DEC each one once: all wrap to $FFFF, with no
/// N or H the way DEC r8 would set them.
#[test]
fn dec_r16_every_pair() {
    run_rom("dec_r16_every_pair", |gb| {
        let r = gb.registers();
        assert_eq!(r.get_register_pair(RegisterPairs::BC), 0xFFFF);
        assert_eq!(r.get_register_pair(RegisterPairs::DE), 0xFFFF);
        assert_eq!(r.get_register_pair(RegisterPairs::HL), 0xFFFF);
        assert_eq!(r.sp, 0xFFFF);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 32); // 4 * 8
    });
}

/// $12FF + 1 = $1300: the low byte wraps and carries into the high byte.
#[test]
fn inc_r16_carries_into_high_byte() {
    run_rom("inc_r16_carries_into_high_byte", |gb| {
        assert_eq!(gb.registers().b, 0x13);
        assert_eq!(gb.registers().c, 0x00);
    });
}

/// $1200 - 1 = $11FF: the low byte wraps and borrows from the high byte.
#[test]
fn dec_r16_borrows_from_high_byte() {
    run_rom("dec_r16_borrows_from_high_byte", |gb| {
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::DE), 0x11FF);
    });
}

/// $FFFF + 1 = $0000, but INC r16 never sets Z.
#[test]
fn inc_r16_wrap_does_not_set_zero() {
    run_rom("inc_r16_wrap_does_not_set_zero", |gb| {
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0x0000);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 20); // 12 + 8
    });
}

/// Flags Z-HC beforehand. DEC DE wraps and INC BC carries into the high
/// byte, and the flags must come out exactly as they went in.
#[test]
fn inc_dec_r16_leave_flags_alone() {
    run_rom("inc_dec_r16_leave_flags_alone", |gb| {
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::DE), 0xFFFF);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::BC), 0x0100);
        assert_flags(gb, true, false, true, true);
    });
}
