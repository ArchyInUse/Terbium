//! CB-prefixed rotates and shifts: RLC, RRC, RL, RR, SLA, SRA, SWAP, SRL.
//!
//! The CB opcode's bits 3-5 pick the operation and bits 0-2 pick the operand
//! (B C D E H L [HL] A). Each one is 8 cycles on a register and 16 on [HL],
//! counting the CB byte itself.
//!
//! Unlike RLCA / RRCA / RLA / RRA, all of these set Z from the result.
//! N and H are always cleared; C gets the bit that fell off (SWAP clears it).
//!
//! RLC / RRC rotate by themselves, RL / RR rotate through C.
//! SLA / SRL shift in a 0, SRA keeps bit 7 (the sign).
//!
//! SCF sets C before a test and SCF / CCF clears it.
//!
//! Each test runs `tests/asm/<test name>.asm`.

mod common;

use common::{assert_flags, run_rom};
use terbium::cpu::registers::RegisterPairs;

/// SWAP on all 8 operands, to check the CB opcode's low 3 bits pick the right one.
/// [HL] is swapped before H and L, while HL still points at $C000.
#[test]
fn cb_every_register() {
    run_rom("cb_every_register", |gb| {
        assert_eq!(gb.registers().b, 0x21);
        assert_eq!(gb.registers().c, 0x43);
        assert_eq!(gb.registers().d, 0x65);
        assert_eq!(gb.registers().e, 0x87);
        assert_eq!(gb.read(0xC000), 0xCB);
        assert_eq!(gb.registers().h, 0x0C); // $C0 swapped
        assert_eq!(gb.registers().l, 0x00); // $00 swapped
        assert_eq!(gb.registers().a, 0xA9);
        assert_flags(gb, false, false, false, false); // from SWAP A
        assert_eq!(gb.pc(), 0x001F); // every CB instruction is 2 bytes
        assert_eq!(gb.cycles(), 136); // 12 (LD HL) + 5 * 8 (LD r, n8) + 12 (LD [HL], n8) + 7 * 8 (SWAP r) + 16 (SWAP [HL])
    });
}

/// $85 = 1000_0101 -> 0000_1011, bit 7 also goes into C.
#[test]
fn rlc_moves_bit7_to_bit0_and_carry() {
    run_rom("rlc_moves_bit7_to_bit0_and_carry", |gb| {
        assert_eq!(gb.registers().b, 0x0B);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.pc(), 0x0004);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// Unlike RLCA, the CB rotates calculate Z: rotating 0 gives 0, so Z is set.
#[test]
fn rlc_a_sets_zero_unlike_rlca() {
    run_rom("rlc_a_sets_zero_unlike_rlca", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, true, false, false, false);
        assert_eq!(gb.cycles(), 12); // 4 + 8
    });
}

/// C starts set, but RLC doesn't use it: $01 -> $02, not $03. New C = old bit 7 = 0.
#[test]
fn rlc_ignores_old_carry() {
    run_rom("rlc_ignores_old_carry", |gb| {
        assert_eq!(gb.registers().c, 0x02);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 20); // 4 + 8 + 8
    });
}

/// CPL leaves A = $FE with N and H set. RLC A gives $FD and clears N and H.
#[test]
fn rlc_clears_subtract_and_half_carry() {
    run_rom("rlc_clears_subtract_and_half_carry", |gb| {
        assert_eq!(gb.registers().a, 0xFD);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 20); // 8 + 4 + 8
    });
}

/// RLC [HL] rotates the byte in memory ($80 -> $01) and costs 16.
#[test]
fn rlc_hl_memory() {
    run_rom("rlc_hl_memory", |gb| {
        assert_eq!(gb.read(0xC000), 0x01);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC000);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 40); // 12 (LD HL) + 12 (LD [HL], n8) + 16
    });
}

