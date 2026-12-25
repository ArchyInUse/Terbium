//! JP n16, JP HL, JR e8, the conditional JR and JP forms (NZ / Z / NC / C,
//! taken and not taken), and a CP-driven loop.
//!
//! Taken / not taken costs: JR cc 12 / 8, JP cc 16 / 12.
//!
//! Each skipped-over instruction is an `LD` that would leave a visible
//! mark ($FF in A, or $11 in B or C) if it ran. Carry is set with
//! LD A, $FF / LD B, $01 / ADD A, B, and cleared with OR A, A.
//!
//! Each test runs `tests/asm/<test name>.asm`.

mod common;

use common::{assert_flags, run_rom};

/// JP over an LD A, $FF.
#[test]
fn jp_absolute_skips() {
    run_rom("jp_absolute_skips", |gb| {
        assert_eq!(gb.registers().a, 0x01);
        assert_eq!(gb.pc(), 0x0007);
        assert_eq!(gb.cycles(), 24); // 16 (JP) + 8
    });
}

/// JR forwards over an LD A, $FF.
#[test]
fn jr_forward_skips() {
    run_rom("jr_forward_skips", |gb| {
        assert_eq!(gb.registers().a, 0x00);
        assert_eq!(gb.registers().b, 0x02);
        assert_eq!(gb.pc(), 0x0006);
        assert_eq!(gb.cycles(), 20); // 12 (JR) + 8
    });
}

/// XOR A sets Z, so JR Z jumps.
#[test]
fn jr_z_taken() {
    run_rom("jr_z_taken", |gb| {
        assert_eq!(gb.registers().b, 0x00);
        assert_eq!(gb.cycles(), 20); // 4 + 12 (taken) + 4
    });
}

/// OR A on a non-zero A clears Z, so JR Z falls through.
#[test]
fn jr_z_not_taken() {
    run_rom("jr_z_not_taken", |gb| {
        assert_eq!(gb.registers().b, 0x11);
        assert_eq!(gb.cycles(), 32); // 8 + 4 + 8 (not taken) + 8 + 4
    });
}

/// OR A on a non-zero A clears Z, so JR NZ jumps.
#[test]
fn jr_nz_taken() {
    run_rom("jr_nz_taken", |gb| {
        assert_eq!(gb.registers().b, 0x00);
        assert_eq!(gb.cycles(), 28); // 8 + 4 + 12 (taken) + 4
    });
}

/// XOR A sets Z, so JR NZ falls through.
#[test]
fn jr_nz_not_taken() {
    run_rom("jr_nz_not_taken", |gb| {
        assert_eq!(gb.registers().b, 0x11);
        assert_eq!(gb.cycles(), 24); // 4 + 8 (not taken) + 8 + 4
    });
}

/// Counts A up from 0 until CP A, $05 says it's equal.
/// The loop body runs 5 times. JR NZ is taken 4 times and falls through once.
#[test]
fn cp_count_up_loop() {
    run_rom("cp_count_up_loop", |gb| {
        assert_eq!(gb.registers().a, 0x05);
        assert_flags(gb, true, true, false, false); // from the last CP
        // 8 + 5 * (4 INC + 8 CP) + 4 * 12 + 8
        assert_eq!(gb.cycles(), 124);
    });
}

/// OR A clears C, so JR NC jumps.
#[test]
fn jr_nc_taken() {
    run_rom("jr_nc_taken", |gb| {
        assert_eq!(gb.registers().b, 0x00);
        assert_eq!(gb.cycles(), 28); // 8 + 4 + 12 (taken) + 4
    });
}

/// $FF + $01 sets C, so JR NC falls through.
#[test]
fn jr_nc_not_taken() {
    run_rom("jr_nc_not_taken", |gb| {
        assert_eq!(gb.registers().c, 0x11);
        assert_eq!(gb.cycles(), 40); // 8 + 8 + 4 + 8 (not taken) + 8 + 4
    });
}

