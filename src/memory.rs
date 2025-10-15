use core::panic;

use crate::rom::ROM;

pub struct MMU<'a> {
    pub ram: [u8; 0x2000], // 8KB [C000-DFFF]
    rom: &'a ROM,
}

impl<'a> MMU<'a> {
    pub fn new(rom: &'a ROM) -> Self {
        MMU { 
            ram: [0; 0x2000],
            rom,
        }
    }

    pub fn fetch_byte(&self, addr: u16) -> u8 {
        match addr {
             0x0000 ..= 0x3FFF => { // ROM BANK 0
                self.rom.data[addr as usize]
            },
            0x4000 ..= 0x7FFF => { // Switchable ROM BANK
                self.rom.data[addr as usize] // By default get rom data at the moment // TODO 
            },
            0x8000 ..=0x9FFF => { // Video RAM
                panic!("FETCH_BYTE: Not implemented video ram"); 
            },
            0xA000 ..=0xBFFF => { // Switchable RAM Bank
                panic!("FETCH_BYTE: Not implemented switchable ram bank");
            },
            0xC000 ..=0xDFFF => self.ram[addr as usize - 0xC000], // Internal Ram 8kb
            0xE000 ..=0xFDFF => self.ram[(addr - 0xE000) as usize % 0x2000], // Echo Internal Ram 7.5kb range
            0xFE00 ..=0xFE9F => {panic!("FETCH_BYTE: OAM not implemented");}, // Sprite Attrib Memory (OAM)
            0xFEA0 ..=0xFEFF => {0x0}, //Empty but unusuable for I/O
            0xFF00 ..=0xFF4B => { // I/O PORTS
                panic!("FETCH_BYTE: Not implemented MMU I/O PORTS"); 
            },
            0xFF4C ..=0xFF7C => {0x0}, //Empty but unusuable for I/O
            0xFF80 ..=0xFFFE => {panic!("FETCH_BYTE: Not implemented HRAM");},
            0xFFFF => {
                panic!("FETCH_BYTE: Not implemented MMU Enable Register");  
            }
            _ => {
                panic!("FETCH_BYTE: Not implemented MMU unexpected area");
            }
        }
        
    }

    pub fn set_byte(&mut self, addr: u16, value: u8) {
       match addr {
            0x0000 ..= 0x3FFF => { // ROM BANK 0
                panic!("SET BYTE: Trying to write to ROM");
            },
            0x4000 ..= 0x7FFF => { // Switchable ROM BANK
                panic!("SET BYTE: Trying to write to ROM");
            },
            0x8000 ..=0x9FFF => { // Video RAM
                panic!("SET_BYTE: Not implemented video ram"); 
            },
            0xA000 ..=0xBFFF => { // Switchable RAM Bank
                panic!("SET_BYTE: Not implemented switchable ram bank");
            },
            0xC000 ..=0xDFFF => self.ram[addr as usize - 0xC000] = value, // Internal Ram 8kb
            0xE000 ..=0xFDFF => self.ram[(addr - 0xE000) as usize % 0x2000] = value, // Echo Internal Ram 7.5kb range
            0xFE00 ..=0xFE9F =>  {panic!("SET_BYTE: OAM not implemented");},// Sprite Attrib Memory (OAM)
            0xFEA0 ..=0xFEFF => {}, //Empty but unusuable for I/O
            0xFF00 ..=0xFF4B => { // I/O PORTS
                panic!("SET_BYTE: Not implemented MMU I/O PORTS"); 
            },
            0xFF4C ..=0xFF7C => {}, //Empty but unusuable for I/O
            0xFF80 ..=0xFFFE => {panic!("SET_BYTE: Not implemented HRAM"); },
            0xFFFF => {
                 panic!("SET_BYTE: Not implemented MMU Enable Register");  
            }
            _ => {
                panic!("SET_BYTE: Not implemented MMU unexpected area");
            }
        }
    }
}