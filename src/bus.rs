pub struct Bus {
    pub memory: [u8; 0x10000],
}

impl Bus {
    pub fn new() -> Self {
        Self {
            memory: [0; 0x10000],
        }
    }

    pub fn read(&self, address: u16) -> u8 {
        self.memory[usize::from(address)]
    }

    pub fn write(&mut self, address: u16, value: u8) {
        self.memory[usize::from(address)] = value;
    }

    pub fn load_sequence(&mut self, data: &[u8], offset: u16) {
        // to keep with consistency of accepting a u16
        let off = usize::from(offset);
        if off + data.len() > self.memory.len() {
            panic!("data exceeds memory bank range.")
        }
        self.memory[off..off + data.len()].copy_from_slice(data);
    }
}
