use super::GameBoy;
use crate::bus::Bus;
use crate::cpu::registers::{Flag, RegisterPairs};

// THIS FILE WAS WRITTEN BY AI
// I made AI write this for testing prints, apart from that, everything is written by hand.

// column widths for the trace table
const W_INSTR: usize = 20;
const W_REG: usize = 4;
const W_PC: usize = 6;
const W_MEM: usize = 11;
const W_CYCLES: usize = 14;

impl<B: Bus> GameBoy<B> {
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

    /// Writes a byte through the bus, the same way the CPU would (so writes to
    /// IF still keep its top 3 bits set). For tests that need to change
    /// hardware state between steps, like raising an interrupt during HALT.
    pub fn poke(&mut self, address: u16, value: u8) {
        self.bus.write(address, value);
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
    /// Decodes with the same bit patterns as `Cpu::step`, so keep the two in sync.
    fn disassemble(&self, addr: u16) -> String {
        // operand names, indexed by the bits the CPU decodes
        const R8: [&str; 8] = ["B", "C", "D", "E", "H", "L", "[HL]", "A"];
        const R16: [&str; 4] = ["BC", "DE", "HL", "SP"];
        const R16STK: [&str; 4] = ["BC", "DE", "HL", "AF"];
        const R16MEM: [&str; 4] = ["[BC]", "[DE]", "[HL+]", "[HL-]"];
        const ALU: [&str; 8] = ["ADD", "ADC", "SUB", "SBC", "AND", "XOR", "OR", "CP"];

        let opcode = self.bus.read(addr);
        let n8 = self.bus.read(addr.wrapping_add(1));
        let n16 = u16::from_le_bytes([n8, self.bus.read(addr.wrapping_add(2))]);
        // JR jumps relative to the next instruction (2 bytes on), so show the absolute target
        let jr_target = addr.wrapping_add(2).wrapping_add_signed((n8 as i8).into());

        // the register fields, as the CPU extracts them
        let r8_low = R8[usize::from(opcode & 0b0000_0111)];
        let r8_mid = R8[usize::from((opcode & 0b0011_1000) >> 3)];
        let r16_field = usize::from((opcode & 0b0011_0000) >> 4);
        // e8 operands (ADD SP / LD HL, SP + e8) shown as a signed number
        let e8 = n8 as i8;

        match opcode {
            0x00 => "NOP".to_string(),

            // LD r8, n8: 00rrr110
            0x06 | 0x0E | 0x16 | 0x1E | 0x26 | 0x2E | 0x36 | 0x3E => {
                format!("LD {r8_mid}, ${n8:02X}")
            }

            // LD r16, n16: 00rr0001
            0x01 | 0x11 | 0x21 | 0x31 => format!("LD {}, ${n16:04X}", R16[r16_field]),

            // LD [r16mem], A / LD A, [r16mem]: 00rrd010
            0x02 | 0x12 | 0x22 | 0x32 => format!("LD {}, A", R16MEM[r16_field]),
            0x0A | 0x1A | 0x2A | 0x3A => format!("LD A, {}", R16MEM[r16_field]),

            // INC r16 / DEC r16: 00rr0011 / 00rr1011
            0x03 | 0x13 | 0x23 | 0x33 => format!("INC {}", R16[r16_field]),
            0x0B | 0x1B | 0x2B | 0x3B => format!("DEC {}", R16[r16_field]),

            // ADD HL, r16: 00rr1001
            0x09 | 0x19 | 0x29 | 0x39 => format!("ADD HL, {}", R16[r16_field]),

            // INC r8 / DEC r8: 00rrr100 / 00rrr101
            0x04 | 0x0C | 0x14 | 0x1C | 0x24 | 0x2C | 0x34 | 0x3C => format!("INC {r8_mid}"),
            0x05 | 0x0D | 0x15 | 0x1D | 0x25 | 0x2D | 0x35 | 0x3D => format!("DEC {r8_mid}"),

            // accumulator rotates, DAA and the flag instructions: 00ooo111
            0x07 => "RLCA".to_string(),
            0x0F => "RRCA".to_string(),
            0x17 => "RLA".to_string(),
            0x1F => "RRA".to_string(),
            0x27 => "DAA".to_string(),
            0x2F => "CPL".to_string(),
            0x37 => "SCF".to_string(),
            0x3F => "CCF".to_string(),

            0x08 => format!("LD [${n16:04X}], SP"),

            0x18 => format!("JR ${jr_target:04X}"),
            0x20 => format!("JR NZ, ${jr_target:04X}"),
            0x28 => format!("JR Z, ${jr_target:04X}"),
            0x30 => format!("JR NC, ${jr_target:04X}"),
            0x38 => format!("JR C, ${jr_target:04X}"),

            // LD r8, r8: 01dddsss (0x76 would be LD [HL], [HL], which is HALT instead)
            0x76 => "HALT".to_string(),
            0x40..=0x7F => format!("LD {r8_mid}, {r8_low}"),

            // ALU A, r8: 10ooorrr
            0x80..=0xBF => {
                let op = ALU[usize::from((opcode & 0b0011_1000) >> 3)];
                format!("{op} A, {r8_low}")
            }

            // POP / PUSH r16stk: 11rr0001 / 11rr0101
            0xC1 | 0xD1 | 0xE1 | 0xF1 => format!("POP {}", R16STK[r16_field]),
            0xC5 | 0xD5 | 0xE5 | 0xF5 => format!("PUSH {}", R16STK[r16_field]),

            0xC3 => format!("JP ${n16:04X}"),
            0xC2 => format!("JP NZ, ${n16:04X}"),
            0xCA => format!("JP Z, ${n16:04X}"),
            0xD2 => format!("JP NC, ${n16:04X}"),
            0xDA => format!("JP C, ${n16:04X}"),
            0xE9 => "JP HL".to_string(),

            // RST: 11vvv111, the target is just the opcode's bits 3-5 left in place
            0xC7 | 0xCF | 0xD7 | 0xDF | 0xE7 | 0xEF | 0xF7 | 0xFF => {
                format!("RST ${:02X}", opcode & 0b0011_1000)
            }

            0xC9 => "RET".to_string(),
            0xC0 => "RET NZ".to_string(),
            0xC8 => "RET Z".to_string(),
            0xD0 => "RET NC".to_string(),
            0xD8 => "RET C".to_string(),

            0xCD => format!("CALL ${n16:04X}"),
            0xC4 => format!("CALL NZ, ${n16:04X}"),
            0xCC => format!("CALL Z, ${n16:04X}"),
            0xD4 => format!("CALL NC, ${n16:04X}"),
            0xDC => format!("CALL C, ${n16:04X}"),
            0xEA => format!("LD [${n16:04X}], A"),
            0xFA => format!("LD A, [${n16:04X}]"),

            // LDH: the address is $FF00 + n8 or $FF00 + C
            0xE0 => format!("LDH [$FF{n8:02X}], A"),
            0xF0 => format!("LDH A, [$FF{n8:02X}]"),
            0xE2 => "LDH [C], A".to_string(),
            0xF2 => "LDH A, [C]".to_string(),

            0xF8 => format!("LD HL, SP{e8:+}"),
            0xF9 => "LD SP, HL".to_string(),

            // interrupt control
            0xF3 => "DI".to_string(),
            0xFB => "EI".to_string(),
            0xD9 => "RETI".to_string(),
            0x10 => "STOP".to_string(),

            // ALU A, n8: 11ooo110
            0xC6 | 0xCE | 0xD6 | 0xDE | 0xE6 | 0xEE | 0xF6 | 0xFE => {
                let op = ALU[usize::from((opcode & 0b0011_1000) >> 3)];
                format!("{op} A, ${n8:02X}")
            }

            // ADD SP, e8: the operand is signed, so show it as a signed number
            0xE8 => format!("ADD SP, {e8}"),

            // CB prefix: the next byte is the real opcode, 0booooorrr
            //   $00-$3F: rotate / shift / SWAP, bits 3-5 pick the operation
            //   $40-$FF: BIT / RES / SET, bits 6-7 pick which, bits 3-5 the bit index
            0xCB => {
                const CB_OPS: [&str; 8] = ["RLC", "RRC", "RL", "RR", "SLA", "SRA", "SWAP", "SRL"];
                let cb = n8;
                let reg = R8[usize::from(cb & 0b0000_0111)];
                let field = usize::from((cb & 0b0011_1000) >> 3);
                match cb >> 6 {
                    0 => format!("{} {reg}", CB_OPS[field]),
                    1 => format!("BIT {field}, {reg}"),
                    2 => format!("RES {field}, {reg}"),
                    _ => format!("SET {field}, {reg}"),
                }
            }

            _ => format!("??? (${opcode:02X})"),
        }
    }
}
