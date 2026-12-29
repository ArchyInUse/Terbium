pub const IF_ADDR: usize = 0xFF0F;
pub const IE_ADDR: usize = 0xFFFF;

pub trait Bus {
    fn read(&self, address: u16) -> u8;

    fn write(&mut self, address: u16, value: u8);

    fn load_sequence(&mut self, data: &[u8]);

    fn get_if(&self) -> u8 {
        self.read(IF_ADDR as u16)
    }

    fn get_ie(&self) -> u8 {
        self.read(IE_ADDR as u16)
    }
}
