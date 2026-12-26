//! HALT, and the HALT bug.
//!
//! HALT with nothing pending stops the CPU (4 cycles a step) until
//! IE & IF & $1F becomes non-zero:
//!   - IME on:  the interrupt is taken (24 cycles: 20 + 4 to wake up), and
//!              its handler returns to the instruction after HALT.
//!   - IME off: the CPU just wakes up and carries on. Nothing is serviced.
//!
//! HALT bug: if an interrupt is already pending when HALT runs and IME is
//! off, the CPU doesn't halt, and the next fetch doesn't move PC, so the byte
//! after HALT is read twice.
//! EI right before HALT is a special case of it: the interrupt is taken
//! straight away, but the pushed address is the HALT itself, so the handler
//! returns to the HALT and it runs again.
//!
//! Nothing raises interrupts by itself in this emulator yet, so the tests
//! that halt use `RomRun` to poke IF while the CPU is halted.
//!
//! Same program layout as `interrupts.rs`: recording handlers at every vector,
//! main at $0068 setting SP = $D000, HL = $C000 and IF = 0 (56 cycles).
//!
//! Each test runs `tests/asm/<test name>.asm`.

mod common;

use common::{RomRun, assert_flags, run_rom};

/// IME on, nothing pending: HALT stops, and stays stopped. Requesting VBlank
/// wakes it straight into the handler, which returns to the LD B after HALT.
///
/// main: $0075 EI | $0076 NOP | $0077 HALT | $0078 LD B, $77
#[test]
fn halt_ime_on_waits_then_services() {
    let mut run = RomRun::start("halt_ime_on_waits_then_services");

    run.run_until_halted();
    assert_eq!(run.gb().pc(), 0x0078);
    run.run_steps(2);
    assert_eq!(run.gb().pc(), 0x0078); // still halted
    assert_eq!(run.gb().read(0xC000), 0x00); // nothing ran yet
    // 56 + 8 + 12 + 4 (EI) + 4 (NOP) + 4 (HALT) + 3 * 4 (halted)
    assert_eq!(run.gb().cycles(), 100);

    run.poke(0xFF0F, 0x01);
    run.run_to_end();

    run.finish(|gb| {
        assert_eq!(gb.read(0xC000), 0x40);
        assert_eq!(gb.read(0xCFFE), 0x78); // returns to the instruction after HALT
        assert_eq!(gb.read(0xFF0F), 0xE0);
        assert_eq!(gb.registers().b, 0x77);
        // 100 + 24 (dispatch out of HALT) + 32 (handler) + 8
        assert_eq!(gb.cycles(), 164);
    });
}

/// EI immediately before HALT, with nothing pending: a normal halt. IME
/// still turns on (after the HALT), so the poked interrupt is serviced.
///
/// main: $0075 EI | $0076 HALT | $0077 LD B, $77
#[test]
fn ei_then_halt_without_pending_halts() {
    let mut run = RomRun::start("ei_then_halt_without_pending_halts");

    run.run_until_halted();
    assert_eq!(run.gb().pc(), 0x0077);
    // 56 + 8 + 12 + 4 (EI) + 4 (HALT) + 4 (halted)
    assert_eq!(run.gb().cycles(), 88);

    run.poke(0xFF0F, 0x01);
    run.run_to_end();

    run.finish(|gb| {
        assert_eq!(gb.read(0xC000), 0x40);
        assert_eq!(gb.read(0xCFFE), 0x77);
        assert_eq!(gb.registers().b, 0x77);
        assert_eq!(gb.cycles(), 152); // 88 + 24 + 32 + 8
    });
}