/// $01 -> $80, bit 0 also goes into C.
#[test]
fn rrc_moves_bit0_to_bit7_and_carry() {
    run_rom("rrc_moves_bit0_to_bit7_and_carry", |gb| {
        assert_eq!(gb.registers().c, 0x80);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// C starts set, but RRC doesn't use it: $3C -> $1E. New C = old bit 0 = 0.
#[test]
fn rrc_ignores_old_carry() {
    run_rom("rrc_ignores_old_carry", |gb| {
        assert_eq!(gb.registers().d, 0x1E);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 20); // 4 + 8 + 8
    });
}

/// Rotating 0 gives 0, so Z is set.
#[test]
fn rrc_zero_sets_zero() {
    run_rom("rrc_zero_sets_zero", |gb| {
        assert_eq!(gb.registers().e, 0x00);
        assert_flags(gb, true, false, false, false);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// RRC [HL]: $01 -> $80 in memory, 16 cycles.
#[test]
fn rrc_hl_memory() {
    run_rom("rrc_hl_memory", |gb| {
        assert_eq!(gb.read(0xC000), 0x80);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC000);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 40); // 12 + 12 + 16
    });
}

/// C starts set: $05 -> 0000_1010 plus the old carry in bit 0 = $0B. New C = 0.
#[test]
fn rl_shifts_carry_into_bit0() {
    run_rom("rl_shifts_carry_into_bit0", |gb| {
        assert_eq!(gb.registers().b, 0x0B);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 20); // 4 + 8 + 8
    });
}

/// C starts clear: $80 -> $00 and bit 7 goes into C. The result is 0, so Z is set
/// (RLA would leave Z clear here).
#[test]
fn rl_bit7_to_carry_sets_zero() {
    run_rom("rl_bit7_to_carry_sets_zero", |gb| {
        assert_eq!(gb.registers().c, 0x00);
        assert_flags(gb, true, false, false, true);
        assert_eq!(gb.cycles(), 24); // 4 + 4 + 8 + 8
    });
}

/// RL [HL] with C set: $40 -> $81 in memory, 16 cycles.
#[test]
fn rl_hl_memory() {
    run_rom("rl_hl_memory", |gb| {
        assert_eq!(gb.read(0xC000), 0x81);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC000);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 44); // 4 + 12 + 12 + 16
    });
}

/// RL is a 9-bit rotation through C, so 9 of them give back $A5 with C clear.
#[test]
fn rl_nine_times_is_identity() {
    run_rom("rl_nine_times_is_identity", |gb| {
        assert_eq!(gb.registers().e, 0xA5);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 88); // 8 + 4 + 4 + 9 * 8
    });
}

/// Shifting BC left as one 16-bit value: SLA C pushes C's bit 7 into the carry,
/// and RL B pulls it in at the bottom of B. $4080 << 1 = $8100.
#[test]
fn sla_rl_shift_16_bit_left() {
    run_rom("sla_rl_shift_16_bit_left", |gb| {
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::BC), 0x8100);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 28); // 12 + 8 + 8
    });
}

/// C starts set: $0A -> 0000_0101 plus the old carry in bit 7 = $85. New C = 0.
#[test]
fn rr_shifts_carry_into_bit7() {
    run_rom("rr_shifts_carry_into_bit7", |gb| {
        assert_eq!(gb.registers().d, 0x85);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 20); // 4 + 8 + 8
    });
}

/// C starts clear: $01 -> $00 and bit 0 goes into C. Z is set (RRA would leave it clear).
#[test]
fn rr_bit0_to_carry_sets_zero() {
    run_rom("rr_bit0_to_carry_sets_zero", |gb| {
        assert_eq!(gb.registers().e, 0x00);
        assert_flags(gb, true, false, false, true);
        assert_eq!(gb.cycles(), 24); // 4 + 4 + 8 + 8
    });
}

/// RR [HL] with C set: $02 -> $81 in memory, 16 cycles.
#[test]
fn rr_hl_memory() {
    run_rom("rr_hl_memory", |gb| {
        assert_eq!(gb.read(0xC000), 0x81);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC000);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 44); // 4 + 12 + 12 + 16
    });
}

/// 9 RRs give back $A5 with C clear.
#[test]
fn rr_nine_times_is_identity() {
    run_rom("rr_nine_times_is_identity", |gb| {
        assert_eq!(gb.registers().h, 0xA5);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 88); // 8 + 4 + 4 + 9 * 8
    });
}

/// Shifting DE right as one 16-bit value: SRL D pushes D's bit 0 into the carry,
/// and RR E pulls it in at the top of E. $0102 >> 1 = $0081.
#[test]
fn srl_rr_shift_16_bit_right() {
    run_rom("srl_rr_shift_16_bit_right", |gb| {
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::DE), 0x0081);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 28); // 12 + 8 + 8
    });
}

/// C starts set, but SLA always shifts in a 0: $C1 -> $82, bit 7 goes into C.
#[test]
fn sla_shifts_in_zero_ignoring_carry() {
    run_rom("sla_shifts_in_zero_ignoring_carry", |gb| {
        assert_eq!(gb.registers().b, 0x82);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 20); // 4 + 8 + 8
    });
}

