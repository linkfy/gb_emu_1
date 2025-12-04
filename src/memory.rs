use core::panic;

use crate::rom::ROM;

pub struct MMU<'a> {
    pub vram: [u8; 0x2000], // 8KB [8000-9FFF]
    pub ram: [u8; 0x2000], // 8KB [C000-DFFF]
    pub hram: [u8; 0x7F], // 0xFF80–0xFFFE
    pub sb: u8, // 0xFF01
    pub sc: u8, // 0xFF02
    pub div: u16, // 0xFF04
    pub tima: u8, // 0xFF05
    pub tma: u8, // 0xFF06
    pub tac: u8, // 0xFF07
    pub iflag: u8, // 0xFF0F
    pub nr50: u8, // 0xFF24
    pub nr51: u8, // 0xFF25
    pub nr52: u8, // 0xFF26
    pub lcdc: u8, // 0xFF40
    pub stat: u8, // 0xFF41
    pub scy: u8, // 0xFF42 SCY
    pub scx: u8, // 0xFF43 SCX
    pub ly: u8, // 0xFF44 LCDC Y-Coordinate
    pub lyc: u8, // 0xFF45 LYC Y-Coordinate Compare
    pub bgp: u8, // 0xFF47 BGP
    pub obp0: u8, // 0xFF48 OBP0
    pub obp1: u8, // 0xFF49 OBP1
    pub wy: u8, // 0xFF4A WY
    pub wx: u8, // 0xFF4B WY
    pub ie: u8, // 0xFFFF
    rom: &'a ROM,
}

impl<'a> MMU<'a> {
    pub fn new(rom: &'a ROM) -> Self {
        MMU { 
            vram: [0; 0x2000],
            ram: [0; 0x2000],
            hram: [0; 0x7F],
            sb: 0x0,
            sc: 0x0,
            div: 0x0,
            tima: 0x0,
            tma: 0x0,
            tac: 0x0,
            iflag: 0x0,
            nr50: 0x00,
            nr51: 0x00,
            nr52: 0xF1, // Bits 4-6 = 1, bit 7 = 1 (Sound enabled)
            lcdc: 0x91,
            stat: 0x00,
            scy: 0x0,
            scx: 0x0,
            ly: 0x0,
            lyc: 0x0,
            bgp: 0xFC,
            obp0: 0xFF,
            obp1: 0xFF,
            wy: 0x0,
            wx: 0x0,
            ie: 0x0,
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
            0x8000 ..=0x9FFF =>  self.vram[addr as usize - 0x8000], // Video Ram 8kb
            0xA000 ..=0xBFFF => { // Switchable RAM Bank
                panic!("FETCH_BYTE: Not implemented switchable ram bank");
            },
            0xC000 ..=0xDFFF => self.ram[addr as usize - 0xC000], // Internal Ram 8kb
            0xE000 ..=0xFDFF => self.ram[(addr - 0xE000) as usize % 0x2000], // Echo Internal Ram 7.5kb range
            0xFE00 ..=0xFE9F => {panic!("FETCH_BYTE: OAM not implemented");}, // Sprite Attrib Memory (OAM)
            0xFEA0 ..=0xFEFF => {0x0}, //Empty but unusuable for I/O
            0xFF00 ..=0xFF4B => { // I/O PORTS
                match addr {
                    0xFF01 => self.sb,
                    0xFF02 => self.sc,
                    0xFF04 => (self.div >> 8) as u8,
                    0xFF05 => self.tima,
                    0xFF06 => self.tma,
                    0xFF07 => self.tac,
                    0xFF0F => self.iflag,
                    0xFF24 => self.nr50,
                    0xFF25 => self.nr51,
                    0xFF26 => self.nr52,
                    0xFF40 => self.lcdc,
                    0xFF41 => self.stat,
                    0xFF42 => self.scy,
                    0xFF43 => self.scx,
                    0xFF44 => self.ly,
                    0xFF45 => self.lyc,
                    0xFF47 => self.bgp,
                    0xFF48 => self.obp0,
                    0xFF49 => self.obp1,
                    0xFF4A => self.wy,
                    0xFF4B => self.wx,
                    _ => {panic!("FETCH_BYTE: Not implemented MMU I/O PORTS {:04X}", addr)}
                }
            },
            0xFF4C ..=0xFF7C => {0x0}, //Empty but unusuable for I/O
            0xFF80 ..=0xFFFE => {self.hram[(addr - 0xFF80) as usize]}, // HRAM
            0xFFFF => {
                self.ie
            }
            _ => {
                panic!("FETCH_BYTE: Not implemented MMU unexpected area");
            }
        }
        
    }

