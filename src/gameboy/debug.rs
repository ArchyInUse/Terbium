use super::GameBoy;
use crate::cpu::registers::{Flag, RegisterPairs};

// THIS FILE WAS WRITTEN BY AI
// I made AI write this for testing prints, apart from that, everything is written by hand.

// column widths for the trace table
const W_INSTR: usize = 20;
const W_REG: usize = 4;
const W_PC: usize = 6;
const W_MEM: usize = 11;
const W_CYCLES: usize = 14;

impl GameBoy {
    /// Prints every register, register pair, flag, PC/SP, the next
    /// instruction and the total T-cycles so far.
    pub fn print_state(&self) {
        let r = self.cpu.registers();
        let flag = |f: Flag, c: char| if r.get_flag(f) { c } else { '-' };

        println!("================ GameBoy state ================");
        println!(
            "A: ${:02X}  F: ${:02X}   AF: ${:04X}",
            r.a,
            r.f,
            r.get_register_pair(RegisterPairs::AF)
        );
        println!(
            "B: ${:02X}  C: ${:02X}   BC: ${:04X}",
            r.b,
            r.c,
            r.get_register_pair(RegisterPairs::BC)
        );
        println!(
            "D: ${:02X}  E: ${:02X}   DE: ${:04X}",
            r.d,
            r.e,
            r.get_register_pair(RegisterPairs::DE)
        );
        println!(
            "H: ${:02X}  L: ${:02X}   HL: ${:04X}",
            r.h,
            r.l,
            r.get_register_pair(RegisterPairs::HL)
        );
        println!(
            "Flags: {}{}{}{}",
            flag(Flag::Zero, 'Z'),
            flag(Flag::Subtraction, 'N'),
            flag(Flag::HalfCarry, 'H'),
            flag(Flag::Carry, 'C'),
        );
        println!("PC: ${:04X}  SP: ${:04X}", r.pc, r.sp);
        println!("Next instruction: {}", self.disassemble(r.pc));
        println!("Total T-cycles: {}", self.cycles);
        println!("===============================================");
    }

    /// Hex dump of `len` bytes starting at `start`, 16 bytes per line.
    pub fn print_memory(&self, start: u16, len: usize) {
        for row in (0..len).step_by(16) {
            // `as u16` + wrapping_add: wrap around past $FFFF like the real bus
            print!("${:04X}:", start.wrapping_add(row as u16));
            for i in row..(row + 16).min(len) {
                print!(" {:02X}", self.bus.read(start.wrapping_add(i as u16)));
            }
            println!();
        }
    }

    /// Prints the trace table's header, plus a row with the starting state.
    pub fn print_trace_header(&self) {
        println!(
            "{:<W_INSTR$} {:>W_REG$} {:>W_REG$} {:>W_PC$} {:>W_MEM$} {:>W_CYCLES$}",
            "Instruction executed", "A", "B", "PC", "Memory C000", "Total T-cycles"
        );
        self.print_trace_row("(start)");
    }

    /// Executes one instruction and prints a row of the trace table for it.
    /// Returns the T-cycles the instruction took, same as `step`.
    pub fn step_traced(&mut self) -> u8 {
        // disassemble before stepping, while PC still points at the opcode
        let instruction = self.disassemble(self.cpu.registers().pc);
        let cycles = self.step();
        self.print_trace_row(&instruction);
        cycles
    }

    fn print_trace_row(&self, instruction: &str) {
        let r = self.cpu.registers();
        println!(
            "{:<W_INSTR$} {:>W_REG$} {:>W_REG$} {:>W_PC$} {:>W_MEM$} {:>W_CYCLES$}",
            instruction,
            format!("${:02X}", r.a),
            format!("${:02X}", r.b),
            format!("${:04X}", r.pc),
            format!("${:02X}", self.bus.read(0xC000)),
            self.cycles,
        );
    }

    /// Turns the instruction at `addr` into readable assembly.
    /// Keep this in sync with the opcodes in `Cpu::step`.
    fn disassemble(&self, addr: u16) -> String {
        let opcode = self.bus.read(addr);
        let n8 = self.bus.read(addr.wrapping_add(1));
        let n16 = u16::from_le_bytes([n8, self.bus.read(addr.wrapping_add(2))]);
        // JR jumps relative to the next instruction (2 bytes on), so show the absolute target
        let jr_target = addr.wrapping_add(2).wrapping_add_signed((n8 as i8).into());

        match opcode {
            0x00 => "NOP".to_string(),
            0x3C => "INC A".to_string(),
            0x3D => "DEC A".to_string(),
            0xFE => format!("CP A, ${n8:02X}"),
            0x18 => format!("JR ${jr_target:04X}"),
            0x20 => format!("JR NZ, ${jr_target:04X}"),
            0x28 => format!("JR Z, ${jr_target:04X}"),
            0x3E => format!("LD A, ${n8:02X}"),
            0x06 => format!("LD B, ${n8:02X}"),
            0x47 => "LD B, A".to_string(),
            0x78 => "LD A, B".to_string(),
            0x80 => "ADD A, B".to_string(),
            0x90 => "SUB A, B".to_string(),
            0x98 => "SBC A, B".to_string(),
            0xEA => format!("LD [${n16:04X}], A"),
            0xFA => format!("LD A, [${n16:04X}]"),
            0xC3 => format!("JP ${n16:04X}"),
            _ => format!("??? (${opcode:02X})"),
        }
    }
}
