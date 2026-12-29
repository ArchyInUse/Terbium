//! CB-prefixed single-bit instructions: BIT, RES, SET.
//!
//! Bits 3-5 of the CB opcode pick the bit index, bits 0-2 the operand.
//!
//! BIT n: Z = 1 if the bit is 0, N = 0, H = 1, C unchanged. Never writes.
//!        8 cycles, 12 on [HL] (it only reads).
//! RES n / SET n: clear / set the bit. No flags change. 8 cycles, 16 on [HL].
//!
//! Each test runs `tests/asm/<test name>.asm`.

use crate::common::{assert_flags, run_rom};
use terbium::cpu::registers::RegisterPairs;

/// Bit 7 of $80 is 1, so Z is clear. BIT always clears N and sets H.
#[test]
fn bit_set_bit_clears_zero() {
    run_rom("bit_set_bit_clears_zero", |gb| {
        assert_eq!(gb.registers().b, 0x80); // BIT never writes
        assert_flags(gb, false, false, true, false);
        assert_eq!(gb.pc(), 0x0004);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// Bit 7 of $7F is 0, so Z is set.
#[test]
fn bit_clear_bit_sets_zero() {
    run_rom("bit_clear_bit_sets_zero", |gb| {
        assert_eq!(gb.registers().b, 0x7F);
        assert_flags(gb, true, false, true, false);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// BIT leaves C alone.
#[test]
fn bit_keeps_carry() {
    run_rom("bit_keeps_carry", |gb| {
        assert_flags(gb, false, false, true, true);
        assert_eq!(gb.cycles(), 20); // 4 + 8 + 8
    });
}

/// SUB A, A sets Z and N. BIT 3 on $FF clears both (and sets H).
#[test]
fn bit_clears_subtract() {
    run_rom("bit_clears_subtract", |gb| {
        assert_flags(gb, false, false, true, false);
        assert_eq!(gb.cycles(), 20); // 4 + 8 + 8
    });
}

/// BIT [HL] only reads memory, so it costs 12, not 16. Bit 1 of $04 is 0.
#[test]
fn bit_hl_memory_costs_12() {
    run_rom("bit_hl_memory_costs_12", |gb| {
        assert_eq!(gb.read(0xC000), 0x04); // BIT never writes
        assert_flags(gb, true, false, true, false);
        assert_eq!(gb.cycles(), 36); // 12 + 12 + 12
    });
}

/// Copies A ($A5) into C one bit at a time: BIT n, A / JR Z / SET n, C, for every n.
/// That checks every BIT index and every SET index together.
#[test]
fn bit_and_set_copy_a_bit_by_bit() {
    run_rom("bit_and_set_copy_a_bit_by_bit", |gb| {
        assert_eq!(gb.registers().c, 0xA5);
        assert_eq!(gb.registers().a, 0xA5);
        assert_flags(gb, false, false, true, false); // from BIT 7, A
        assert_eq!(gb.cycles(), 184); // 8 + 4 set bits * (8 BIT + 8 JR not taken + 8 SET) + 4 clear bits * (8 BIT + 12 JR taken)
    });
}

/// XOR A / SCF / CPL sets all four flags. RES 3 on $FF gives $F7 and changes no flags.
#[test]
fn res_clears_one_bit_and_leaves_flags() {
    run_rom("res_clears_one_bit_and_leaves_flags", |gb| {
        assert_eq!(gb.registers().b, 0xF7);
        assert_flags(gb, true, true, true, true);
        assert_eq!(gb.cycles(), 28); // 4 + 4 + 4 + 8 + 8
    });
}

/// Clearing a bit that's already 0 changes nothing.
#[test]
fn res_already_clear_bit() {
    run_rom("res_already_clear_bit", |gb| {
        assert_eq!(gb.registers().c, 0xF0);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// Clearing all 8 bits of A leaves it at 0, but RES never touches flags, so Z stays clear.
#[test]
fn res_to_zero_does_not_set_zero() {
    run_rom("res_to_zero_does_not_set_zero", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 72); // 8 + 8 * 8
    });
}

/// Every index 0-7, each on a different operand. H starts at $DF instead
/// of $FF, so HL ends up as $CFDF (work RAM) and index 6 is tested on [HL] there.
#[test]
fn res_each_index_on_each_register() {
    run_rom("res_each_index_on_each_register", |gb| {
        assert_eq!(gb.registers().b, 0xFE);
        assert_eq!(gb.registers().c, 0xFD);
        assert_eq!(gb.registers().d, 0xFB);
        assert_eq!(gb.registers().e, 0xF7);
        assert_eq!(gb.registers().h, 0xCF);
        assert_eq!(gb.registers().l, 0xDF);
        assert_eq!(gb.read(0xCFDF), 0xBF);
        assert_eq!(gb.registers().a, 0x7F);
        assert_eq!(gb.cycles(), 140); // 7 * (8 LD r + 8 RES r) + 12 (LD [HL], n8) + 16 (RES [HL])
    });
}

/// RES [HL] writes back, so it costs 16.
#[test]
fn res_hl_memory() {
    run_rom("res_hl_memory", |gb| {
        assert_eq!(gb.read(0xC000), 0x7F);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC000);
        assert_eq!(gb.cycles(), 40); // 12 + 12 + 16
    });
}

/// All four flags set first. SET 5 on $00 gives $20 and changes no flags.
#[test]
fn set_sets_one_bit_and_leaves_flags() {
    run_rom("set_sets_one_bit_and_leaves_flags", |gb| {
        assert_eq!(gb.registers().b, 0x20);
        assert_flags(gb, true, true, true, true);
        assert_eq!(gb.cycles(), 28); // 4 + 4 + 4 + 8 + 8
    });
}

/// Setting a bit that's already 1 changes nothing.
#[test]
fn set_already_set_bit() {
    run_rom("set_already_set_bit", |gb| {
        assert_eq!(gb.registers().c, 0x0F);
        assert_eq!(gb.cycles(), 16); // 8 + 8
    });
}

/// Setting all 8 bits of D one at a time gives $FF.
#[test]
fn set_every_bit() {
    run_rom("set_every_bit", |gb| {
        assert_eq!(gb.registers().d, 0xFF);
        assert_flags(gb, false, false, false, false);
        assert_eq!(gb.cycles(), 72); // 8 + 8 * 8
    });
}

/// Every index 0-7, each on a different operand. H starts at $C0 and the rest at 0,
/// so HL ends up as $D020 (work RAM) and index 6 is tested on [HL] there.
#[test]
fn set_each_index_on_each_register() {
    run_rom("set_each_index_on_each_register", |gb| {
        assert_eq!(gb.registers().b, 0x01);
        assert_eq!(gb.registers().c, 0x02);
        assert_eq!(gb.registers().d, 0x04);
        assert_eq!(gb.registers().e, 0x08);
        assert_eq!(gb.registers().h, 0xD0);
        assert_eq!(gb.registers().l, 0x20);
        assert_eq!(gb.read(0xD020), 0x40);
        assert_eq!(gb.registers().a, 0x80);
        assert_eq!(gb.cycles(), 80); // 8 (LD H) + 7 * 8 (SET r) + 16 (SET [HL])
    });
}

/// SET [HL] writes back, so it costs 16.
#[test]
fn set_hl_memory() {
    run_rom("set_hl_memory", |gb| {
        assert_eq!(gb.read(0xC000), 0x01);
        assert_eq!(gb.registers().get_register_pair(RegisterPairs::HL), 0xC000);
        assert_eq!(gb.cycles(), 40); // 12 + 12 + 16
    });
}
