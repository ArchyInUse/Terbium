// AF, BC, DE, & HL - data registers, can be used in pairs
// f - flag, lower 4 bits always read 0
pub struct Registers {
    pub a: u8,
    pub f: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,

    pub pc: u16,
    pub sp: u16,
}

#[derive(Debug, Copy, Clone)]
pub enum RegisterPairs {
    AF,
    BC,
    DE,
    HL,
}

// the F register's lower 4 bytes are always 0 no matter what
const F_REGISTER_MASK: u8 = 0b11110000;

#[derive(Debug, Copy, Clone)]
#[repr(u8)]
pub enum Flag {
    Zero = 0b10000000,
    Subtraction = 0b01000000,
    HalfCarry = 0b00100000,
    Carry = 0b00010000,
}

impl Registers {
    pub fn new() -> Self {
        Self {
            a: 0,
            f: 0,
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            h: 0,
            l: 0,
            pc: 0,
            sp: 0,
        }
    }

    pub fn get_register_pair(&self, pair: RegisterPairs) -> u16 {
        match pair {
            RegisterPairs::AF => ((self.a as u16) << 8 | (self.f as u16)),
            RegisterPairs::BC => ((self.b as u16) << 8 | (self.c as u16)),
            RegisterPairs::DE => ((self.d as u16) << 8 | (self.e as u16)),
            RegisterPairs::HL => ((self.h as u16) << 8 | (self.l as u16)),
        }
    }

    pub fn set_register_pair(&mut self, pair: RegisterPairs, data: u16) {
        match pair {
            RegisterPairs::AF => {
                self.a = (data >> 8) as u8;
                self.f = ((data as u8) & F_REGISTER_MASK)
            }
            RegisterPairs::BC => {
                self.b = (data >> 8) as u8;
                self.c = data as u8
            }
            RegisterPairs::DE => {
                self.d = (data >> 8) as u8;
                self.e = data as u8
            }
            RegisterPairs::HL => {
                self.h = (data >> 8) as u8;
                self.l = data as u8
            }
        }
    }

    pub fn get_flag(&self, flag: Flag) -> bool {
        self.f & flag as u8 != 0
    }

    pub fn set_flag(&mut self, flag: Flag, value: bool) {
        let mask = flag as u8;
        if value {
            self.f |= mask;
        } else {
            self.f &= !mask;
        }
    }
}
