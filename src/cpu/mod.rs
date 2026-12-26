mod instructions;
pub mod registers;

use std::future::pending;

use registers::Registers;

use crate::{
    bus::{Bus, IE_ADDR, IF_ADDR}, cpu::registers::{Flag, RegisterPairs},
};

pub struct Cpu {
    registers: Registers,
    // Interrupt Master Enable
    IME: bool,
    state: CpuState,
    delayed_enable_interrupts: bool,

    // HALT bug:
    // if HALT runs while IME is off and an interrupt is already pending
    // (IE & IF & 0x1F != 0), the CPU doesn't halt, instead, the next
    // byte fetch doesn't advance PC, so the byte after HALT is read twice.
    // This bug must be manually implemented for real emulation.
    //
    // for example: HALT followed by LD A, n8 (3E n8):
    //   3E is read as the opcode, but PC stays on it,
    //   so 3E is read again as the operand -> A = $3E (not nn),
    //   and nn is then executed as the next opcode.
    halt_bug: bool
}

#[derive(PartialEq, Copy, Clone, Eq, Debug)]
enum CpuState {
    Running,
    Halted,
    Stopped,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            registers: Registers::new(),
            IME: false,
            state: CpuState::Running,
            delayed_enable_interrupts: false,
            halt_bug: false
        }
    }

    /// Read-only access to the registers, for debugging / inspection.
    pub fn registers(&self) -> &Registers {
        &self.registers
    }

    pub fn fetch_byte(&mut self, bus: &Bus) -> u8 {
        let data = bus.read(self.registers.pc);

        // revert to 0 when reaching memory limit
        if !self.halt_bug {
            self.registers.pc = self.registers.pc.wrapping_add(1);
        }
        
        self.halt_bug = false;
        data
    }

    pub fn fetch_word(&mut self, bus: &Bus) -> u16 {
        let lo: u8 = self.fetch_byte(bus);
        let hi: u8 = self.fetch_byte(bus);

        (hi as u16) << 8 | (lo as u16)
    }

    // return clock cycles
    pub fn step(&mut self, bus: &mut Bus) -> u8 {
        // until hardware emulation - STOP is going to be bricking
        // the program, hence why there are no tests with STOP
        // (there is no way to get out of this loop currently)
        if self.state == CpuState::Stopped {
            return 4
        }

        // handle interrupts first
        // check interrupt master enable
        let pending_interrupts: u8 = bus.get_ie() & bus.get_if() & 0x1F;

        if self.IME && pending_interrupts > 0 {
            // the lowest set bit is the highest priority interrupt
            // pending_interrupts > 0, so this is always 0..=4
            let index: u8 = pending_interrupts.trailing_zeros() as u8;

            self.push_word_to_stack(bus, self.registers.pc);

            self.registers.pc = match index {
                0 => 0x40, // VBlank
                1 => 0x48, // LCD STAT
                2 => 0x50, // Timer
                3 => 0x58, // Serial
                4 => 0x60, // Joypad
                _ => unreachable!("pending_interrupts only has bits 0-4"),
            };

            // clear only the serviced interrupt's bit in IF, the rest are still pending
            let cleared_if: u8 = bus.get_if() & !(0x01 << index);
            bus.write(IF_ADDR as u16, cleared_if);

            self.IME = false;
            if self.state == CpuState::Halted
            {
                self.state = CpuState::Running;
                return 24;
            }
            return 20;
        }

        if self.state == CpuState::Halted {
            if pending_interrupts > 0 {
                self.state = CpuState::Running;
            }
            return 4
        }

        if self.delayed_enable_interrupts {
            self.IME = true;
            self.delayed_enable_interrupts = false;
        }
        
        let enable_after: bool = self.delayed_enable_interrupts;
        let opcode: u8 = self.fetch_byte(bus);
        
        let cycles: u8 = self.execute_instruction(bus, opcode);

        // enable IME if delayed enable interrupts is on before and after an execution
        // EI enables interrupts only after the instruction after it
        // has executed.
        if enable_after && self.delayed_enable_interrupts {
            self.IME = true;
            self.delayed_enable_interrupts = false;
        }

        cycles
    }

    fn execute_instruction(&mut self, bus: &mut Bus, opcode: u8) -> u8 {
        match opcode {
            // NOP
            0x00 => 4,

            // LD r8, n8
            // the range is 0b00<dst_reg>110
            // so its neccessary to list them manually here instead of the LD r8 r8
            // where both of the bytes correspond to a register
            0x06 | 0x0E | 0x16 | 0x1E | 0x26 | 0x2E | 0x36 | 0x3E => {
                let value: u8 = self.fetch_byte(bus);
                let reg: u8 = (opcode & 0b00111000) >> 3;
                self.write_r8(reg, bus, value);
                if reg == 0x6 {
                    return 12;
                }
                8
            }

            // LD r16, n16
            0x01 | 0x11 | 0x21 | 0x31 => {
                // 0b00<dst_pair>001
                let reg: u8 = (opcode & 0b00110000) >> 4;
                let word: u16 = self.fetch_word(bus);
                self.write_r16(reg, word);
                12
            }

            // LD [r16], A
            // or
            // LD A, [r16]
            // 00<r16:2 bits><direction: 1 bit>010
            0x02 | 0x0A | 0x12 | 0x1A | 0x22 | 0x2A | 0x32 | 0x3A => {
                // direction bit: 1
                // LD A, [r16]
                // direction bit: 0
                // LD [r16], A
                let dir_bit: u8 = (opcode & 0b00001000) >> 3;
                let reg: u8 = (opcode & 0b00110000) >> 4;
                if dir_bit == 0x1 {
                    self.registers.a = bus.read(self.r16mem_address(reg));
                } else {
                    bus.write(self.r16mem_address(reg), self.registers.a);
                }
                8
            }

            // LD r8, r8
            0x40..=0x7F => {
                // HALT
                if opcode == 0x76 {
                    if !self.IME && bus.get_ie() & bus.get_if() & 0x1F != 0 {
                        self.halt_bug = true;
                    }
                    // unique case for EI followed by HALT which is another clause of the HALT bug
                    // EI sets the delayed flag on, IME will be on by the time this runs,
                    // and if theres an interrupt pending for service, it would've been caught
                    // by the step branch that handles interrupts (but EI sets IME *after* the interrupt logic)
                    else if self.IME && bus.get_ie() & bus.get_if() & 0x1F != 0 {
                        self.registers.pc = self.registers.pc.wrapping_sub(1);
                        self.halt_bug = false;
                    }
                    else {
                        self.state = CpuState::Halted;
                    }
                    return 4
                }

                // highest bits are LD instruction
                // next 3 bits are the first register
                // and the other 3 bits are the second register
                // range:
                // 0b01000000 - 0b01111111
                let src_reg: u8 = opcode & 0b00000111;
                let dst_reg: u8 = (opcode & 0b00111000) >> 3;
                self.write_r8(dst_reg, bus, self.read_r8(src_reg, bus));
                if dst_reg == 0x6 || src_reg == 0x6 {
                    return 8;
                }
                4
            }

            // LD [n16], A
            0xEA => {
                let addr: u16 = self.fetch_word(bus);
                bus.write(addr, self.registers.a);
                16
            }

            // LD A, [n16]
            0xFA => {
                let addr: u16 = self.fetch_word(bus);
                self.registers.a = bus.read(addr);
                16
            }

            // LD [n16], SP
            0x08 => {
                let addr: u16 = self.fetch_word(bus);
                let lo = (self.registers.sp & 0xFF) as u8;
                let hi = ((self.registers.sp & 0xFF00) >> 8) as u8;
                bus.write(addr, lo);
                bus.write(addr.wrapping_add(1), hi);

                20
            }

            // LDH [n8], A
            0xE0 => {
                let addr: u16 = 0xFF00 + self.fetch_byte(bus) as u16;
                bus.write(addr, self.registers.a);
                12
            }

            // LDH A, [n8]
            0xF0 => {
                let addr: u16 = 0xFF00 + self.fetch_byte(bus) as u16;
                self.registers.a = bus.read(addr);
                12
            }

            // LDH [C], A
            0xE2 => {
                let addr: u16 = 0xFF00 + self.registers.c as u16;
                bus.write(addr, self.registers.a);
                8
            }

            // LDH A, [C]
            0xF2 => {
                let addr: u16 = 0xFF00 + self.registers.c as u16;
                self.registers.a = bus.read(addr);
                8
            }

            // LD HL, SP + e8
            0xF8 => {
                let unsigned: u8 = self.fetch_byte(bus);
                let e8: i8 = unsigned as i8;
                let value: u16 = self.registers.sp.wrapping_add_signed(e8 as i16);
                self.registers.set_register_pair(RegisterPairs::HL, value);
                self.registers.set_flag(Flag::Zero, false);
                self.registers.set_flag(Flag::Subtraction, false);

                let lo_e8: u8 = unsigned & 0x0F;
                let lo_sp = (self.registers.sp as u8) & 0x0F;
                self.registers.set_flag(Flag::HalfCarry, lo_e8 + lo_sp > 0x0F);

                self.registers.set_flag(Flag::Carry, (self.registers.sp & 0xFF) + unsigned as u16 > 0xFF);

                12
            }

            // LD SP, HL
            0xF9 => {
                self.registers.sp = self.registers.get_register_pair(RegisterPairs::HL);
                8
            }

            // JP n16
            0xC3 => {
                let addr: u16 = self.fetch_word(bus);
                self.registers.pc = addr;
                16
            }

            // JR e8
            0x18 => {
                let jump: i8 = self.fetch_byte(bus) as i8;
                self.registers.pc = self.registers.pc.wrapping_add_signed(jump.into());
                12
            }

            // JR NZ, e8
            0x20 => {
                let jump: i8 = self.fetch_byte(bus) as i8;
                if self.registers.get_flag(Flag::Zero) {
                    return 8;
                }
                self.registers.pc = self.registers.pc.wrapping_add_signed(jump.into());

                12
            }

            // JP NZ, n16
            0xC2 => {
                let jump: u16 = self.fetch_word(bus);
                if self.registers.get_flag(Flag::Zero) {
                    return 12;
                }

                self.registers.pc = jump;

                16
            }

            // JR Z, e8
            0x28 => {
                let jump: i8 = self.fetch_byte(bus) as i8;
                if !self.registers.get_flag(Flag::Zero) {
                    return 8;
                }
                self.registers.pc = self.registers.pc.wrapping_add_signed(jump.into());

                12
            }

            // JP Z, n16
            0xCA => {
                let jump: u16 = self.fetch_word(bus);
                if !self.registers.get_flag(Flag::Zero) {
                    return 12;
                }

                self.registers.pc = jump;

                16
            }

            // JR NC, e8
            0x30 => {
                let jump: i8 = self.fetch_byte(bus) as i8;
                if self.registers.get_flag(Flag::Carry) {
                    return 8; 
                }

                self.registers.pc = self.registers.pc.wrapping_add_signed(jump as i16);

                12
            }

            // JP NC, n16
            0xD2 => {
                let jump: u16 = self.fetch_word(bus);
                if self.registers.get_flag(Flag::Carry) {
                    return 12;
                }

                self.registers.pc = jump;

                16
            }

            // JR C, e8
            0x38 => {
                let jump: i8 = self.fetch_byte(bus) as i8;
                if self.registers.get_flag(Flag::Carry) {
                    self.registers.pc = self.registers.pc.wrapping_add_signed(jump as i16);
                    return 12;
                }

                8
            }

            // JP C, n16
            0xDA => {
                let jump: u16 = self.fetch_word(bus);
                if self.registers.get_flag(Flag::Carry) {
                    self.registers.pc = jump;
                    return 16;
                }

                12
            }

            // JP HL
            0xE9 => {
                self.registers.pc = self.registers.get_register_pair(RegisterPairs::HL);
                4
            }

            // PUSH r16
            0xC5 | 0xD5 | 0xE5 | 0xF5 => {
                // 11<reg>0101
                let value: u16 = self.read_r16stk((opcode & 0b00110000) >> 4);
                self.push_word_to_stack(bus, value);
                16
            }

            // POP r16
            0xC1 | 0xD1 | 0xE1 | 0xF1 => {
                let value = self.pop_word(bus);
                self.write_r16stk((opcode & 0b00110000) >> 4, value);
                12
            }

            // CALL n16
            0xCD => {
                let addr: u16 = self.fetch_word(bus); // must move first
                self.push_word_to_stack(bus, self.registers.pc); // return addr
                self.registers.pc = addr;
                24
            }

            // CALL NZ, n16
            0xC4 => {
                let addr: u16 = self.fetch_word(bus); // must move first
                if self.registers.get_flag(Flag::Zero) {
                    return 12;
                }

                self.push_word_to_stack(bus, self.registers.pc); 
                self.registers.pc = addr;

                24
            }

            // CALL Z, n16
            0xCC => {
                let addr: u16 = self.fetch_word(bus); // must move first
                if !self.registers.get_flag(Flag::Zero) {
                    return 12;
                }

                self.push_word_to_stack(bus, self.registers.pc); 
                self.registers.pc = addr;

                24
            }

            // CALL NC, n16
            0xD4 => {
                let addr: u16 = self.fetch_word(bus); // must move first
                if self.registers.get_flag(Flag::Carry) {
                    return 12;
                }

                self.push_word_to_stack(bus, self.registers.pc); 
                self.registers.pc = addr;

                24
            }

            // CALL C, n16
            0xDC => {
                let addr: u16 = self.fetch_word(bus); // must move first
                if self.registers.get_flag(Flag::Carry) {
                    self.push_word_to_stack(bus, self.registers.pc); 
                    self.registers.pc = addr;
                    return 24;
                }

                12
            }

            // RST addr
            // 0b11<addr>111
            0xC7 | 0xCF | 0xD7 | 0xDF | 0xE7 | 0xEF | 0xF7 | 0xFF => {
                let target: u16 = (opcode & 0b00111000) as u16;
                self.push_word_to_stack(bus, self.registers.pc); // return addr
                self.registers.pc = target;
                16
            }

            // RET
            0xC9 => {
                self.registers.pc = self.pop_word(bus);
                16
            }

            // RET NZ
            0xC0 => {
                if self.registers.get_flag(Flag::Zero) {
                    return 8;
                }

                self.registers.pc = self.pop_word(bus);

                20
            }

            // RET Z
            0xC8 => {
                if !self.registers.get_flag(Flag::Zero) {
                    return 8;
                }

                self.registers.pc = self.pop_word(bus);

                20
            }

            // RET NC
            0xD0 => {
                if self.registers.get_flag(Flag::Carry) {
                    return 8;
                }

                self.registers.pc = self.pop_word(bus);

                20
            }

            // RET C
            0xD8 => {
                if self.registers.get_flag(Flag::Carry) {
                    self.registers.pc = self.pop_word(bus);
                    return 20;
                }

                8
            }

            // first range: ADD A, r8 (0x80..=0x87)
            // &
            // second range: ADC A, r8 (0x88..=0x8F)
            // &
            // ADD A, n8, & ADC A, n8 (0xC6, 0xCE)
            0x80..=0x8F | 0xC6 | 0xCE=> {
                // ADC => A + r8 + carry_in (carry left over from previous operation)
                let reg: u8 = opcode & 0b00000111;
                let is_adc: bool = (opcode & 0b00001000) != 0;
                let carry_in: u16 = if is_adc {
                    u16::from(self.registers.get_flag(Flag::Carry))
                } else {
                    0
                };

                // n8 operations require reading a byte so the value is different, it's an important distinction here
                let n8: bool = matches!(opcode, 0xC6 | 0xCE);
                
                let value: u16 = if n8 { self.fetch_byte(bus) as u16 } else { self.read_r8(reg, bus) as u16 };
                let sum: u16 = self.registers.a as u16 + value + carry_in;

                self.registers.set_flag(Flag::Carry, sum > 0xFF);

                let lo_a: u8 = self.registers.a & 0x0F;
                let lo_b: u8 = (value & 0x000F) as u8; // safe because of the mask
                self.registers
                    .set_flag(Flag::HalfCarry, lo_a + lo_b + carry_in as u8 > 0x0F);

                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, sum as u8 == 0);

                self.registers.a = sum as u8;

                // NOTE: the n8 check is technically redundant, as reg ends up == 6 regardless
                // but for readability, I'll be including the checks.
                // HL or n8s
                if reg == 0x6 || n8 {
                    return 8;
                }
                4
            }

            // SUB A, r8 (0x90..=0x97)
            // &
            // SBC A, r8 (0x98..=0x9F)
            // &
            // CP A, r8 (0xB8..=0xBF)
            // &
            // SUB A, n8, SBC A, n8 & CP A, n8 (0xD6, 0xDE, 0xFE)
            0x90..=0x9F | 0xB8..=0xBF | 0xD6 | 0xDE | 0xFE => {
                let reg: u8 = opcode & 0b00000111;
                let is_cp: bool = matches!(opcode, 0xB8..=0xBF | 0xFE);
                let is_sbc: bool = (opcode & 0b00001000) != 0 && !is_cp;
                let carry_in: u8 = if is_sbc {
                    u8::from(self.registers.get_flag(Flag::Carry))
                } else {
                    0
                };

                let n8: bool = matches!(opcode, 0xD6 | 0xDE | 0xFE);

                let value: u8 = if n8 { self.fetch_byte(bus) } else { self.read_r8(reg, bus) };

                let diff: u8 = self.sub_with_flags(value, carry_in); 

                if !is_cp {
                    self.registers.a = diff;
                }

                // see ADD A, n8
                // HL or n8
                if reg == 0x6 || n8 {
                    return 8;
                }
                4
            }

            // INC r8
            // &
            // DEC r8
            0x04 | 0x14 | 0x24 | 0x34 | 0x0C | 0x1C | 0x2C | 0x3C |
            0x05 | 0x15 | 0x25 | 0x35 | 0x0D | 0x1D | 0x2D | 0x3D => {
                // NOTE: these instructions do NOT touch the carry flag.
                let reg: u8 = (opcode & 0b00111000) >> 3;
                let value: u8 = self.read_r8(reg, bus);

                // INC
                if opcode & 0b00000001 == 0 {
                    // only 0x0F would produce a half carry for increase
                    self.registers.set_flag(Flag::HalfCarry, (value & 0x0F) == 0x0F);
                    self.registers.set_flag(Flag::Zero, value == 0xFF);
                    self.registers.set_flag(Flag::Subtraction, false);
                    self.write_r8(reg, bus, value.wrapping_add(1));
                }
                // DEC
                else {
                    // only a 0x0 would produce a half carry for decrease
                    self.registers.set_flag(Flag::HalfCarry, (value & 0x0F) == 0);
                    self.registers.set_flag(Flag::Zero, value == 0x01);
                    self.registers.set_flag(Flag::Subtraction, true);
                    self.write_r8(reg, bus, value.wrapping_sub(1));
                }

                if reg == 0x6 {
                    return 12;
                }
                4
            }

            // INC r16 & DEC r16
            0x03 | 0x13 | 0x23 | 0x33 | 
            0x0B | 0x1B | 0x2B | 0x3B => {
                // note: these instructions do not modify any flags.
                let reg: u8 = (opcode & 0b00110000) >> 4;
                let inc: bool = ((opcode & 0b00001000) >> 3) == 0x0;
                let value: u16 = self.read_r16(reg);
                if inc {
                    self.write_r16(reg, value.wrapping_add(1));
                } else {
                    self.write_r16(reg, value.wrapping_sub(1));
                }
                8
            }

            // ADD HL, r16
            0x09 | 0x19 | 0x29 | 0x39 => {
                // note: this instruction never touches the Z flag.
                let reg: u8 = (opcode & 0b00110000) >> 4;
                let hl: u16 = self.registers.get_register_pair(RegisterPairs::HL);
                let value: u16 = self.read_r16(reg);
                let lo_hl: u16 = hl & 0x0FFF;
                let lo_val: u16 = value & 0x0FFF;
                
                self.registers.set_flag(Flag::HalfCarry, lo_hl + lo_val > 0x0FFF);
                let (res, overflow) = hl.overflowing_add(value);
                self.registers.set_flag(Flag::Carry, overflow);

                self.registers.set_flag(Flag::Subtraction, false);

                self.registers.set_register_pair(RegisterPairs::HL, res);

                8
            }

            // ADD SP, e8 
            0xE8 => {
                // note: Z & N always cleared
                // Half carry and carry are calculated by the lowest byte in SP
                // even though SP is a 16 bit register.
                // (HC - based on 4 bit low nibble, C - based on low byte of SP)
                let value: u8 = self.fetch_byte(bus);
                let signed: i8 = value as i8;

                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, false);

                let lo_sp: u8 = (self.registers.sp & 0x0F) as u8;
                let lo_val: u8 = value & 0x0F;
                self.registers.set_flag(Flag::HalfCarry, lo_sp + lo_val > 0x0F);
                let res: u16= self.registers.sp.wrapping_add_signed(signed as i16);
                self.registers.set_flag(Flag::Carry, (self.registers.sp & 0xFF) + value as u16 > 0xFF);

                self.registers.sp = res;

                16
            }

            // AND A, r8 (0xA0..=0xA7, 10100<reg>)
            // &
            // AND A, n8 (0xE6)
            0xA0..=0xA7 | 0xE6 => {
                let reg: u8 = opcode & 0b00000111;
                let n8: bool = matches!(opcode, 0xE6);
                let value: u8 = if n8 { self.fetch_byte(bus) } else { self.read_r8(reg, bus) };
                self.registers.a &= value;
                self.registers.set_flag(Flag::Zero, self.registers.a == 0);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Carry, false);
                self.registers.set_flag(Flag::HalfCarry, true);

                // see ADD A, n8
                // HL or n8
                if reg == 0x06 || n8 {
                    return 8;
                }
                4
            }

            // XOR A, r8 (0xA8..=0xAF, 10101<reg>)
            // &
            // XOR A, n8 (0xEE)
            0xA8..=0xAF | 0xEE => {
                let reg: u8 = opcode & 0b00000111;
                let n8: bool = matches!(opcode, 0xEE);
                let value: u8 = if n8 { self.fetch_byte(bus) } else { self.read_r8(reg, bus) };

                self.registers.set_flag(Flag::Carry, false);
                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);

                self.registers.a ^= value;
                self.registers.set_flag(Flag::Zero, self.registers.a == 0);

                // see ADD A, n8
                // HL or n8
                if reg == 0x06 || n8 {
                    return 8;
                }
                4
            }

            // OR A, r8 (0xB0..=0xB7, 10110<reg>)
            // &
            // OR A, n8 (0xF6)
            0xB0..=0xB7 | 0xF6 => {
                let reg: u8 = opcode & 0b00000111;
                let n8: bool = matches!(opcode, 0xF6);
                let value: u8 = if n8 { self.fetch_byte(bus) } else { self.read_r8(reg, bus) };
                
                self.registers.set_flag(Flag::Carry, false);
                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);

                self.registers.a |= value;
                self.registers.set_flag(Flag::Zero, self.registers.a == 0);

                // see ADD A, n8
                // HL or n8
                if reg == 0x06 || n8 {
                    return 8;
                }
                4
            }

            // RLCA
            0x07 => {
                let last_bit: u8 = (self.registers.a & 0b10000000) >> 7;
                self.registers.a = (self.registers.a << 1) + last_bit;
                self.registers.set_flag(Flag::Carry, last_bit == 1);

                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, false);
                4
            }

            // RRCA
            0x0F => {
                let first_bit: u8 = self.registers.a & 0b00000001;
                self.registers.a = (self.registers.a >> 1) + (first_bit << 7);
                self.registers.set_flag(Flag::Carry, first_bit == 1);

                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, false); 
                4
            }
            
            // RLA
            0x17 => {
                let prev_carry: u8 = self.registers.get_flag(Flag::Carry) as u8;
                let carry: u8 = (self.registers.a & 0b10000000) >> 7;
                self.registers.a = (self.registers.a << 1) + prev_carry;
                self.registers.set_flag(Flag::Carry, carry == 1);

                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, false); 
                4
            }

            // RRA
            0x1F => {
                let prev_carry: u8 = (self.registers.get_flag(Flag::Carry) as u8) << 7;
                let carry = self.registers.a & 0b00000001;

                self.registers.a = (self.registers.a >> 1) + prev_carry;
                self.registers.set_flag(Flag::Carry, carry == 1);

                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, false); 
                4
            }

            // DAA -> Decimal Adjust Accumilator
            0x27 => {
                // this instruction changes a number such that it fits the BCD representation.
                // This specific implementation follows the rules in gbdev.io
                // https://rgbds.gbdev.io/docs/v1.0.4/gbz80.7#DAA

                let s: bool = self.registers.get_flag(Flag::Subtraction);
                let hc: bool = self.registers.get_flag(Flag::HalfCarry);
                let c: bool = self.registers.get_flag(Flag::Carry);

                if s
                {
                    let mut adjust: u8 = 0;
                    if hc {
                        adjust += 0x6; // cannot overflow
                    }
                    if c {
                        adjust += 0x60;
                    }
                    self.registers.a = self.registers.a.wrapping_sub(adjust);

                } else {
                    let mut adjust: u8 = 0;
                    if hc || self.registers.a & 0xF > 0x9 {
                        adjust += 0x6;
                    }
                    if c || self.registers.a > 0x99 {
                        adjust += 0x60;
                        self.registers.set_flag(Flag::Carry, true);
                    }
                    self.registers.a = self.registers.a.wrapping_add(adjust);
                }

                self.registers.set_flag(Flag::Zero, self.registers.a == 0);
                self.registers.set_flag(Flag::HalfCarry, false);

                4
            }

            // CPL - Complement Accumulator
            0x2F => {
                // a NOT operation on the A register
                // sets N and HC
                self.registers.set_flag(Flag::HalfCarry, true);
                self.registers.set_flag(Flag::Subtraction, true);

                self.registers.a = !self.registers.a;

                4
            }

            // SCF
            0x37 => {
                // set carry flag
                self.registers.set_flag(Flag::Carry, true);

                // this instruction also unsets HC & N
                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);

                4
            }

            // CCF
            0x3F => {
                // toggle C and unsets HC & N
                self.registers.set_flag(Flag::Carry, !self.registers.get_flag(Flag::Carry));

                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);
                4
            }

            // CB Instructions
            0xCB => {
                self.execute_cb_instruction(bus)
            }

            // DI - Disable Interrupts
            0xF3 => {
                self.IME = false;
                self.delayed_enable_interrupts = false;
                4
            }

            // EI - Enabled Interrupts
            0xFB => {
                // an interrupt cannot be followed by EI, it must
                // be delayed by one instruction, so when the next IME
                // check is being performed, IME must remain false
                // and only after it will be set to true
                self.delayed_enable_interrupts = true;
                4
            }

            // RETI - return from interrupt
            0xD9 => {
                self.registers.pc = self.pop_word(bus);
                self.IME = true;
                16
            }

            // STOP
            0x10 => {
                // STOP is usually encoded as 2 bytes
                // 0x10, 0x00
                // currently skipping this implementation until I get to
                // hardware emulation
                _ = self.fetch_byte(bus);
                self.state = CpuState::Stopped;
                4
            }

            _ => panic!("Opcode {:#04X} not implemented", opcode),
        }
    }

    fn push_word_to_stack(&mut self, bus: &mut Bus, value: u16) {
        self.registers.sp = self.registers.sp.wrapping_sub(1);
        bus.write(self.registers.sp, (value >> 8) as u8);
        self.registers.sp = self.registers.sp.wrapping_sub(1);
        bus.write(self.registers.sp, value as u8);
    }

    fn pop_word(&mut self, bus: &mut Bus) -> u16 {
        let lo: u8 = bus.read(self.registers.sp);
        self.registers.sp = self.registers.sp.wrapping_add(1);
        let hi: u8 = bus.read(self.registers.sp);
        self.registers.sp = self.registers.sp.wrapping_add(1);
        (hi as u16) << 8 | lo as u16
    }

    // this function reads the lowest 3 bits, reads that registery and returns it's value
    fn read_r8(&self, reg: u8, bus: &Bus) -> u8 {
        match reg {
            0x0 => self.registers.b,
            0x1 => self.registers.c,
            0x2 => self.registers.d,
            0x3 => self.registers.e,
            0x4 => self.registers.h,
            0x5 => self.registers.l,
            0x6 => bus.read(self.registers.get_register_pair(RegisterPairs::HL)),
            0x7 => self.registers.a,
            // It's the responsibility of the caller to correctly mask the bytes for the 0-7 range.
            _ => panic!("Invalid Registery"),
        }
    }

    fn write_r8(&mut self, reg: u8, bus: &mut Bus, value: u8) {
        match reg {
            0x0 => self.registers.b = value,
            0x1 => self.registers.c = value,
            0x2 => self.registers.d = value,
            0x3 => self.registers.e = value,
            0x4 => self.registers.h = value,
            0x5 => self.registers.l = value,
            0x6 => bus.write(self.registers.get_register_pair(RegisterPairs::HL), value),
            0x7 => self.registers.a = value,
            // It's the responsibility of the caller to correctly mask the bytes for the 0-7 range.
            _ => panic!("Registery out of range."),
        }
    }

    fn read_r16(&self, reg: u8) -> u16 {
        match reg {
            // BC
            0x00 => self.registers.get_register_pair(RegisterPairs::BC),
            // DE
            0x01 => self.registers.get_register_pair(RegisterPairs::DE),
            // HL
            0x02 => self.registers.get_register_pair(RegisterPairs::HL),
            // SP
            0x03 => self.registers.sp,

            _ => panic!("Invalid usage of read_r16, got {reg:#04x}"),
        }
    }

    fn write_r16(&mut self, reg: u8, value: u16) {
        match reg {
            // BC
            0x00 => self.registers.set_register_pair(RegisterPairs::BC, value),
            // DE
            0x01 => self.registers.set_register_pair(RegisterPairs::DE, value),
            // HL
            0x02 => self.registers.set_register_pair(RegisterPairs::HL, value),
            // SP
            0x03 => self.registers.sp = value,
            _ => panic!("Invalid usage of write_r16, got {reg:#04x}"),
        }
    }

    fn read_r16stk(&self, reg: u8) -> u16 {
        match reg {
            // BC
            0x00 => self.registers.get_register_pair(RegisterPairs::BC),
            0x01 => self.registers.get_register_pair(RegisterPairs::DE),
            0x02 => self.registers.get_register_pair(RegisterPairs::HL),
            0x03 => self.registers.get_register_pair(RegisterPairs::AF),
            _ => panic!("Invalid usage of read_r16stk, got {reg:#04x}"),
        }
    }

    fn write_r16stk(&mut self, reg: u8, value: u16) {
        match reg {
            0x00 => self.registers.set_register_pair(RegisterPairs::BC, value),
            0x01 => self.registers.set_register_pair(RegisterPairs::DE, value),
            0x02 => self.registers.set_register_pair(RegisterPairs::HL, value),
            0x03 => self.registers.set_register_pair(RegisterPairs::AF, value),
            _ => panic!("Invalid usage of read_r16stk, got {reg:#04x}"),
        }
    }

    fn r16mem_address(&mut self, reg: u8) -> u16 {
        match reg {
            0x00 => self.registers.get_register_pair(RegisterPairs::BC),
            0x01 => self.registers.get_register_pair(RegisterPairs::DE),
            // HL+
            0x02 => {
                let hl: u16 = self.registers.get_register_pair(RegisterPairs::HL);
                self.registers
                    .set_register_pair(RegisterPairs::HL, hl.wrapping_add(1));
                hl
            }
            // HL-
            0x03 => {
                let hl: u16 = self.registers.get_register_pair(RegisterPairs::HL);
                self.registers
                    .set_register_pair(RegisterPairs::HL, hl.wrapping_sub(1));
                hl
            }
            _ => panic!("Invalid usage of r16mem_address, got {reg:#04x}"),
        }
    }

    // this function deducts value and carry_in from the A registery
    // without modifying A (for the CP instruction) and returns the result
    fn sub_with_flags(&mut self, value: u8, carry_in: u8) -> u8 {
        let a: u8 = self.registers.a;
        self.registers.set_flag(Flag::Carry, value as u16 + carry_in as u16 > a as u16);

        let lo_a: u8 = a & 0x0F;
        let lo_value: u8 = value & 0x0F;
        self.registers.set_flag(Flag::HalfCarry, lo_value + carry_in > lo_a);

        self.registers.set_flag(Flag::Subtraction, true);

        let diff: u8 = a.wrapping_sub(value).wrapping_sub(carry_in);
        self.registers.set_flag(Flag::Zero, diff == 0);

        diff
    }

    fn execute_cb_instruction(&mut self, bus: &mut Bus) -> u8 {
        let opcode: u8 = self.fetch_byte(bus);
        let reg: u8 = opcode & 0b00000111;
        match opcode {
            // RLC - left rotate and maintain carry
            0x00..=0x07 => {
                let value: u8 = self.read_r8(reg, bus);
                let last_bit: u8 = (value & 0b10000000) >> 7;
                let res: u8 = (value << 1) + last_bit;
                self.registers.set_flag(Flag::Carry, last_bit == 0x1);
                self.write_r8(reg, bus, res);

                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, res == 0);

                // [HL] accessed
                if reg == 0x6 {
                    return 16;
                }
                8
            }
            // RRC - right rotate and maintain carry
            0x08..=0x0F => {
                let value: u8 = self.read_r8(reg, bus);
                let first_bit: u8 = value & 0b00000001;
                let res: u8 = (value >> 1) + (first_bit << 7);
                self.registers.set_flag(Flag::Carry, first_bit == 1);
                self.write_r8(reg, bus, res);

                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, res == 0);

                if reg == 0x6 {
                    return 16;
                }
                8
            }
            // RL
            0x10..=0x17 => {
                // rotate left, last bit becomes the new carry, old carry replaces first bit
                let value: u8 = self.read_r8(reg, bus);
                let last_bit: u8 = (value & 0b10000000) >> 7;
                let c: u8 = self.registers.get_flag(Flag::Carry) as u8;
                let res: u8 = (value << 1) + c;
                self.registers.set_flag(Flag::Carry, last_bit == 1);

                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, res == 0);

                self.write_r8(reg, bus, res);

                if reg == 0x6 {
                    return 16;
                }
                8
            }
            // RR
            0x18..=0x1F => {
                // rotate right, first bit becomes new carry, old carry replaces last bit
                let value: u8 = self.read_r8(reg, bus);
                let first_bit: u8 = value & 0b00000001;
                let c: u8 = self.registers.get_flag(Flag::Carry) as u8;
                let res: u8 = (value >> 1) + (c << 7);
                self.registers.set_flag(Flag::Carry, first_bit == 0x1);

                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, res == 0);

                self.write_r8(reg, bus, res);

                if reg == 0x6 {
                    return 16;
                }
                8
            }
            // SLA - arithmetic shift left
            0x20..=0x27 => {
                let value: u8 = self.read_r8(reg, bus);
                let carry: bool = ((value & 0b10000000) >> 7) == 0x1;
                let res: u8 = value << 1;
                self.registers.set_flag(Flag::Carry, carry);
                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, res == 0);
                self.write_r8(reg, bus, res);

                if reg == 0x6 {
                    return 16;
                }
                8 
            }
            // SRA - arithmetic shift right
            0x28..=0x2F => {
                let value: u8 = self.read_r8(reg, bus);
                let carry: bool = (value & 0b00000001) == 0x1;
                let last_bit: u8 = value & 0b10000000;
                let res: u8 = (value >> 1) + last_bit;

                self.registers.set_flag(Flag::Carry, carry);
                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, res == 0);

                self.write_r8(reg, bus, res);

                if reg == 0x6 {
                    return 16;
                }
                8 
            }
            // SWAP - swap upper and lower nibbles
            0x30..=0x37 => {
                let value: u8 = self.read_r8(reg, bus);
                let lo_nibble: u8 = (value & 0b00001111) << 4;
                let hi_nibble: u8 = (value & 0b11110000) >> 4;
                let res: u8 = lo_nibble | hi_nibble;

                self.write_r8(reg, bus, lo_nibble | hi_nibble);
                self.registers.set_flag(Flag::Carry, false);
                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, res == 0);

                if reg == 0x6 {
                    return 16;
                }
                8 
            }

            // SRL - logical shift right
            0x38..=0x3F => {
                let value: u8 = self.read_r8(reg, bus);
                let first_bit: u8 = value & 0b00000001;
                self.registers.set_flag(Flag::Carry, first_bit == 0x1);
                let res: u8 = value >> 1;
                self.write_r8(reg, bus, res);

                self.registers.set_flag(Flag::HalfCarry, false);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, res == 0);

                if reg == 0x6 {
                    return 16;
                }
                8  
            }

            // BIT - test a bit
            0x40..=0x7F => {
                let value: u8 = self.read_r8(reg, bus);
                let bit_index: u8 = (opcode & 0b00111000) >> 3;
                self.registers.set_flag(Flag::HalfCarry, true);
                self.registers.set_flag(Flag::Subtraction, false);

                let bit: u8 = (value >> bit_index) & 0b00000001;
                self.registers.set_flag(Flag::Zero, bit == 0);

                if reg == 0x6 {
                    return 12;
                }
                8  
            }

            // RES - clear a bit
            0x80..=0xBF => {
                let value: u8 = self.read_r8(reg, bus);
                let bit_index: u8 = (opcode & 0b00111000) >> 3;
                let inverted_mask: u8 = !(0x01 << bit_index);

                self.write_r8(reg, bus, value & inverted_mask);

                if reg == 0x6 {
                    return 16;
                }
                8  
            }

            // SET - set a bit
            0xC0..=0xFF => {
                let value: u8 = self.read_r8(reg, bus);
                let bit_index: u8 = (opcode & 0b00111000) >> 3;
                let mask: u8 = 0x01 << bit_index;

                self.write_r8(reg, bus, value | mask);

                if reg == 0x6 {
                    return 16;
                }
                8  
            }
        }
    }

    fn get_bit(&self, value: u8, position: u8) -> bool {
        if position > 7 {
            panic!("Bit position cannot be higher than 7");
        }
        let mask = 0x01 << position;
        (value & mask) > 0
    }

}
