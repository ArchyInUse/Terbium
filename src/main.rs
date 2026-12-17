mod bus;
mod cpu;
mod gameboy;

use gameboy::GameBoy;

fn main() {
    let program: [u8; 9] = [
        0x3E, 0x05,       // LD A, $05
        0x06, 0x03,       // LD B, $03
        0x80,             // ADD A, B
        0xEA, 0x00, 0xC0, // LD [$C000], A
        0x00,             // NOP
    ];

    let mut gameboy = GameBoy::new();
    gameboy.load_program(&program, 0x0000);

    gameboy.print_trace_header();
    // run until PC walks off the end of the program
    while usize::from(gameboy.pc()) < program.len() {
        gameboy.step_traced();
    }

    println!();
    gameboy.print_state();
    gameboy.print_memory(0xC000, 16);
}
