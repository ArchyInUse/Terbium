// what the CPU needs from a memory bus
// FlatBus (one flat 64KB array, used by the tests) and
// DmgBus (the real memory map) both implement this

pub const IF_ADDR: usize = 0xFF0F;
pub const IE_ADDR: usize = 0xFFFF;

pub trait Bus {
    fn read(&self, address: u16) -> u8;

    fn write(&mut self, address: u16, value: u8);

    // puts `data` into memory starting at `offset`, used for loading programs,
    // so it has to be able to write into ROM
    fn load_sequence(&mut self, data: &[u8], offset: u16);

    // default methods, every bus gets these for free
    fn get_if(&self) -> u8 {
        self.read(IF_ADDR as u16)
    }

    fn get_ie(&self) -> u8 {
        self.read(IE_ADDR as u16)
    }
}
