use terbium::gameboy::GameBoy;

fn main() {
    let gameboy = GameBoy::new();
    gameboy.print_state();
}
