pub const IF_ADDR: usize = 0xFF0F;
pub const IE_ADDR: usize = 0xFFFF;

pub struct Bus {
    pub memory: [u8; 0x10000],
}

impl Bus {
    pub fn new() -> Self {
        let mut bus = Self {
            memory: [0; 0x10000],
        };

        bus.memory[IE_ADDR] = 0x00;
        bus.memory[IF_ADDR] = 0xE1;

        bus
    }

    pub fn read(&self, address: u16) -> u8 {
        self.memory[usize::from(address)]
    }

    pub fn write(&mut self, address: u16, value: u8) {
        if address == IF_ADDR as u16 {
            self.write_if(value);
        }
        else {
            self.memory[usize::from(address)] = value;
        }
    }

    pub fn load_sequence(&mut self, data: &[u8], offset: u16) {
        // to keep with consistency of accepting a u16
        let off = usize::from(offset);
        if off + data.len() > self.memory.len() {
            panic!("data exceeds memory bank range.")
        }
        self.memory[off..off + data.len()].copy_from_slice(data);
    }

    fn write_if(&mut self, value: u8) {
        let mask: u8 = 0b11100000;
        let data: u8 = value | mask;

        self.memory[IF_ADDR] = data;
    }

    pub fn get_if(&self) -> u8 {
        self.memory[IF_ADDR]
    }

    pub fn get_ie(&self) -> u8 {
        self.memory[IE_ADDR]
    }
}
