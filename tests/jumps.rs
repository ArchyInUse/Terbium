//! JP n16, JR e8, JR Z / JR NZ (taken and not taken), and a CP-driven loop.
//!
//! Each skipped-over instruction is an `LD` that would leave a visible
//! mark ($FF in A, or $11 in B) if it ran.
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