/// $FF + $01 sets C, so JR C jumps.
#[test]
fn jr_c_taken() {
    run_rom("jr_c_taken", |gb| {
        assert_eq!(gb.registers().c, 0x00);
        assert_eq!(gb.cycles(), 36); // 8 + 8 + 4 + 12 (taken) + 4
    });
}

/// OR A clears C, so JR C falls through.
#[test]
fn jr_c_not_taken() {
    run_rom("jr_c_not_taken", |gb| {
        assert_eq!(gb.registers().b, 0x11);
        assert_eq!(gb.cycles(), 32); // 8 + 4 + 8 (not taken) + 8 + 4
    });
}

/// OR A on a non-zero A clears Z, so JP NZ jumps.
#[test]
fn jp_nz_taken() {
    run_rom("jp_nz_taken", |gb| {
        assert_eq!(gb.registers().b, 0x00);
        assert_eq!(gb.cycles(), 32); // 8 + 4 + 16 (taken) + 4
    });
}

/// XOR A sets Z, so JP NZ falls through. The LD B after it only runs
/// correctly if the skipped JP still read both operand bytes.
#[test]
fn jp_nz_not_taken() {
    run_rom("jp_nz_not_taken", |gb| {
        assert_eq!(gb.registers().b, 0x11);
        assert_eq!(gb.cycles(), 28); // 4 + 12 (not taken) + 8 + 4
    });
}

/// XOR A sets Z, so JP Z jumps.
#[test]
fn jp_z_taken() {
    run_rom("jp_z_taken", |gb| {
        assert_eq!(gb.registers().b, 0x00);
        assert_eq!(gb.cycles(), 24); // 4 + 16 (taken) + 4
    });
}

/// OR A on a non-zero A clears Z, so JP Z falls through.
#[test]
fn jp_z_not_taken() {
    run_rom("jp_z_not_taken", |gb| {
        assert_eq!(gb.registers().b, 0x11);
        assert_eq!(gb.cycles(), 36); // 8 + 4 + 12 (not taken) + 8 + 4
    });
}

/// OR A clears C, so JP NC jumps.
#[test]
fn jp_nc_taken() {
    run_rom("jp_nc_taken", |gb| {
        assert_eq!(gb.registers().b, 0x00);
        assert_eq!(gb.cycles(), 32); // 8 + 4 + 16 (taken) + 4
    });
}

/// $FF + $01 sets C, so JP NC falls through.
#[test]
fn jp_nc_not_taken() {
    run_rom("jp_nc_not_taken", |gb| {
        assert_eq!(gb.registers().c, 0x11);
        assert_eq!(gb.cycles(), 44); // 8 + 8 + 4 + 12 (not taken) + 8 + 4
    });
}

/// $FF + $01 sets C, so JP C jumps.
#[test]
fn jp_c_taken() {
    run_rom("jp_c_taken", |gb| {
        assert_eq!(gb.registers().c, 0x00);
        assert_eq!(gb.cycles(), 40); // 8 + 8 + 4 + 16 (taken) + 4
    });
}

/// OR A clears C, so JP C falls through.
#[test]
fn jp_c_not_taken() {
    run_rom("jp_c_not_taken", |gb| {
        assert_eq!(gb.registers().b, 0x11);
        assert_eq!(gb.cycles(), 36); // 8 + 4 + 12 (not taken) + 8 + 4
    });
}

/// JP HL jumps to the address in HL (not to the byte stored there).
///
/// Layout: $0000 LD HL, $0006 | $0003 JP HL | $0004 LD B, $11 | $0006 NOP
#[test]
fn jp_hl() {
    run_rom("jp_hl", |gb| {
        assert_eq!(gb.registers().b, 0x00);
        assert_eq!(gb.pc(), 0x0007);
        assert_eq!(gb.cycles(), 20); // 12 + 4 + 4
    });
}
