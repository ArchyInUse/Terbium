# Terbium

[![Terbium CI](https://github.com/ArchyInUse/Terbium/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ArchyInUse/Terbium/actions/workflows/ci.yml)

A Game Boy emulator written from scratch in Rust.

Terbium is a personal learning project focused on understanding how the original Game Boy works at a hardware level. The goal is to build the emulator component by component, learning about CPU architecture, assembly, memory, hardware timing, and Rust along the way.

The project is also an opportunity to practice software engineering and DevOps through automated testing, continuous integration, and eventually cross-platform releases.

> **Status:** In active development. The project currently focuses on memory emulation and does not yet run commercial games.

## Current features

- CPU fetch, decode, and execute cycle with a growing instruction set.
- 8-bit registers, 16-bit register pairs, CPU flags, and stack operations.
- A basic 64 KiB address space and memory bus.
- Instruction-level T-cycle tracking.
- Debugging tools for inspecting registers, memory, and instruction execution.
- Assembly-based integration tests and automated CI through GitHub Actions.

## Getting started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable, with Cargo).
- [RGBDS](https://rgbds.gbdev.io/install), required to assemble the test programs.
- Bash, for the test compilation script.

On macOS, RGBDS can be installed with Homebrew:

```sh
brew install rgbds
```

### Build

```sh
git clone https://github.com/ArchyInUse/Terbium.git
cd Terbium
cargo build
```

To run the current executable:

```sh
cargo run
```

## Testing

Terbium uses small Game Boy assembly programs to test the emulator's behavior. Each program is assembled into machine code, executed by the emulator, and checked through Rust assertions.

Compile the test ROMs and run the test suite from the repository root:

```sh
bash tests/compile_roms.sh
cargo test
```

The tests come in two categories, each with its own summary: `cpu` (instructions, flags, timing and interrupts) and `bus` (the DMG memory map).

The CPU tests run on the DMG bus by default. They can also run on a flat 64 KiB bus with no memory regions, which helps tell a CPU bug from a bus bug:

```sh
cargo test-dmg         # CPU tests on the DMG bus
cargo test-flat        # CPU tests on the flat bus
cargo test-flat stack  # one group of tests
```

To view instruction traces and test output:

```sh
cargo test -- --nocapture
```

Generated test ROMs are intentionally excluded from version control. The assembly sources are the source of truth, and binaries are regenerated as needed.

### Continuous integration

The [CI workflow](.github/workflows/ci.yml) runs on pushes and pull requests using an Ubuntu runner. It installs RGBDS, compiles the test ROMs from source, and runs the Rust test suite with `cargo test --locked`, then the CPU tests again on the flat bus.

## Project structure

```text
src/
├── cpu/           # Instruction decoding, execution, registers and flags
├── bus.rs         # Memory and bus abstraction
├── gameboy.rs     # Emulator state and coordination
├── gameboy/       # Debugging and tracing
├── lib.rs         # Library entry point
└── main.rs        # Executable entry point

tests/
├── asm/           # Assembly test fixtures
├── bus/           # Memory bus tests
├── common/        # Shared test harness
├── cpu/           # CPU tests
└── compile_roms.sh

.github/workflows/ # CI configuration
```

## Roadmap

- [x] Complete the CPU instruction set, including CB-prefixed instructions.
- [ ] Implement interrupts, timers, and hardware-aware memory mapping.
- [ ] Add cartridge loading and memory bank controllers.
- [ ] Implement graphics (PPU), joypad input, and audio (APU).
- [ ] Validate accuracy with established Game Boy emulator test suites.
- [ ] Automate releases for macOS, Linux, and Windows.
