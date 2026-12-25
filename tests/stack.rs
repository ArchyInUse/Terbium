//! Stack behaviour: LD SP, CALL / RET, PUSH / POP, RST, and the conditional
//! CALL cc / RET cc (NZ / Z / NC / C, taken and not taken).
//!
//! Taken / not taken costs: CALL cc 24 / 12, RET cc 20 / 8.
//!
//! RST is a one-byte CALL to a fixed vector ($00, $08, ... $38).
//!
//! The stack grows downwards. A push writes the high byte at SP - 1 and the
//! low byte at SP - 2, so the value ends up little-endian in memory.
//!
//! Each test runs `tests/asm/<test name>.asm`.

mod common;

use common::{assert_flags, run_rom};
use terbium::cpu::registers::RegisterPairs;

/// LD SP, $D000, LD A, 5, CALL a subroutine that does INC A and RET,
/// then JR past the subroutine to a final NOP.
///
/// Layout: $0000 LD SP | $0003 LD A | $0005 CALL $000A | $0008 JR $000C
///         $000A INC A | $000B RET  | $000C NOP
#[test]
fn basic_stack() {
    run_rom("basic_stack", |gb| {
        assert_eq!(gb.registers().a, 0x06);
        assert_eq!(gb.registers().sp, 0xD000); // RET popped what CALL pushed
        assert_eq!(gb.pc(), 0x000D);

        // CALL pushed the return address $0008 (the JR right after it)
        assert_eq!(gb.read(0xCFFF), 0x00); // high byte
        assert_eq!(gb.read(0xCFFE), 0x08); // low byte

        // 12 (LD SP) + 8 (LD A) + 24 (CALL) + 4 (INC A) + 16 (RET) + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 80);
        assert_flags(gb, false, false, false, false); // INC A: 5 -> 6
    });
}

/// Pushes BC, DE, HL and pops them back in the same order, so the values come
/// back reversed: BC gets HL's value and HL gets BC's.
#[test]
fn push_pop_every_pair_reverses_order() {
    run_rom("push_pop_every_pair_reverses_order", |gb| {
        let r = gb.registers();
        assert_eq!(r.get_register_pair(RegisterPairs::BC), 0x5566);
        assert_eq!(r.get_register_pair(RegisterPairs::DE), 0x3344);
        assert_eq!(r.get_register_pair(RegisterPairs::HL), 0x1122);
        assert_eq!(r.sp, 0xD000);

        // high byte at the higher address, stack growing down
        let stack: Vec<u8> = (0xCFFA..=0xCFFF).rev().map(|addr| gb.read(addr)).collect();
        assert_eq!(stack, [0x11, 0x22, 0x33, 0x44, 0x55, 0x66]);

        // 4 * 12 (loads) + 3 * 16 (PUSH) + 3 * 12 (POP)
        assert_eq!(gb.cycles(), 132);
    });
}

/// POP AF with $FF in the F byte: the low 4 bits of F don't exist, so F must read $F0.
#[test]
fn pop_af_clears_low_flag_bits() {
    run_rom("pop_af_clears_low_flag_bits", |gb| {
        assert_eq!(gb.registers().a, 0x12);
        assert_eq!(gb.registers().f, 0xF0);
        assert_flags(gb, true, true, true, true);
        assert_eq!(gb.registers().sp, 0xD000);
        assert_eq!(gb.cycles(), 52); // 12 + 12 + 16 + 12
    });
}

/// ADD leaves F = $B0 (Z-HC), PUSH AF saves it, XOR A changes the flags,
/// then POP DE shows what was saved: D = old A, E = old F.
#[test]
fn push_af_saves_flags() {
    run_rom("push_af_saves_flags", |gb| {
        assert_eq!(gb.registers().d, 0x77);
        assert_eq!(gb.registers().e, 0xB0);
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, false, false, false); // from the XOR, not the saved ones
        assert_eq!(gb.registers().sp, 0xD000);
    });
}

/// A CALL inside a CALL. Each level adds 1 to A, and both return addresses
/// stay on the stack in memory after they're popped.
///
/// Layout: $0005 CALL $000A | $0008 JR $0012 | $000A INC A | $000B CALL $0010
///         $000E INC A | $000F RET | $0010 INC A | $0011 RET | $0012 NOP
#[test]
fn nested_calls() {
    run_rom("nested_calls", |gb| {
        assert_eq!(gb.registers().a, 0x03);
        assert_eq!(gb.registers().sp, 0xD000);
        assert_eq!(gb.pc(), 0x0013);

        // outer CALL pushed $0008, inner CALL pushed $000E
        assert_eq!((gb.read(0xCFFF), gb.read(0xCFFE)), (0x00, 0x08));
        assert_eq!((gb.read(0xCFFD), gb.read(0xCFFC)), (0x00, 0x0E));

        // 12 + 8 + 24 (CALL) + 4 + 24 (CALL) + 4 + 16 (RET) + 4 + 16 (RET) + 12 (JR) + 4
        assert_eq!(gb.cycles(), 128);
    });
}

