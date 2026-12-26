//! Interrupt dispatch, IME, EI / DI / RETI.
//!
//! An interrupt is taken at the start of a step when IME is on and
//! IE & IF & $1F is non-zero. Taking it pushes PC, jumps to the vector
//! ($40 VBlank, $48 STAT, $50 Timer, $58 Serial, $60 Joypad; the lowest bit
//! wins), clears that one bit in IF, turns IME off, and costs 20 cycles.
//!
//! EI turns IME on after the instruction that follows it. DI turns it off at
//! once. RETI is RET + IME on at once; plain RET leaves IME alone.
//!
//! Every program has the same layout: JP to main at $0000, and at each vector a
//! handler that records which interrupt ran (LD A, <vector> / LD [HL+], A /
//! RETI), so $C000 onwards lists the handlers in the order they ran.
//! main ($0068) sets SP = $D000, HL = $C000 and IF = 0 (reads $E0, the top 3
//! bits are always 1), which costs 56 cycles. Each serviced interrupt costs
//! 20 (dispatch) + 32 (handler).
//!
//! Each test runs `tests/asm/<test name>.asm`.

mod common;

use common::run_rom;
use terbium::cpu::registers::RegisterPairs;

/// IE = IF = VBlank, then EI / NOP. The handler runs after the NOP and
/// returns to the LD B after it.
///
/// main: $0071 LD A, $01 | $0073 LDH [IE], A | $0075 LDH [IF], A | $0077 EI
///       $0078 NOP | $0079 LD B, $77
#[test]
fn interrupt_services_vblank() {
    run_rom("interrupt_services_vblank", |gb| {
        assert_eq!(gb.read(0xC000), 0x40); // the VBlank handler ran
        assert_eq!(gb.read(0xC001), 0x00); // once
        assert_eq!(gb.read(0xFF0F), 0xE0); // its IF bit was cleared
        assert_eq!(gb.registers().sp, 0xD000); // RETI popped what the dispatch pushed
        assert_eq!(gb.read(0xCFFF), 0x00); // pushed return address $0079, high byte
        assert_eq!(gb.read(0xCFFE), 0x79); // low byte
        assert_eq!(gb.registers().b, 0x77); // main carried on afterwards
        // 56 + 8 + 12 + 12 + 4 (EI) + 4 (NOP) + 20 (dispatch) + 32 (handler) + 8
        assert_eq!(gb.cycles(), 156);
    });
}

/// All five requested at once. Each RETI turns IME straight back on, so they
/// run back to back, lowest bit first.
#[test]
fn interrupt_priority_order() {
    run_rom("interrupt_priority_order", |gb| {
        let order: Vec<u8> = (0xC000..=0xC005).map(|addr| gb.read(addr)).collect();
        assert_eq!(order, [0x40, 0x48, 0x50, 0x58, 0x60, 0x00]);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC005);
        assert_eq!(gb.read(0xFF0F), 0xE0); // all five cleared
        assert_eq!(gb.registers().b, 0x77);
        // 56 + 8 + 12 + 12 + 4 + 4 + 5 * (20 + 32) + 8
        assert_eq!(gb.cycles(), 364);
    });
}

/// All five requested in IF, but only Timer enabled in IE: only Timer runs,
/// and the other four stay requested.
///
/// main: ... $0079 EI | $007A NOP | $007B LD B, $77
#[test]
fn interrupt_only_when_enabled_in_ie() {
    run_rom("interrupt_only_when_enabled_in_ie", |gb| {
        assert_eq!(gb.read(0xC000), 0x50);
        assert_eq!(gb.read(0xC001), 0x00);
        assert_eq!(gb.read(0xFF0F), 0xFB); // $E0 | $1B: only bit 2 cleared
        assert_eq!(gb.read(0xCFFE), 0x7B);
        // 56 + 8 + 12 + 8 + 12 + 4 + 4 + 52 + 8
        assert_eq!(gb.cycles(), 164);
    });
}

/// Requested and enabled, but IME is off (no EI), so nothing runs.
#[test]
fn interrupt_needs_ime() {
    run_rom("interrupt_needs_ime", |gb| {
        assert_eq!(gb.read(0xC000), 0x00);
        assert_eq!(gb.read(0xFF0F), 0xE1); // still requested
        assert_eq!(gb.registers().b, 0x77);
        assert_eq!(gb.cycles(), 100); // 56 + 8 + 12 + 12 + 4 + 8
    });
}