/// IME off, nothing pending: HALT stops. Requesting VBlank wakes it, but
/// nothing is serviced: no handler, no push, IF bit stays set.
///
/// main: $0075 HALT | $0076 LD B, $77
#[test]
fn halt_ime_off_wakes_without_servicing() {
    let mut run = RomRun::start("halt_ime_off_wakes_without_servicing");

    run.run_until_halted();
    assert_eq!(run.gb().pc(), 0x0076);
    // 56 + 8 + 12 + 4 (HALT) + 4 (halted)
    assert_eq!(run.gb().cycles(), 84);

    run.poke(0xFF0F, 0x01);
    run.run_to_end();

    run.finish(|gb| {
        assert_eq!(gb.read(0xC000), 0x00);
        assert_eq!(gb.read(0xFF0F), 0xE1);
        assert_eq!(gb.registers().sp, 0xD000);
        assert_eq!(gb.read(0xCFFE), 0x00); // nothing pushed
        assert_eq!(gb.registers().b, 0x77);
        assert_eq!(gb.cycles(), 96); // 84 + 4 (wake up) + 8
    });
}

/// HALT bug: IME off with VBlank pending. HALT doesn't halt, and INC B after
/// it is read twice, so B ends up as 2.
#[test]
fn halt_bug_repeats_one_byte_instruction() {
    run_rom("halt_bug_repeats_one_byte_instruction", |gb| {
        assert_eq!(gb.registers().b, 0x02);
        assert_eq!(gb.registers().c, 0x77);
        assert_eq!(gb.read(0xC000), 0x00); // nothing serviced
        assert_eq!(gb.read(0xFF0F), 0xE1);
        // 56 + 8 + 12 + 12 + 4 (HALT) + 2 * 4 (INC B twice) + 8
        assert_eq!(gb.cycles(), 108);
    });
}

/// HALT bug on LD A, $04 (3E 04): $3E is read as the opcode, then again as
/// its operand, so A = $3E. The $04 then runs as its own opcode: INC B.
#[test]
fn halt_bug_reads_opcode_as_operand() {
    run_rom("halt_bug_reads_opcode_as_operand", |gb| {
        assert_eq!(gb.registers().a, 0x3E);
        assert_eq!(gb.registers().b, 0x01);
        assert_eq!(gb.registers().c, 0x77);
        assert_flags(gb, false, false, false, false); // from INC B
        // 56 + 8 + 12 + 12 + 4 (HALT) + 8 (LD A) + 4 (INC B) + 8
        assert_eq!(gb.cycles(), 112);
    });
}

/// EI immediately before HALT with VBlank already pending. HALT runs with IME
/// still off, so it's the HALT bug, and IME turns on straight after. VBlank is
/// taken at once, pushing the HALT's own address ($0078). RETI goes back to
/// HALT, which now halts normally (VBlank was cleared). A second VBlank then
/// gets serviced and returns past the HALT.
///
/// main: $0077 EI | $0078 HALT | $0079 LD B, $77
#[test]
fn ei_then_halt_with_pending_returns_to_halt() {
    let mut run = RomRun::start("ei_then_halt_with_pending_returns_to_halt");

    run.run_until_halted();
    assert_eq!(run.gb().read(0xC000), 0x40); // serviced once already
    assert_eq!(run.gb().read(0xCFFF), 0x00);
    assert_eq!(run.gb().read(0xCFFE), 0x78); // pushed HALT's own address
    assert_eq!(run.gb().pc(), 0x0079); // HALT ran again and halted
    assert_eq!(run.gb().read(0xFF0F), 0xE0);
    assert_eq!(run.gb().registers().b, 0x00); // LD B hasn't run
    // 56 + 8 + 12 + 12 + 4 (EI) + 4 (HALT, bugged) + 20 + 32 + 4 (HALT) + 4 (halted)
    assert_eq!(run.gb().cycles(), 156);

    run.poke(0xFF0F, 0x01);
    run.run_to_end();

    run.finish(|gb| {
        assert_eq!(gb.read(0xC001), 0x40); // serviced a second time
        assert_eq!(gb.read(0xCFFE), 0x79); // this time past the HALT
        assert_eq!(gb.registers().b, 0x77);
        assert_eq!(gb.cycles(), 220); // 156 + 24 + 32 + 8
    });
}
