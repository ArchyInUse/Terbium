mod instructions;
pub mod registers;

use registers::Registers;

use crate::{bus::Bus, cpu::registers::Flag};

pub struct Cpu {
    registers: Registers,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            registers: Registers::new(),
        }
    }

    /// Read-only access to the registers, for debugging / inspection.
    pub fn registers(&self) -> &Registers {
        &self.registers
    }

    pub fn fetch_byte(&mut self, bus: &Bus) -> u8 {
        let data = bus.read(self.registers.pc);

        // revert to 0 when reaching memory limit
        self.registers.pc = self.registers.pc.wrapping_add(1);

        data
    }

    pub fn fetch_word(&mut self, bus: &Bus) -> u16 {
        let lo: u8 = self.fetch_byte(bus);
        let hi: u8 = self.fetch_byte(bus);

        (hi as u16) << 8 | (lo as u16)
    }

    // return clock cycles
    pub fn step(&mut self, bus: &mut Bus) -> u8 {
        let opcode = self.fetch_byte(bus);

        match opcode {
            // NOP
            0x00 => 4,
            
            // LD A, n8
            0x3E => {
                self.registers.a = self.fetch_byte(bus);
                8
            }

            // LD B, n8
            0x06 => {
                self.registers.b = self.fetch_byte(bus);
                8
            }

            // LD B, A
            0x47 => {
                self.registers.b = self.registers.a;
                4
            }

            // LD A, B
            0x78 => {
                self.registers.a = self.registers.b;
                4
            }

            // ADD A, B
            0x80 => {
                let (res, overflow) = self.registers.a.overflowing_add(
                    self.registers.b);
                self.registers.set_flag(Flag::Carry, overflow);
                self.registers.set_flag(Flag::Subtraction, false);
                self.registers.set_flag(Flag::Zero, res == 0); // cpu doesn't check overflow intentionally here
                
                // half carry
                let lo_a: u8 = self.registers.a & 0x0F;
                let lo_b: u8 = self.registers.b & 0x0F;
                self.registers.set_flag(Flag::HalfCarry, lo_a + lo_b > 0x0F);

                self.registers.a = res;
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

            // JP n16
            0xC3 => {
                let addr: u16 = self.fetch_word(bus);
                self.registers.pc = addr;
                16
            }
            
            // INC A
            0x3C => {
                // note: this instruction does NOT change the carry flag.
                let lo = self.registers.a & 0x0F;
                self.registers.set_flag(Flag::HalfCarry, lo + 1 > 0x0F);                
                
                self.registers.a = self.registers.a.wrapping_add(1);
                self.registers.set_flag(Flag::Zero, self.registers.a == 0);

                self.registers.set_flag(Flag::Subtraction, false);
                4
            }

            // DEC A
            0x3D => {
                // note: this instruction does NOT change the carry flag.
                self.registers.set_flag(Flag::Subtraction, true);
                self.registers.a = self.registers.a.wrapping_sub(1);
                
                let lo = self.registers.a & 0x0F;
                self.registers.set_flag(Flag::Zero, self.registers.a == 0);
                self.registers.set_flag(Flag::HalfCarry, lo == 0x0F);
                4 
            }

            // SUB A, B
            0x90 => {
                let lo_a = self.registers.a & 0x0F;
                let lo_b = self.registers.b & 0x0F;
                self.registers.set_flag(Flag::HalfCarry, lo_b > lo_a);

                self.registers.set_flag(Flag::Subtraction, true);
                self.registers.set_flag(Flag::Carry, self.registers.b > self.registers.a);
                self.registers.a = self.registers.a.wrapping_sub(self.registers.b);
                self.registers.set_flag(Flag::Zero, self.registers.a == 0);
                4
            }

            // CP A, n8
            0xFE => {
                let n8: u8 = self.fetch_byte(bus);
                let lo_a: u8 = self.registers.a & 0x0F;
                let lo_b: u8 = n8 & 0x0F;
                self.registers.set_flag(Flag::HalfCarry, lo_b > lo_a);

                self.registers.set_flag(Flag::Subtraction, true);
                self.registers.set_flag(Flag::Carry, n8 > self.registers.a);
                self.registers.set_flag(Flag::Zero, self.registers.a == n8);

                8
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

            // JR Z, e8
            0x28 => {
                let jump: i8 = self.fetch_byte(bus) as i8;
                if !self.registers.get_flag(Flag::Zero) {
                    return 8;
                }
                self.registers.pc = self.registers.pc.wrapping_add_signed(jump.into());

                12
            }

            _ => panic!("Opcode {:#04X} not implemented", opcode)
        }
    }
}