/// IME already on, then the program requests VBlank: it's taken straight
/// after the LDH that requested it.
///
/// main: $0075 EI | $0076 NOP | $0077 LDH [IF], A | $0079 INC C | $007A LD B
#[test]
fn interrupt_fires_right_after_request() {
    run_rom("interrupt_fires_right_after_request", |gb| {
        assert_eq!(gb.read(0xC000), 0x40);
        assert_eq!(gb.read(0xCFFE), 0x79); // returned to the INC C
        assert_eq!(gb.registers().c, 0x01);
        // 56 + 8 + 12 + 4 + 4 + 12 + 52 + 4 + 8
        assert_eq!(gb.cycles(), 160);
    });
}

/// VBlank is already pending when EI runs. Exactly one instruction (the first
/// INC C) runs before it's taken, so the pushed address is the second INC C.
///
/// main: $0077 EI | $0078 INC C | $0079 INC C
#[test]
fn ei_delays_by_one_instruction() {
    run_rom("ei_delays_by_one_instruction", |gb| {
        assert_eq!(gb.read(0xC000), 0x40);
        assert_eq!(gb.read(0xCFFE), 0x79);
        assert_eq!(gb.registers().c, 0x02);
        // 56 + 8 + 12 + 12 + 4 + 4 + 52 + 4
        assert_eq!(gb.cycles(), 152);
    });
}

/// EI immediately followed by DI: IME never gets the chance to turn on.
#[test]
fn ei_then_di_takes_no_interrupt() {
    run_rom("ei_then_di_takes_no_interrupt", |gb| {
        assert_eq!(gb.read(0xC000), 0x00);
        assert_eq!(gb.read(0xFF0F), 0xE1);
        assert_eq!(gb.registers().b, 0x77);
        // 56 + 8 + 12 + 12 + 4 (EI) + 4 (DI) + 4 + 8
        assert_eq!(gb.cycles(), 108);
    });
}

/// IME is on, then DI, then VBlank is requested: DI has no delay, so nothing runs.
#[test]
fn di_takes_effect_immediately() {
    run_rom("di_takes_effect_immediately", |gb| {
        assert_eq!(gb.read(0xC000), 0x00);
        assert_eq!(gb.read(0xFF0F), 0xE1);
        assert_eq!(gb.registers().b, 0x77);
        // 56 + 8 + 12 + 4 (EI) + 4 + 4 (DI) + 12 + 4 + 8
        assert_eq!(gb.cycles(), 112);
    });
}

/// VBlank and Timer pending. RETI turns IME on with no delay, so Timer is
/// taken before main runs another instruction: both pushes hold $0079.
///
/// main: $0077 EI | $0078 NOP | $0079 INC C | $007A LD B, $77
#[test]
fn reti_enables_interrupts_immediately() {
    run_rom("reti_enables_interrupts_immediately", |gb| {
        assert_eq!(gb.read(0xC000), 0x40);
        assert_eq!(gb.read(0xC001), 0x50);
        assert_eq!(gb.read(0xCFFE), 0x79); // the Timer dispatch pushed the same address
        assert_eq!(gb.read(0xFF0F), 0xE0);
        assert_eq!(gb.registers().c, 0x01);
        // 56 + 8 + 12 + 12 + 4 + 4 + 2 * 52 + 4 + 8
        assert_eq!(gb.cycles(), 212);
    });
}

/// Same as above, but the handlers end with RET: IME stays off after the
/// first one, so Timer is never taken.
#[test]
fn ret_does_not_enable_interrupts() {
    run_rom("ret_does_not_enable_interrupts", |gb| {
        assert_eq!(gb.read(0xC000), 0x40);
        assert_eq!(gb.read(0xC001), 0x00);
        assert_eq!(gb.read(0xFF0F), 0xE4); // Timer still requested
        assert_eq!(gb.registers().c, 0x01);
        // 56 + 8 + 12 + 12 + 4 + 4 + 52 + 4 + 8
        assert_eq!(gb.cycles(), 160);
    });
}
