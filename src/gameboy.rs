mod debug;

use crate::bus::Bus;
use crate::cpu::Cpu;

pub struct GameBoy {
    cpu: Cpu,
    bus: Bus,
    cycles: u64, // total T-cycles executed
}

impl GameBoy {
    pub fn new() -> Self {
        Self {
            cpu: Cpu::new(),
            bus: Bus::new(),
            cycles: 0,
        }
    }

    pub fn load_program(&mut self, program: &[u8], offset: u16) {
        self.bus.load_sequence(program, offset);
    }

    pub fn pc(&self) -> u16 {
        self.cpu.registers().pc
    }

    pub fn step(&mut self) -> u8 {
        let cycles = self.cpu.step(&mut self.bus);
        self.cycles += u64::from(cycles);
        cycles
    }
}
