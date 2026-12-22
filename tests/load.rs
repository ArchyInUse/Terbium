//! Load instructions: LD r8, n8 / LD r16, n16 / LD r8, r8 / LD [r16], A /
//! LD A, [r16] (including [HL+] and [HL-]) / LD [n16], A / LD A, [n16].
//!
//! Loads never touch the flags.
//!
//! Each test runs `tests/asm/<test name>.asm`.

mod common;

use common::{assert_flags, run_rom};
use terbium::cpu::registers::RegisterPairs;

/// Writes B into memory through HL, then reads it back into C and copies C to A.
#[test]
fn ld_through_hl() {
    run_rom("ld_through_hl", |gb| {
        let r = gb.registers();
        assert_eq!(r.get_register_pair(RegisterPairs::HL), 0xC000);
        assert_eq!(gb.read(0xC000), 0x12);
        assert_eq!(r.b, 0x12);
        assert_eq!(r.c, 0x12);
        assert_eq!(r.a, 0x12);
        assert_eq!(gb.pc(), 0x0008);
        // 12 (LD HL) + 8 (LD B) + 8 (LD [HL], B) + 8 (LD C, [HL]) + 4 (LD A, C)
        assert_eq!(gb.cycles(), 40);
        assert_flags(gb, false, false, false, false);
    });
}

/// LD [HL], n8 first (while HL still points at $C010), then an immediate into
/// every 8-bit register, including H and L themselves.
#[test]
fn ld_r8_n8_every_register() {
    run_rom("ld_r8_n8_every_register", |gb| {
        let r = gb.registers();
        assert_eq!(gb.read(0xC010), 0x99);
        assert_eq!((r.b, r.c, r.d, r.e), (0x01, 0x02, 0x03, 0x04));
        assert_eq!((r.h, r.l, r.a), (0x05, 0x06, 0x07));
        // 12 (LD HL) + 12 (LD [HL], n8) + 7 * 8
        assert_eq!(gb.cycles(), 80);
    });
}

/// One LD r16, n16 for every pair, including SP. Checks the bytes land the right way round.
#[test]
fn ld_r16_n16_every_pair() {
    run_rom("ld_r16_n16_every_pair", |gb| {
        let r = gb.registers();
        assert_eq!(r.get_register_pair(RegisterPairs::BC), 0x1234);
        assert_eq!((r.b, r.c), (0x12, 0x34)); // high byte goes in the first register
        assert_eq!(r.get_register_pair(RegisterPairs::DE), 0x5678);
        assert_eq!(r.get_register_pair(RegisterPairs::HL), 0x9ABC);
        assert_eq!(r.sp, 0xDEF0);
        assert_eq!(gb.cycles(), 48); // 4 * 12
    });
}

/// Passes one value B -> C -> D -> E -> H -> L -> A, so every register is
/// used as both a source and a destination.
#[test]
fn ld_r8_r8_chain() {
    run_rom("ld_r8_r8_chain", |gb| {
        let r = gb.registers();
        assert_eq!([r.b, r.c, r.d, r.e, r.h, r.l, r.a], [0x42; 7]);
        assert_eq!(gb.cycles(), 32); // 8 + 6 * 4
    });
}

/// [HL+] and [HL-] must use HL as the address first and only then change it.
///
/// $C000 <- $11 (HL -> $C001), $C001 <- $22 (HL -> $C002),
/// $C002 <- $33 (HL -> $C001), A <- [$C001] = $22 (HL -> $C000).
#[test]
fn ld_hl_increment_and_decrement() {
    run_rom("ld_hl_increment_and_decrement", |gb| {
        assert_eq!(gb.read(0xC000), 0x11);
        assert_eq!(gb.read(0xC001), 0x22);
        assert_eq!(gb.read(0xC002), 0x33);
        assert_eq!(gb.registers().a, 0x22);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC000);
        assert_eq!(gb.cycles(), 68); // 12 + 7 * 8
    });
}

/// LD [BC], A / LD [DE], A / LD A, [BC].
#[test]
fn ld_through_bc_and_de() {
    run_rom("ld_through_bc_and_de", |gb| {
        assert_eq!(gb.read(0xC100), 0xAB);
        assert_eq!(gb.read(0xC101), 0xCD);
        assert_eq!(gb.registers().a, 0xAB);
        // BC and DE are only used as addresses, they don't move
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::BC), 0xC100);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::DE), 0xC101);
        assert_eq!(gb.cycles(), 64); // 12 + 12 + 5 * 8
    });
}

/// LD [n16], A, clear A, then LD A, [n16] to get it back.
#[test]
fn ld_absolute_address() {
    run_rom("ld_absolute_address", |gb| {
        assert_eq!(gb.read(0xC123), 0x5A);
        assert_eq!(gb.registers().a, 0x5A);
        assert_eq!(gb.cycles(), 48); // 8 + 16 + 8 + 16
    });
}

/// LD [HL], L: the register being stored is part of the address itself.
#[test]
fn ld_hl_stores_its_own_low_byte() {
    run_rom("ld_hl_stores_its_own_low_byte", |gb| {
        assert_eq!(gb.read(0xC034), 0x34);
        assert_eq!(gb.registers().b, 0x34);
        assert_eq!(gb.cycles(), 28); // 12 + 8 + 8
    });
}

/// ADD sets Z-HC, then a mix of every kind of load must leave those flags alone.
#[test]
fn loads_leave_flags_alone() {
    run_rom("loads_leave_flags_alone", |gb| {
        let r = gb.registers();
        assert_eq!(r.c, 0x77);
        assert_eq!(gb.read(0xC000), 0x77);
        assert_eq!(r.get_register_pair(RegisterPairs::HL), 0xC001);
        assert_eq!(r.get_register_pair(RegisterPairs::DE), 0x1234);
        assert_flags(gb, true, false, true, true);
    });
}