    pub fn set_byte(&mut self, addr: u16, value: u8) {
       match addr {
            0x0000 ..= 0x3FFF => { // ROM BANK 0
                panic!("SET BYTE: Trying to write to ROM BANK 0");
            },
            0x4000 ..= 0x7FFF => { // Switchable ROM BANK
                panic!("SET BYTE: Trying to write to ROM BANK");
            },
            0x8000 ..=0x9FFF => self.vram[addr as usize - 0x8000] = value, // Video RAM
            0xA000 ..=0xBFFF => { // Switchable RAM Bank
                panic!("SET_BYTE: Not implemented switchable ram bank");
            },
            0xC000 ..=0xDFFF => self.ram[addr as usize - 0xC000] = value, // Internal Ram 8kb
            0xE000 ..=0xFDFF => self.ram[(addr - 0xE000) as usize % 0x2000] = value, // Echo Internal Ram 7.5kb range
            0xFE00 ..=0xFE9F =>  {panic!("SET_BYTE: OAM not implemented");},// Sprite Attrib Memory (OAM)
            0xFEA0 ..=0xFEFF => {}, //Empty but unusuable for I/O
            0xFF00 ..=0xFF4B => { // I/O PORTS
                match addr {
                    0xFF01 => self.sb = value,
                    0xFF02 => {
                        self.sc = value;
                        if value & 0x80 != 0 {
                            print!("{}", self.sb as char);
                            self.sc &= 0x7F; // Clean bit 7 (Transfer complete)
                        }
                    },
                    0xFF04 => {
                        // Writing DIV set it to 0
                        self.div = 0
                    },
                    0xFF05 => { self.tima = value },
                    0xFF06 => { self.tma = value },
                    0xFF07 => self.tac = value | 0xF8, // Bits 3-7 should be readed as 1
                    0xFF0F => self.iflag = value | 0xE0, // Bits 5-7 should be 1
                    // Only write on bit 7, bits 0-3 read only (bits 6-4 not used always 1):
                    0xFF24 => self.nr50 = value,
                    0xFF25 => self.nr51 = value,
                    0xFF26 => self.nr52 = (value & 0b1000_0000) | 0b0111_0000,
                    0xFF40 => {
                        self.lcdc = value;
                        if (value & 0x80) == 0 {
                            self.ly = 0; // LCD OFF -> restart counter LY
                        }
                    },
                    0xFF41 => self.stat = (self.stat & 0x0F) | (value & 0x78) | 0x80, // Only modify bits 6-3, bit 7 is fixed 1(not used)
                    0xFF42 => self.scy = value,
                    0xFF43 => self.scx = value,
                    0xFF44 => self.ly = 0, // Write LY means Restart counter
                    0xFF45 => self.lyc = value, 
                    0xFF47 => self.bgp = value,
                    0xFF48 => self.obp0 = value,
                    0xFF49 => self.obp1 = value,
                    0xFF4A => self.wy = value,
                    0xFF4B => self.wx = value,
                    _ => {panic!("SET_BYTE: Not implemented MMU I/O PORTS {:04X}", addr)}
                }
            },
            0xFF4C ..=0xFF7C => {}, //Empty but unusuable for I/O
            0xFF80 ..=0xFFFE => { self.hram[(addr - 0xFF80) as usize] = value },
            0xFFFF => {
                self.ie = value | 0xE0; // Bits 5-7 should be 1
             
            }
            _ => {
                panic!("SET_BYTE: Not implemented MMU unexpected area");
            }
        }
    }
}