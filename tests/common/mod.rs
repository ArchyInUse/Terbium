//! Helpers for tests that run assembled programs. (A folder with mod.rs, so
//! cargo doesn't treat it as a test program of its own.)

use std::path::PathBuf;

use terbium::bus::Bus;
use terbium::cpu::registers::Flag;
use terbium::dmgbus::DmgBus;
use terbium::flatbus::FlatBus;
use terbium::gameboy::GameBoy;

/// Environment variable that picks the bus: `dmg` (the default) or `flat`.
/// `cargo test-dmg` and `cargo test-flat` set it (see `.cargo/config.toml`).
const BUS_VAR: &str = "TERBIUM_BUS";

/// The bus the tests run on, chosen at runtime so switching needs no rebuild.
pub enum TestBus {
    Dmg(DmgBus),
    Flat(FlatBus),
}

impl TestBus {
    fn from_env() -> Self {
        let name = std::env::var(BUS_VAR).unwrap_or_else(|_| "dmg".to_string());
        match name.as_str() {
            "dmg" => Self::Dmg(DmgBus::new()),
            "flat" => Self::Flat(FlatBus::new()),
            _ => panic!("{BUS_VAR} must be `dmg` or `flat`, not `{name}`"),
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Dmg(_) => "dmg",
            Self::Flat(_) => "flat",
        }
    }
}

impl Bus for TestBus {
    fn read(&self, address: u16) -> u8 {
        match self {
            Self::Dmg(bus) => bus.read(address),
            Self::Flat(bus) => bus.read(address),
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        match self {
            Self::Dmg(bus) => bus.write(address, value),
            Self::Flat(bus) => bus.write(address, value),
        }
    }

    fn load_sequence(&mut self, data: &[u8]) {
        match self {
            Self::Dmg(bus) => bus.load_sequence(data),
            Self::Flat(bus) => bus.load_sequence(data),
        }
    }
}

pub type TestGameBoy = GameBoy<TestBus>;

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
pub fn run_rom(name: &str, check: impl FnOnce(&TestGameBoy)) {
    let program = load_rom(name);
    let gb = run_program(new_gameboy(name), &program);
    check(&gb);

    println!("==== {name}: all asserts passed ====");
}

/// A GameBoy on the chosen bus. Prints the banner with the program and bus name.
fn new_gameboy(name: &str) -> TestGameBoy {
    let bus = TestBus::from_env();
    println!("==== {name} ({}) ====", bus.name());
    GameBoy::with_bus(bus)
}

/// Loads `program` at $0000 and runs it until PC moves past its last byte.
///
/// Prints the trace table and the final state as it goes.
fn run_program(mut gb: TestGameBoy, program: &[u8]) -> TestGameBoy {
    gb.load_program(program);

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
pub fn assert_flags(gb: &TestGameBoy, z: bool, n: bool, h: bool, c: bool) {
    let r = gb.registers();
    let actual = (
        r.get_flag(Flag::Zero),
        r.get_flag(Flag::Subtraction),
        r.get_flag(Flag::HalfCarry),
        r.get_flag(Flag::Carry),
    );
    assert_eq!(actual, (z, n, h, c), "flags as (Z, N, H, C)");
}

/// Reads `tests/rom/<name>.bin`.
fn load_rom(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/rom")
        .join(format!("{name}.bin"));
    std::fs::read(&path).unwrap_or_else(|e| {
        panic!(
            "couldn't read {}: {e} (run tests/compile_roms.sh first)",
            path.display()
        )
    })
}

/// A ROM run you drive by hand, for programs that halt.
///
/// `run_rom` only stops once PC moves past the program, and a halted CPU never
/// gets there on its own: nothing in this emulator raises interrupts yet
/// (no timers / PPU). So these tests run until the CPU halts, check things,
/// `poke` an interrupt into IF the way hardware would, then run to the end.
///
/// Prints the same banner, trace and pass line as `run_rom`.
pub struct RomRun {
    gb: TestGameBoy,
    len: usize,
    name: String,
    steps: usize,
}

impl RomRun {
    pub fn start(name: &str) -> Self {
        let program = load_rom(name);
        let mut gb = new_gameboy(name);
        gb.load_program(&program);
        gb.print_trace_header();
        Self { gb, len: program.len(), name: name.to_string(), steps: 0 }
    }

    pub fn gb(&self) -> &TestGameBoy {
        &self.gb
    }

    fn step(&mut self) {
        self.gb.step_traced();
        self.steps += 1;
        assert!(
            self.steps < MAX_STEPS,
            "program didn't finish within {MAX_STEPS} instructions"
        );
    }

    /// Steps until a step leaves PC where it was, which is what a halted CPU
    /// does. (A HALT bug repeat of a 1-byte instruction looks the same, so
    /// don't use this right after one.)
    pub fn run_until_halted(&mut self) {
        loop {
            assert!(
                usize::from(self.gb.pc()) < self.len,
                "program ran to the end without halting"
            );
            let before = self.gb.pc();
            self.step();
            if self.gb.pc() == before {
                println!("-- halted at ${before:04X} --");
                return;
            }
        }
    }

    /// Runs `n` more steps, whatever they do.
    pub fn run_steps(&mut self, n: usize) {
        for _ in 0..n {
            self.step();
        }
    }

    /// Writes a byte through the bus between steps, like hardware would.
    pub fn poke(&mut self, address: u16, value: u8) {
        println!("-- poke ${address:04X} = ${value:02X} --");
        self.gb.poke(address, value);
    }

    /// Runs until PC moves past the program, like `run_rom`.
    pub fn run_to_end(&mut self) {
        while usize::from(self.gb.pc()) < self.len {
            self.step();
        }
    }

    /// Prints the final state, hands the GameBoy to `check`, then the pass line.
    pub fn finish(self, check: impl FnOnce(&TestGameBoy)) {
        println!();
        self.gb.print_state();
        check(&self.gb);
        println!("==== {}: all asserts passed ====", self.name);
    }
}