/// $80 -> $00: Z set, and the bit that fell off is in C.
#[test]
fn sla_to_zero() {
    run_rom("sla_to_zero", |gb| {
        assert_eq!(gb.registers().c, 0x00);
        assert_flags(gb, true, false, false, true);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// SLA [HL]: $41 -> $82 in memory, 16 cycles.
#[test]
fn sla_hl_memory() {
    run_rom("sla_hl_memory", |gb| {
        assert_eq!(gb.read(0xC000), 0x82);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC000);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 40); // 12 + 12 + 16
    });
}

/// SRA keeps bit 7: $80 (-128) -> $C0 (-64), not $40.
#[test]
fn sra_keeps_sign_bit() {
    run_rom("sra_keeps_sign_bit", |gb| {
        assert_eq!(gb.registers().b, 0xC0);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// Bit 7 is 0, so SRA acts like SRL: $41 -> $20, bit 0 goes into C.
#[test]
fn sra_positive_value() {
    run_rom("sra_positive_value", |gb| {
        assert_eq!(gb.registers().c, 0x20);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// $FF (-1) shifted right arithmetically is still $FF. C gets the 1 from bit 0.
#[test]
fn sra_minus_one_stays_minus_one() {
    run_rom("sra_minus_one_stays_minus_one", |gb| {
        assert_eq!(gb.registers().d, 0xFF);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// $01 -> $00: Z set, C set.
#[test]
fn sra_to_zero() {
    run_rom("sra_to_zero", |gb| {
        assert_eq!(gb.registers().e, 0x00);
        assert_flags(gb, true, false, false, true);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// 7 SRAs on $80 copy bit 7 all the way down: $C0, $E0, ... $FF.
/// The last one shifts $FE, so C ends up 0.
#[test]
fn sra_repeated_fills_with_sign() {
    run_rom("sra_repeated_fills_with_sign", |gb| {
        assert_eq!(gb.registers().a, 0xFF);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 64); // 8 + 7 * 8
    });
}

/// SRA [HL]: $81 -> $C0 in memory, C set, 16 cycles.
#[test]
fn sra_hl_memory() {
    run_rom("sra_hl_memory", |gb| {
        assert_eq!(gb.read(0xC000), 0xC0);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC000);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 40); // 12 + 12 + 16
    });
}

/// $12 -> $21. SWAP always clears C.
#[test]
fn swap_nibbles_and_clears_carry() {
    run_rom("swap_nibbles_and_clears_carry", |gb| {
        assert_eq!(gb.registers().b, 0x21);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 20); // 4 + 8 + 8
    });
}

/// Swapping 0 gives 0: Z set, C cleared.
#[test]
fn swap_zero_sets_zero() {
    run_rom("swap_zero_sets_zero", |gb| {
        assert_eq!(gb.registers().c, 0x00);
        assert_flags(gb, true, false, false, false);
        assert_eq!(gb.cycles(), 20); // 4 + 8 + 8
    });
}

/// Two SWAPs give back the original value.
#[test]
fn swap_twice_is_identity() {
    run_rom("swap_twice_is_identity", |gb| {
        assert_eq!(gb.registers().e, 0x9C);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 24); // 8 + 8 + 8
    });
}

/// SWAP [HL]: $F0 -> $0F in memory, 16 cycles.
#[test]
fn swap_hl_memory() {
    run_rom("swap_hl_memory", |gb| {
        assert_eq!(gb.read(0xC000), 0x0F);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC000);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 40); // 12 + 12 + 16
    });
}

/// SRL always shifts in a 0 at the top: $81 -> $40 (SRA would give $C0). C = 1.
#[test]
fn srl_shifts_in_zero() {
    run_rom("srl_shifts_in_zero", |gb| {
        assert_eq!(gb.registers().b, 0x40);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// C starts set, but SRL doesn't use it: $02 -> $01, C = 0.
#[test]
fn srl_ignores_old_carry() {
    run_rom("srl_ignores_old_carry", |gb| {
        assert_eq!(gb.registers().d, 0x01);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 20); // 4 + 8 + 8
    });
}

/// $01 -> $00: Z set, C set.
#[test]
fn srl_to_zero() {
    run_rom("srl_to_zero", |gb| {
        assert_eq!(gb.registers().c, 0x00);
        assert_flags(gb, true, false, false, true);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// SRL [HL]: $FF -> $7F in memory, C set, 16 cycles.
#[test]
fn srl_hl_memory() {
    run_rom("srl_hl_memory", |gb| {
        assert_eq!(gb.read(0xC000), 0x7F);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC000);
        assert_flags(gb, false, false, false, true);
        assert_eq!(gb.cycles(), 40); // 12 + 12 + 16
    });
}