/// SP = $0000, so PUSH has to wrap round to $FFFF / $FFFE, and POP wraps back to $0000.
#[test]
fn push_wraps_below_zero() {
    run_rom("push_wraps_below_zero", |gb| {
        assert_eq!(gb.read(0xFFFF), 0xAB);
        assert_eq!(gb.read(0xFFFE), 0xCD);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::DE), 0xABCD);
        assert_eq!(gb.registers().sp, 0x0000);
        assert_eq!(gb.cycles(), 52); // 12 + 12 + 16 + 12
    });
}

/// RST $38 pushes the address after it and jumps to $0038, where INC B / RET
/// brings it back.
///
/// Layout: $0000 LD SP | $0003 JP $003A | $0038 INC B | $0039 RET
///         $003A RST $38 | $003B NOP
#[test]
fn rst_38_calls_and_returns() {
    run_rom("rst_38_calls_and_returns", |gb| {
        assert_eq!(gb.registers().b, 0x01);
        assert_eq!(gb.registers().sp, 0xD000);
        assert_eq!(gb.read(0xCFFF), 0x00); // return address $003B, high byte
        assert_eq!(gb.read(0xCFFE), 0x3B); // low byte
        assert_eq!(gb.pc(), 0x003C);
        // 12 (LD SP) + 16 (JP) + 16 (RST) + 4 (INC) + 16 (RET) + 4 (NOP)
        assert_eq!(gb.cycles(), 68);
    });
}

/// Each vector $08-$38 holds LD A, <its own address> / LD [HL+], A / RET.
/// Calling them from $38 down to $08 must write their addresses in that order.
#[test]
fn rst_every_vector() {
    run_rom("rst_every_vector", |gb| {
        let written: Vec<u8> = (0xC000..=0xC006).map(|addr| gb.read(addr)).collect();
        assert_eq!(written, [0x38, 0x30, 0x28, 0x20, 0x18, 0x10, 0x08]);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC007);
        assert_eq!(gb.registers().sp, 0xD000);
        // the last RST ($08) sat at $0048, so it pushed $0049
        assert_eq!(gb.read(0xCFFF), 0x00);
        assert_eq!(gb.read(0xCFFE), 0x49);
        assert_eq!(gb.pc(), 0x0049);
        // 16 (JP) + 12 (LD SP) + 12 (LD HL) + 7 * (16 RST + 8 LD A + 8 LD [HL+] + 16 RET)
        assert_eq!(gb.cycles(), 376);
    });
}

/// RST $00 jumps back to the start of the program. The first pass counts D to
/// 1 and calls RST $00; the second pass counts D to 2 and jumps to the end.
///
/// Layout: $0000 INC D | $0001 LD A, D | $0002 CP A, 2 | $0004 JR Z, $000A
///         $0006 LD SP | $0009 RST $00 | $000A NOP
#[test]
fn rst_00() {
    run_rom("rst_00", |gb| {
        assert_eq!(gb.registers().d, 0x02);
        assert_eq!(gb.registers().sp, 0xCFFE); // never returned
        assert_eq!(gb.read(0xCFFF), 0x00); // return address $000A, high byte
        assert_eq!(gb.read(0xCFFE), 0x0A); // low byte
        assert_eq!(gb.pc(), 0x000B);
        assert_flags(gb, true, true, false, false); // from the last CP
        // pass 1: 4 + 4 + 8 + 8 (JR not taken) + 12 + 16 (RST)
        // pass 2: 4 + 4 + 8 + 12 (JR taken), then 4 (NOP)
        assert_eq!(gb.cycles(), 84);
    });
}

/// OR A on a non-zero A clears Z and C, so CALL NZ calls the routine (INC D / RET) and comes back.
#[test]
fn call_nz_taken() {
    run_rom("call_nz_taken", |gb| {
        assert_eq!(gb.registers().d, 0x01);
        assert_eq!(gb.registers().sp, 0xD000); // RET popped what CALL pushed
        assert_eq!(gb.read(0xCFFF), 0x00); // return address $0009, high byte
        assert_eq!(gb.read(0xCFFE), 0x09); // low byte
        // 12 (LD SP) + 8 + 4 + 24 (CALL taken) + 4 (INC D) + 16 (RET) + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 84);
    });
}

