//! Helpers shared by the test files. (A folder with mod.rs, so cargo doesn't
//! treat it as a test file of its own.)

use std::path::PathBuf;

use terbium::cpu::registers::Flag;
use terbium::gameboy::GameBoy;

/// Safety net so a program that jumps backwards can't hang the test run.
const MAX_STEPS: usize = 10_000;

/// Loads `tests/rom/<name>.bin` (built from `tests/asm/<name>.asm` by
/// `tests/compile_roms.sh`), runs it, then hands the finished GameBoy to
/// `check` for the asserts.
///
/// Prints a banner with the program name first, and a pass line once `check`
/// returns. A failed assert panics inside `check`, so the pass line only
/// appears when every assert held. Cargo only shows this output when a test
/// fails, or always with `cargo test -- --nocapture`.
pub fn run_rom(name: &str, check: impl FnOnce(&GameBoy)) {
    println!("==== {name} ====");

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/rom")
        .join(format!("{name}.bin"));
    let program = std::fs::read(&path).unwrap_or_else(|e| {
        panic!(
            "couldn't read {}: {e} (run tests/compile_roms.sh first)",
            path.display()
        )
    });

    let gb = run_program(&program);
    check(&gb);

    println!("==== {name}: all asserts passed ====");
}

/// Loads `program` at $0000 and runs it until PC moves past its last byte.
///
/// Prints the trace table and the final state as it goes.
pub fn run_program(program: &[u8]) -> GameBoy {
    let mut gb = GameBoy::new();
    gb.load_program(program, 0x0000);

    gb.print_trace_header();
    let mut steps = 0;
    while usize::from(gb.pc()) < program.len() {
        gb.step_traced();
        steps += 1;
        assert!(
            steps < MAX_STEPS,
            "program didn't finish within {MAX_STEPS} instructions"
        );
    }

    println!();
    gb.print_state();
    gb
}

/// Checks all four flags at once, so a failure shows every flag, not just the first wrong one.
pub fn assert_flags(gb: &GameBoy, z: bool, n: bool, h: bool, c: bool) {
    let r = gb.registers();
    let actual = (
        r.get_flag(Flag::Zero),
        r.get_flag(Flag::Subtraction),
        r.get_flag(Flag::HalfCarry),
        r.get_flag(Flag::Carry),
    );
    assert_eq!(actual, (z, n, h, c), "flags as (Z, N, H, C)");
}
