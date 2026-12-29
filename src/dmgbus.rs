use crate::bus::{Bus, IE_ADDR, IF_ADDR};

pub struct DmgBus {
    rom_bank_0: [u8; 0x4000], // 0x0    ..= 0x3FFF
    rom_bank_n: [u8; 0x4000], // 0x4000 ..= 0x7FFF
    vram: [u8; 0x2000],       // 0x8000 ..= 0x9FFF
    cram: [u8; 0x2000],       // 0xA000 ..= 0xBFFF (cartridge RAM)
    wram: [u8; 0x2000],       // 0xC000 ..= 0xDFFF
    // no echo ram needed as we can virtualize the access straight to WRAM
    oam:  [u8; 0xA0],         // 0xFE00 ..= 0xFE9F 
    // FEA0–FEFF are unusable
    io:   [u8; 0x80],         // 0xFF00 ..= 0xFF7F
    hram: [u8; 0x7F],         // 0xFF80 ..= 0xFFFE
    
    #[allow(non_snake_case)]
    IE: u8
}

impl DmgBus {
    pub fn new() -> Self {
        let mut bus: DmgBus = Self {
            rom_bank_0: [0; 0x4000],
            rom_bank_n: [0; 0x4000],
            vram: [0; 0x2000],
            cram: [0; 0x2000],
            wram: [0; 0x2000],
            oam: [0; 0xA0],
            io: [0; 0x80],
            hram: [0; 0x7F],

            IE: 0x00,
        };

        bus.io[0x0F] = 0xE1; // IF

        bus
    }

    fn write_if(&mut self, value: u8) {
        let mask: u8 = 0b11100000;
        let data: u8 = value | mask;

        self.io[0x0F] = data;
    }

    fn read_if(&self) -> u8 {
        self.io[0x0F]
    }
}

impl Bus for DmgBus {
    fn read(&self, address: u16) -> u8 {
        let addr: usize = usize::from(address);

        match address {
            0x0000..=0x3FFF => self.rom_bank_0[addr],
            0x4000..=0x7FFF => self.rom_bank_n[addr - 0x4000],
            0x8000..=0x9FFF => self.vram[addr - 0x8000],
            0xA000..=0xBFFF => self.cram[addr - 0xA000],
            0xC000..=0xDFFF => self.wram[addr - 0xC000],
            0xE000..=0xFDFF => self.wram[addr - 0xE000],
            0xFE00..=0xFE9F => self.oam[addr - 0xFE00],
            0xFEA0..=0xFEFF => 0x00,
            0xFF00..=0xFF7F => self.io[addr - 0xFF00],
            0xFF80..=0xFFFE => self.hram[addr - 0xFF80],
            0xFFFF => self.IE,
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        let addr: usize = usize::from(address);

        match address {
            0x0000..=0x7FFF => {}
            0x8000..=0x9FFF => self.vram[addr - 0x8000] = value,
            0xA000..=0xBFFF => self.cram[addr - 0xA000] = value,
            0xC000..=0xDFFF => self.wram[addr - 0xC000] = value,
            0xE000..=0xFDFF => self.wram[addr - 0xE000] = value, // echo ram
            0xFE00..=0xFE9F => self.oam[addr - 0xFE00] = value,
            0xFEA0..=0xFEFF => {} // unusable memory
            0xFF0F => self.write_if(value),
            0xFF00..=0xFF7F => self.io[addr - 0xFF00] = value,
            0xFF80..=0xFFFE => self.hram[addr - 0xFF80] = value,
            0xFFFF => self.IE = value,
        }
    }

    fn load_sequence(&mut self, data: &[u8]) {
        let bank_0_size: usize = self.rom_bank_0.len();

        if data.len() > bank_0_size {
            let (bank_0_data, bank_n_data) = data.split_at(bank_0_size);
            self.rom_bank_0.copy_from_slice(bank_0_data);

            let bank_n_slice_size = bank_n_data.len();
            if bank_n_slice_size > self.rom_bank_n.len() {
                panic!("tried to load sequence bigger than bank_0 and bank_n size combined.");
            }
            self.rom_bank_n[..bank_n_slice_size].copy_from_slice(bank_n_data);
        }
        else {
            self.rom_bank_0[..data.len()].copy_from_slice(data);
        }
    }
}