/// XOR A, A sets Z, so CALL NZ falls through: nothing is pushed, and the LD C after it
/// runs (so both operand bytes were still read).
#[test]
fn call_nz_not_taken() {
    run_rom("call_nz_not_taken", |gb| {
        assert_eq!(gb.registers().d, 0x00);
        assert_eq!(gb.registers().c, 0x11);
        assert_eq!(gb.registers().sp, 0xD000);
        assert_eq!(gb.read(0xCFFE), 0x00); // nothing was pushed
        // 12 (LD SP) + 4 + 12 (CALL not taken) + 8 (LD C) + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 52);
    });
}

/// Inside the routine, oR A on a non-zero A clears Z and C, so RET NZ returns straight away and
/// the LD C after it never runs.
#[test]
fn ret_nz_taken() {
    run_rom("ret_nz_taken", |gb| {
        assert_eq!(gb.registers().c, 0x00);
        assert_eq!(gb.registers().sp, 0xD000);
        assert_eq!(gb.read(0xCFFE), 0x06); // CALL pushed $0006 (the JR after it)
        // 12 (LD SP) + 24 (CALL) + 8 + 4 + 20 (RET taken) + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 84);
    });
}

/// Inside the routine, xOR A, A sets Z, so RET NZ doesn't pop. The LD C
/// runs and the plain RET returns instead.
#[test]
fn ret_nz_not_taken() {
    run_rom("ret_nz_not_taken", |gb| {
        assert_eq!(gb.registers().c, 0x11);
        assert_eq!(gb.registers().sp, 0xD000);
        // 12 (LD SP) + 24 (CALL) + 4 + 8 (RET not taken) + 8 (LD C) + 16 (RET)
        // + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 88);
    });
}

/// XOR A, A sets Z, so CALL Z calls the routine (INC D / RET) and comes back.
#[test]
fn call_z_taken() {
    run_rom("call_z_taken", |gb| {
        assert_eq!(gb.registers().d, 0x01);
        assert_eq!(gb.registers().sp, 0xD000); // RET popped what CALL pushed
        assert_eq!(gb.read(0xCFFF), 0x00); // return address $0007, high byte
        assert_eq!(gb.read(0xCFFE), 0x07); // low byte
        // 12 (LD SP) + 4 + 24 (CALL taken) + 4 (INC D) + 16 (RET) + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 76);
    });
}

/// OR A on a non-zero A clears Z and C, so CALL Z falls through: nothing is pushed, and the LD C after it
/// runs (so both operand bytes were still read).
#[test]
fn call_z_not_taken() {
    run_rom("call_z_not_taken", |gb| {
        assert_eq!(gb.registers().d, 0x00);
        assert_eq!(gb.registers().c, 0x11);
        assert_eq!(gb.registers().sp, 0xD000);
        assert_eq!(gb.read(0xCFFE), 0x00); // nothing was pushed
        // 12 (LD SP) + 8 + 4 + 12 (CALL not taken) + 8 (LD C) + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 60);
    });
}

/// Inside the routine, xOR A, A sets Z, so RET Z returns straight away and
/// the LD C after it never runs.
#[test]
fn ret_z_taken() {
    run_rom("ret_z_taken", |gb| {
        assert_eq!(gb.registers().c, 0x00);
        assert_eq!(gb.registers().sp, 0xD000);
        assert_eq!(gb.read(0xCFFE), 0x06); // CALL pushed $0006 (the JR after it)
        // 12 (LD SP) + 24 (CALL) + 4 + 20 (RET taken) + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 76);
    });
}

/// Inside the routine, oR A on a non-zero A clears Z and C, so RET Z doesn't pop. The LD C
/// runs and the plain RET returns instead.
#[test]
fn ret_z_not_taken() {
    run_rom("ret_z_not_taken", |gb| {
        assert_eq!(gb.registers().c, 0x11);
        assert_eq!(gb.registers().sp, 0xD000);
        // 12 (LD SP) + 24 (CALL) + 8 + 4 + 8 (RET not taken) + 8 (LD C) + 16 (RET)
        // + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 96);
    });
}

