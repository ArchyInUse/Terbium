mod debug;

use crate::bus::Bus;
use crate::cpu::Cpu;
use crate::cpu::registers::Registers;
use crate::dmgbus::DmgBus;


pub struct GameBoy<B: Bus = DmgBus> {
    cpu: Cpu,
    bus: B,
    cycles: u64, // total T-cycles executed
}

impl GameBoy<DmgBus> {
    pub fn new() -> Self {
        Self::with_bus(DmgBus::new())
    }
}

impl<B: Bus> GameBoy<B> {
    // maintain genericability with either flat bus, DMG bus (or in the future also GB color bus)
    pub fn with_bus(bus: B) -> Self {
        Self {
            cpu: Cpu::new(),
            bus,
            cycles: 0,
        }
    }

    pub fn load_program(&mut self, program: &[u8], offset: u16) {
        self.bus.load_sequence(program, offset);
    }

    pub fn pc(&self) -> u16 {
        self.cpu.registers().pc
    }

    pub fn registers(&self) -> &Registers {
        self.cpu.registers()
    }

    pub fn read(&self, address: u16) -> u8 {
        self.bus.read(address)
    }

    /// Total T-cycles executed so far.
    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    pub fn step(&mut self) -> u8 {
        let cycles: u8 = self.cpu.step(&mut self.bus);
        self.cycles += u64::from(cycles);
        cycles
    }
}
