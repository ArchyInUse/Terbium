//! DmgBus: the original Game Boy's memory map.
//!
//! | Range         | Region                                   |
//! |---------------|------------------------------------------|
//! | $0000 - $7FFF | ROM (two 16 KB banks), read-only         |
//! | $8000 - $9FFF | VRAM                                     |
//! | $A000 - $BFFF | cartridge RAM                            |
//! | $C000 - $DFFF | WRAM                                     |
//! | $E000 - $FDFF | echo RAM, a mirror of $C000 - $DDFF      |
//! | $FE00 - $FE9F | OAM                                      |
//! | $FEA0 - $FEFF | unusable: reads $00, ignores writes      |
//! | $FF00 - $FF7F | I/O registers (IF is $FF0F)              |
//! | $FF80 - $FFFE | HRAM                                     |
//! | $FFFF         | IE                                       |

use terbium::bus::Bus;
use terbium::dmgbus::DmgBus;

const BANK: usize = 0x4000;

/// Test data where neighbouring bytes differ, and so do the two ROM banks
/// (251 is prime, so the pattern doesn't line up with $4000).
fn pattern(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i % 251) as u8 + 1).collect()
}

/// Loads `len` bytes, then checks all of ROM: the data first, zeros after it.
fn check_load(len: usize) {
    let data = pattern(len);
    let mut bus = DmgBus::new();
    bus.load_sequence(&data);

    for address in 0..2 * BANK {
        let expected = data.get(address).copied().unwrap_or(0x00);
        assert_eq!(bus.read(address as u16), expected, "at ${address:04X}");
    }
    assert_eq!(bus.read(0x8000), 0x00); // nothing spilled into VRAM
}

// ---- RAM regions ----

/// The first and last byte of every RAM region, all written before any is
/// read, so a region that overlaps its neighbour would show up.
#[test]
fn ram_region_edges_are_separate() {
    let edges: [u16; 10] = [
        0x8000, 0x9FFF, // VRAM
        0xA000, 0xBFFF, // cartridge RAM
        0xC000, 0xDFFF, // WRAM
        0xFE00, 0xFE9F, // OAM
        0xFF80, 0xFFFE, // HRAM
    ];
    let mut bus = DmgBus::new();

    for (i, &address) in edges.iter().enumerate() {
        bus.write(address, i as u8 + 1);
    }
    for (i, &address) in edges.iter().enumerate() {
        assert_eq!(bus.read(address), i as u8 + 1, "at ${address:04X}");
    }
}

// ---- echo RAM ----

/// A write to WRAM shows up $2000 higher, at both ends of the mirror.
#[test]
fn echo_ram_shows_wram_writes() {
    let mut bus = DmgBus::new();
    bus.write(0xC000, 0x12);
    bus.write(0xDDFF, 0x34);
    assert_eq!(bus.read(0xE000), 0x12);
    assert_eq!(bus.read(0xFDFF), 0x34);
}

/// A write to echo RAM lands in WRAM.
#[test]
fn echo_ram_writes_reach_wram() {
    let mut bus = DmgBus::new();
    bus.write(0xE000, 0x56);
    bus.write(0xFDFF, 0x78);
    assert_eq!(bus.read(0xC000), 0x56);
    assert_eq!(bus.read(0xDDFF), 0x78);
}

/// The mirror is $200 bytes shorter than WRAM. $DE00 + $2000 is $FE00, which is
/// OAM, so the two must not affect each other.
#[test]
fn wram_past_the_echo_is_not_mirrored() {
    let mut bus = DmgBus::new();
    bus.write(0xDE00, 0x11);
    assert_eq!(bus.read(0xFE00), 0x00);
    bus.write(0xFE00, 0x22);
    assert_eq!(bus.read(0xDE00), 0x11);
}

// ---- ROM ----

/// Writes to either ROM bank change nothing.
#[test]
fn rom_is_read_only() {
    let data = pattern(2 * BANK);
    let mut bus = DmgBus::new();
    bus.load_sequence(&data);

    for address in [0x0000, 0x3FFF, 0x4000, 0x7FFF] {
        let before = data[usize::from(address)];
        bus.write(address, !before);
        assert_eq!(bus.read(address), before, "at ${address:04X}");
    }
}

#[test]
fn load_nothing() {
    check_load(0);
}

#[test]
fn load_small_program() {
    check_load(100);
}

/// Exactly bank 0: nothing goes into the second bank.
#[test]
fn load_exactly_one_bank() {
    check_load(BANK);
}

/// One byte more than bank 0 holds, so it goes to $4000.
#[test]
fn load_one_byte_into_second_bank() {
    check_load(BANK + 1);
}

/// 32 KB, the biggest cartridge that works without a mapper.
#[test]
fn load_exactly_two_banks() {
    check_load(2 * BANK);
}

#[test]
#[should_panic(expected = "bigger than bank_0 and bank_n")]
fn load_more_than_two_banks_panics() {
    DmgBus::new().load_sequence(&pattern(2 * BANK + 1));
}

// ---- unusable area ----

#[test]
fn unusable_area_reads_zero_and_ignores_writes() {
    let mut bus = DmgBus::new();
    for address in 0xFEA0..=0xFEFF {
        bus.write(address, 0xAB);
        assert_eq!(bus.read(address), 0x00, "at ${address:04X}");
    }
    assert_eq!(bus.read(0xFE9F), 0x00); // OAM just below is untouched
    assert_eq!(bus.read(0xFF00), DmgBus::new().read(0xFF00)); // and so is I/O just above
}

// ---- I/O, IF, IE ----

/// SCY ($FF42) is a plain register: all 8 bits can be read and written.
#[test]
fn io_register_stores_its_value() {
    let mut bus = DmgBus::new();
    bus.write(0xFF42, 0xA5);
    assert_eq!(bus.read(0xFF42), 0xA5);
}

#[test]
fn interrupt_registers_start_values() {
    let bus = DmgBus::new();
    assert_eq!(bus.read(0xFF0F), 0xE1); // VBlank requested, top 3 bits set
    assert_eq!(bus.read(0xFFFF), 0x00);
    assert_eq!(bus.get_if(), 0xE1);
    assert_eq!(bus.get_ie(), 0x00);
}

/// IF only has 5 real bits. The top 3 read as 1, whatever is written.
#[test]
fn if_top_bits_always_read_one() {
    let mut bus = DmgBus::new();
    for value in 0x00..=0xFF {
        bus.write(0xFF0F, value);
        assert_eq!(bus.read(0xFF0F), value | 0b1110_0000);
        assert_eq!(bus.get_if(), value | 0b1110_0000);
    }
}

/// Unlike IF, IE keeps all 8 bits. It sits right after HRAM but isn't part of it.
#[test]
fn ie_keeps_all_bits() {
    let mut bus = DmgBus::new();
    for value in 0x00..=0xFF {
        bus.write(0xFFFF, value);
        assert_eq!(bus.read(0xFFFF), value);
        assert_eq!(bus.get_ie(), value);
    }
    assert_eq!(bus.read(0xFFFE), 0x00);
}