/// OR A on a non-zero A clears Z and C, so CALL NC calls the routine (INC D / RET) and comes back.
#[test]
fn call_nc_taken() {
    run_rom("call_nc_taken", |gb| {
        assert_eq!(gb.registers().d, 0x01);
        assert_eq!(gb.registers().sp, 0xD000); // RET popped what CALL pushed
        assert_eq!(gb.read(0xCFFF), 0x00); // return address $0009, high byte
        assert_eq!(gb.read(0xCFFE), 0x09); // low byte
        // 12 (LD SP) + 8 + 4 + 24 (CALL taken) + 4 (INC D) + 16 (RET) + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 84);
    });
}

/// $FF + $01 sets C, so CALL NC falls through: nothing is pushed, and the LD C after it
/// runs (so both operand bytes were still read).
#[test]
fn call_nc_not_taken() {
    run_rom("call_nc_not_taken", |gb| {
        assert_eq!(gb.registers().d, 0x00);
        assert_eq!(gb.registers().c, 0x11);
        assert_eq!(gb.registers().sp, 0xD000);
        assert_eq!(gb.read(0xCFFE), 0x00); // nothing was pushed
        // 12 (LD SP) + 8 + 8 + 4 + 12 (CALL not taken) + 8 (LD C) + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 68);
    });
}

/// Inside the routine, oR A on a non-zero A clears Z and C, so RET NC returns straight away and
/// the LD C after it never runs.
#[test]
fn ret_nc_taken() {
    run_rom("ret_nc_taken", |gb| {
        assert_eq!(gb.registers().c, 0x00);
        assert_eq!(gb.registers().sp, 0xD000);
        assert_eq!(gb.read(0xCFFE), 0x06); // CALL pushed $0006 (the JR after it)
        // 12 (LD SP) + 24 (CALL) + 8 + 4 + 20 (RET taken) + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 84);
    });
}

/// Inside the routine, $FF + $01 sets C, so RET NC doesn't pop. The LD C
/// runs and the plain RET returns instead.
#[test]
fn ret_nc_not_taken() {
    run_rom("ret_nc_not_taken", |gb| {
        assert_eq!(gb.registers().c, 0x11);
        assert_eq!(gb.registers().sp, 0xD000);
        // 12 (LD SP) + 24 (CALL) + 8 + 8 + 4 + 8 (RET not taken) + 8 (LD C) + 16 (RET)
        // + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 104);
    });
}

/// $FF + $01 sets C, so CALL C calls the routine (INC D / RET) and comes back.
#[test]
fn call_c_taken() {
    run_rom("call_c_taken", |gb| {
        assert_eq!(gb.registers().d, 0x01);
        assert_eq!(gb.registers().sp, 0xD000); // RET popped what CALL pushed
        assert_eq!(gb.read(0xCFFF), 0x00); // return address $000B, high byte
        assert_eq!(gb.read(0xCFFE), 0x0B); // low byte
        // 12 (LD SP) + 8 + 8 + 4 + 24 (CALL taken) + 4 (INC D) + 16 (RET) + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 92);
    });
}

/// OR A on a non-zero A clears Z and C, so CALL C falls through: nothing is pushed, and the LD C after it
/// runs (so both operand bytes were still read).
#[test]
fn call_c_not_taken() {
    run_rom("call_c_not_taken", |gb| {
        assert_eq!(gb.registers().d, 0x00);
        assert_eq!(gb.registers().c, 0x11);
        assert_eq!(gb.registers().sp, 0xD000);
        assert_eq!(gb.read(0xCFFE), 0x00); // nothing was pushed
        // 12 (LD SP) + 8 + 4 + 12 (CALL not taken) + 8 (LD C) + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 60);
    });
}

/// Inside the routine, $FF + $01 sets C, so RET C returns straight away and
/// the LD C after it never runs.
#[test]
fn ret_c_taken() {
    run_rom("ret_c_taken", |gb| {
        assert_eq!(gb.registers().c, 0x00);
        assert_eq!(gb.registers().sp, 0xD000);
        assert_eq!(gb.read(0xCFFE), 0x06); // CALL pushed $0006 (the JR after it)
        // 12 (LD SP) + 24 (CALL) + 8 + 8 + 4 + 20 (RET taken) + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 92);
    });
}

/// Inside the routine, oR A on a non-zero A clears Z and C, so RET C doesn't pop. The LD C
/// runs and the plain RET returns instead.
#[test]
fn ret_c_not_taken() {
    run_rom("ret_c_not_taken", |gb| {
        assert_eq!(gb.registers().c, 0x11);
        assert_eq!(gb.registers().sp, 0xD000);
        // 12 (LD SP) + 24 (CALL) + 8 + 4 + 8 (RET not taken) + 8 (LD C) + 16 (RET)
        // + 12 (JR) + 4 (NOP)
        assert_eq!(gb.cycles(), 96);
    });
}
