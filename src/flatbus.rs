use crate::bus::{Bus, IE_ADDR, IF_ADDR};

pub struct FlatBus {
    pub memory: [u8; 0x10000],
}

impl FlatBus {
    pub fn new() -> Self {
        let mut bus = Self {
            memory: [0; 0x10000],
        };

        bus.memory[IE_ADDR] = 0x00;
        bus.memory[IF_ADDR] = 0xE1;

        bus
    }

    fn write_if(&mut self, value: u8) {
        let mask: u8 = 0b11100000;
        let data: u8 = value | mask;

        self.memory[IF_ADDR] = data;
    }
}

impl Bus for FlatBus {
    fn read(&self, address: u16) -> u8 {
        self.memory[usize::from(address)]
    }

    fn write(&mut self, address: u16, value: u8) {
        if address == IF_ADDR as u16 {
            self.write_if(value);
        } else {
            self.memory[usize::from(address)] = value;
        }
    }

    fn load_sequence(&mut self, data: &[u8]) {
        if data.len() > self.memory.len() {
            panic!("data exceeds memory bank range.")
        }
        self.memory[..data.len()].copy_from_slice(data);
    }
}
