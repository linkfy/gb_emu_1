use core::panic;
use crate::{input::JoypadState, rom::{ROM}};
use std::{time::{Duration, SystemTime, UNIX_EPOCH}};

#[derive(Clone, Copy, Debug)]
pub struct Mbc1State {
    ram_enable: bool,
    rom_bank_low5: u8, // 1..31 (0 rectified to 1)
    bank_high2: u8,
    mode: u8, // 0 = ROM banking, 1 = RAM banking
}
#[derive(Clone, Copy, Debug)]
pub struct Mbc2State {
    ram_enable: bool,
    rom_bank: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct Mbc3State {

    ram_enable: bool,
    rom_bank: u8,
    ram_or_rtc_sel: u8, // 0..0x7 => RAM BANK | 0x8..0xC => RTC Register 
    
    latch_prev: u8, // Detect latch 0->1 on 0x6000..=0x7FFF
    rtc_regs: [u8; 5], //08-0C => secs, mins, hours, day_low, day_high + flags
    rtc_latched: [u8; 5], // Snapshot of regs when latch
    last_host_unix: u64, // Timestamp to update time  
}

#[derive(Clone, Copy, Debug)]
pub struct Mbc5State {
    ram_enable: bool,
    rom_bank_low: u8, // 8 low bits
    rom_bank_high: u8, // 9th bit -> total: 512 Banks
    ram_bank: u8,
    has_rumble: bool,

}

pub struct RtcSnapshot {
    pub regs: [u8; 5],
    pub last_host_unix: u64,
}


impl Default for Mbc1State {
    fn default() -> Self {
        Self {
            ram_enable: false,
            rom_bank_low5: 1,
            bank_high2: 0,
            mode: 0,
        }
    }
}

impl Default for Mbc2State {
    fn default() -> Self {
        Self {
            ram_enable: false,
            rom_bank: 1,
        }
    }
}

impl Default for Mbc3State {
    fn default() -> Self {
        Self {
            ram_enable: false,
            rom_bank: 1,
            ram_or_rtc_sel: 0,
            latch_prev: 0,
            rtc_regs: [0; 5],
            rtc_latched: [0; 5],
            last_host_unix: an_hour_ago_unix_secs(),
        }
    }
}

impl Default for Mbc5State {
    fn default() -> Self {
        Self {
            ram_enable: false,
            rom_bank_low: 0,
            rom_bank_high: 0,
            ram_bank: 0,
            has_rumble: false,
        }
    }
}

enum RtcReg {
    Seconds = 0,
    Minutes = 1,
    Hours = 2,
    DayLow = 3,
    DayHigh = 4,
}

fn an_hour_ago_unix_secs() -> u64 {
    let now = SystemTime::now();
    let one_hour = Duration::from_secs(3600); // 60s * 60m

    now.checked_sub(one_hour)
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn now_unix_secs() -> u64 {
   SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn advance_rtc(state: &mut Mbc3State) {
    let now = now_unix_secs();
    if now <= state.last_host_unix {
        return;
    }

    let halt = (state.rtc_regs[RtcReg::DayHigh as usize] & 0x40) != 0;
    if halt {
        state.last_host_unix = now;
        return;
    }
    let mut delta = now - state.last_host_unix;
    state.last_host_unix = now;
    
    while delta > 0 {
        delta -= 1;

        // seconds
        state.rtc_regs[RtcReg::Seconds as usize] += 1;
        if state.rtc_regs[RtcReg::Seconds as usize] < 60 { continue ;}
        state.rtc_regs[RtcReg::Seconds as usize] = 0;

        // Minutes
        state.rtc_regs[RtcReg::Minutes as usize] += 1;
        if state.rtc_regs[RtcReg::Minutes as usize] < 60 { continue ;}
        state.rtc_regs[RtcReg::Minutes as usize] = 0;

        // Hours
         state.rtc_regs[RtcReg::Hours as usize] += 1;
        if state.rtc_regs[RtcReg::Hours as usize] < 24 { continue ;}
        state.rtc_regs[RtcReg::Hours as usize] = 0;

        // Days
        let day = ((state.rtc_regs[RtcReg::DayHigh as usize] as u16 & 0x01) << 8) | state.rtc_regs[RtcReg::DayLow as usize] as u16;
        let mut new_day = day + 1;
        // Total days in register: 9 bits = 511 | 0x1FF;
        if new_day > 511 {
            new_day &= 0x01FF;
            state.rtc_regs[RtcReg::DayHigh as usize] |= 0x80; // Carry
        }

        state.rtc_regs[RtcReg::DayLow as usize] = (new_day & 0xFF) as u8;
        state.rtc_regs[RtcReg::DayHigh as usize] = (state.rtc_regs[RtcReg::DayHigh as usize] & !0x01) | (((new_day >> 8) & 0x01) as u8);
    }


}

#[derive(Clone, Copy, Debug)]
pub enum Mbc {
    None,
    Mbc1(Mbc1State),
    Mbc2(Mbc2State),
    Mbc3(Mbc3State),
    Mbc5(Mbc5State),
    // Later: mbc5,6...
}

pub struct MMU<'a> {
    pub vram: [u8; 0x2000], // 8KB [8000-9FFF]
    pub ram: [u8; 0x2000], // 8KB [C000-DFFF]
    pub sram: [u8; 0x20000], // 128KB Sram (Max)
    pub oam: [u8; 0xA0],  // 0xFE00 -0xFE9F
    pub hram: [u8; 0x7F], // 0xFF80–0xFFFE
    pub joypad: u8, // 0xFF00
    pub sb: u8, // 0xFF01
    pub sc: u8, // 0xFF02
    pub div: u16, // 0xFF04
    pub tima: u8, // 0xFF05
    pub tma: u8, // 0xFF06
    pub tac: u8, // 0xFF07
    pub iflag: u8, // 0xFF0F
    pub audio_regs: [u8; 0x30], // 0xF10 .. 0xFF3F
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
    pub mbc: Mbc,
    rom: &'a ROM,
    pub is_sram_modified: bool,
}

impl<'a> MMU<'a> {
    pub fn new(rom: &'a ROM) -> Self {
        let mut mmu = MMU { 
            vram: [0; 0x2000],
            ram: [0; 0x2000],
            sram: [0; 0x20000], // Max 128kb
            oam: [0; 0xA0],
            hram: [0; 0x7F],
            joypad: 0xFF,
            sb: 0x0,
            sc: 0x0,
            div: 0x0,
            tima: 0x0,
            tma: 0x0,
            tac: 0x0,
            iflag: 0x0,
            audio_regs: [0; 0x30],
            lcdc: 0x91,
            stat: 0x80,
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
            mbc: Mbc::None,
            rom,
            is_sram_modified: false,
        }; 
        let cart_type = rom.data[0x0147];
        mmu.mbc = match cart_type {
            0x0 => Mbc::None,
            // TODO: Set different Mbc based on number
            0x1 | 0x2 | 0x3 => Mbc::Mbc1(Mbc1State::default()),
            0x5 | 0x6 => Mbc::Mbc2(Mbc2State::default()),
            0xF | 0x10 | 0x11 | 0x12 | 0x13 => Mbc::Mbc3(Mbc3State::default()),
            0x19 | 0x1A | 0x1B => Mbc::Mbc5(Mbc5State::default()),
            0x1C | 0x1D | 0x1E => {
                let mut state = Mbc5State::default();
                state.has_rumble = true;
                Mbc::Mbc5(state)
            },
            _ => {
                panic!("Cartdridge type not supported yet: {:#04X}", cart_type);
            }
        };
        // NR52 is in 0xFF26 -> index 0x26 - 0x10 = 0x16
        mmu.audio_regs[(0x26 - 0x10) as usize] = 0xF1;

        mmu
    }

    fn ram_bank_count(&self) -> usize {
        match self.rom.data[0x0149] {
            0x00 => 0, // No Ram
            0x01 => 1, // 2 KiB (We use same as 8KiB but less space filled)
            0x02 => 1, // 8 KiB
            0x03 => 4, // 32 KiB
            0x04 => 16, // 128 KiB
            0x05 => 8, // 64 KiB
            _ => 0,
        }
    }

    pub fn has_mbc3_rtc(&self) -> bool {
        matches!(self.mbc, Mbc::Mbc3(_))
    }

    pub fn rtc_snapshot(&self) -> Option<RtcSnapshot> {
        match &self.mbc {
            Mbc::Mbc3(state) => Some(RtcSnapshot { regs: (state.rtc_regs), last_host_unix: (state.last_host_unix) }),
            _=> None
        }
    }

    pub fn rtc_restore(&mut self, snap: RtcSnapshot) {
        match &mut self.mbc {
            Mbc::Mbc3(state) => {
                state.rtc_regs = snap.regs;
                state.last_host_unix = snap.last_host_unix;
            },
            _=> {}
        }
    }

    pub fn joypad_read(&self, state: &JoypadState) -> u8 {
        // Bits 7-6 should be readed as 1
        let mut r = self.joypad | 0b1100_1111;
        
        let select_buttons = ( r & 0b0010_0000 ) == 0; // Bit 5: 0 == selected
        let select_dpad = ( r & 0b0001_0000 ) == 0; // Bit 4: 0 == selected
        
        r |= 0b0000_1111; // Nothing clicked by default
        
        if select_buttons {
            if state.start      { r &= !0b0000_1000; }
            if state.select     { r &= !0b0000_0100; }
            if state.b          { r &= !0b0000_0010; }
            if state.a          { r &= !0b0000_0001; }
        }

        if select_dpad {
            if state.down       { r &= !0b0000_1000; }
            if state.up         { r &= !0b0000_0100; }
            if state.left       { r &= !0b0000_0010; }
            if state.right      { r &= !0b0000_0001; }
        }

        r
    }

    fn joypad_set_mode(&mut self, value: u8) {
        self.joypad = (self.joypad & 0b1100_1111) | (value & 0b0011_0000);
    }

    fn rom_total_banks(&self) -> u16 {
        match self.rom.data[0x148] {
            0x00 => 2,
            0x01 => 4,
            0x02 => 8,
            0x03 => 16,
            0x04 => 32,
            0x05 => 64,
            0x06 => 128,
            0x07 => 256,
            0x08 => 512,
            0x52 => 72,
            0x53 => 80,
            0x54 => 96,
            _=> unreachable!(),
        }
    }

    pub fn fetch_byte(&mut self, addr: u16) -> u8 {
        match addr {
             0x0000 ..= 0x3FFF => { // ROM BANK 0
                self.rom.data[addr as usize]
            },
            0x4000 ..= 0x7FFF => { // Switchable ROM BANK
                match self.mbc {
                    Mbc::None => {
                        self.rom.data[addr as usize] // By default get rom data at the moment // TODO 
                    },

                    Mbc::Mbc1(state) => {
                        //self.mbc_read(value);
                        //panic!("Not implemented ROM READ BANK MBC1");
                        if state.mode == 0 { // Rom banking mode: extends ROM bank number with
                                             // bank_high2 
                            let mut bank = state.rom_bank_low5 | (state.bank_high2 << 5);
                            if bank == 0 { bank = 1};
                            let total_banks = self.rom_total_banks();
                            let rom_index = ((bank as u16 % total_banks)as usize * 0x4000) as usize + (addr as usize- 0x4000);
                            self.rom.data[rom_index]
                        } else { // Rom banking uses only low 5 bits
                            let mut bank = state.rom_bank_low5;
                            if bank == 0 { bank = 1};
                            let rom_index = (bank as usize * 0x4000) as usize + (addr as usize- 0x4000);
                            self.rom.data[rom_index]
                        }

                    },
                    Mbc::Mbc2(state) => {
                        let mut bank = state.rom_bank;
                        if bank == 0 { bank = 1};
                        let total_banks = self.rom_total_banks();
                        let rom_index = ((bank as u16 % total_banks)as usize * 0x4000) as usize + (addr as usize- 0x4000); 
                        self.rom.data[rom_index]

                    },
                    Mbc::Mbc3(state) => {
                        let mut bank = state.rom_bank;
                        if bank == 0 { bank = 1};
                        let total_banks = self.rom_total_banks();
                        let rom_index = ((bank as u16 % total_banks)as usize * 0x4000) as usize + (addr as usize- 0x4000); 
                        self.rom.data[rom_index]
                    },
                    Mbc::Mbc5(state) => {
                        let bank = state.rom_bank_low as u16 | (((state.rom_bank_high & 0x01) as u16) << 8);
                        let total_banks = self.rom_total_banks();
                        let rom_index = ((bank as u16 % total_banks)as usize * 0x4000) as usize + (addr as usize- 0x4000); 
                        self.rom.data[rom_index]
                    },
                }
            },
            0x8000 ..=0x9FFF =>  self.vram[addr as usize - 0x8000], // Video Ram 8kb
            0xA000 ..=0xBFFF => { // Switchable RAM Bank
                //panic!("FETCH_BYTE: Not implemented switchable ram bank");
                let bank_count = self.ram_bank_count();
                match &mut self.mbc {
                    Mbc::None => {
                        return self.rom.data[addr as usize] // By default get rom data at the moment 
                    },
                    Mbc::Mbc1(state) => {
                        if state.ram_enable == false {
                            return 0xFF
                        }
                        if bank_count == 0 {
                            return 0xFF;
                        }

                        let addr_in_window: usize = (addr - 0xA000) as usize;
                        let selected_bank = if state.mode == 0 { // Ram bank fixed to 0
                            0
                        } else { // Select ram bank
                            (state.bank_high2 & 0b11) as usize
                        };
                        let ram_bank = selected_bank % bank_count;
                        let sram_index: usize = (ram_bank * 0x2000) + addr_in_window;
                        self.sram[sram_index]
                    },
                    Mbc::Mbc2(state) => {
                        if state.ram_enable == false {
                            return 0xFF
                        }
                        let read_addr = addr & 0x01FF; // Only 9 bits are used to read addresss
                        let addr_in_window: usize = read_addr as usize;
                        0xF0 | (self.sram[addr_in_window] & 0x0F)
                    },
                    Mbc::Mbc3(state) => {
                        if state.ram_enable == false {
                            return 0xFF
                        }
                        match state.ram_or_rtc_sel {
                            0x0..=0x7  => { // Select RAM Bank
                                if bank_count == 0 {
                                    return 0xFF;
                                }
                                let addr_in_window: usize = (addr - 0xA000) as usize;
                                let selected_bank: usize = (state.ram_or_rtc_sel & 0b111) as usize; // (0..7)
                                let ram_bank = selected_bank % bank_count;
                                let sram_index: usize = (ram_bank * 0x2000) + addr_in_window;
                                self.sram[sram_index] 
                            },
                            0x8..=0xC => { // Select RTC reg
                                //DEBUG RTC Pritns
                                // println!("RTC READ sel={:02X} h={} m={} s={}",
                                // state.ram_or_rtc_sel,
                                // state.rtc_regs[RtcReg::Hours as usize],
                                // state.rtc_regs[RtcReg::Minutes as usize],
                                // state.rtc_regs[RtcReg::Seconds as usize]);

                                // Select register value: TODO 
                                // This is a POC
                                advance_rtc(state);

                                match  state.ram_or_rtc_sel {
                                    0x08 => state.rtc_regs[RtcReg::Seconds as usize], // Seconds
                                    0x09 => state.rtc_regs[RtcReg::Minutes as usize], // Minutes
                                    0x0A => state.rtc_regs[RtcReg::Hours as usize], // Hours (0..23)
                                    0x0B => state.rtc_regs[RtcReg::DayLow as usize], //day low
                                    0x0C => state.rtc_regs[RtcReg::DayHigh as usize], // day high + flags
                                    _ => 0, 
                                }
                                //0
                            },
                            _=> unreachable!("MBC3 Should not have ram_or_rtc_sel register out of supported index")
                        }
                    },
                    Mbc::Mbc5(state) => {
                        if state.ram_enable == false {
                            return 0xFF
                        }

                        if bank_count == 0 {
                            return 0xFF;
                        }
                        
                        let addr_in_window: usize = (addr - 0xA000) as usize;
                        let selected_bank: usize = (state.ram_bank & 0x0F) as usize;
                        let ram_bank = selected_bank % bank_count;
                        let sram_index = (ram_bank * 0x2000) + addr_in_window;
                        
                        self.sram[sram_index]
                        
                    },
                }
            }
            0xC000 ..=0xDFFF => self.ram[addr as usize - 0xC000], // Internal Ram 8kb
            0xE000 ..=0xFDFF => self.ram[(addr - 0xE000) as usize % 0x2000], // Echo Internal Ram 7.5kb range
            0xFE00 ..=0xFE9F => {self.oam[(addr - 0xFE00) as usize]}, // Sprite Attrib Memory (OAM)
            0xFEA0 ..=0xFEFF => {0x0}, //Empty but unusuable for I/O
            0xFF00 ..=0xFF7F => { // I/O PORTS
                match addr {
                    0xFF00 => self.joypad,
                    0xFF01 => self.sb,
                    0xFF02 => self.sc,
                    0xFF03 => 0xFF, // Ignore, default value
                    0xFF04 => (self.div >> 8) as u8,
                    0xFF05 => self.tima,
                    0xFF06 => self.tma,
                    0xFF07 => self.tac,
                    0xFF08 ..= 0xFF0E => 0xFF, // Ignore, default value
                    0xFF0F => self.iflag,
                    0xFF10 ..= 0xFF3F => {
                        let idx = (addr - 0xFF10) as usize;
                        self.audio_regs[idx]
                    },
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
                    0xFF4C ..=0xFF7F => {0x0}, //Empty but unusuable for I/O
                    _ => {panic!("FETCH_BYTE: Not implemented MMU I/O PORTS {:04X}", addr)}
                }
            },
            
            0xFF80 ..=0xFFFE => {self.hram[(addr - 0xFF80) as usize]}, // HRAM
            0xFFFF => {
                self.ie
            }
            //_ => {                panic!("FETCH_BYTE: Not implemented MMU unexpected area");}
        }
        
    }

    fn mbc_write(&mut self, addr: u16, value: u8) {
         // MBC0
        let bank_count = self.ram_bank_count();
        match self.mbc {
            Mbc::None => { // MBC0
                // Ignore
            },
            Mbc::Mbc1(ref mut state) => {
                    match addr {
                    0x0000..=0x1FFF => { // MBC1 RAM Enable
                            state.ram_enable = (value & 0x0F) == 0x0A;
                    },
                    0x2000..=0x3FFF => { // Bank low 5 bits
                        state.rom_bank_low5 = value & 0b0001_1111;
                        if state.rom_bank_low5 == 0 {
                            state.rom_bank_low5 = 1;
                        }
                    },
                    0x4000..=0x5FFF => { // 2 Bit register bank high
                        state.bank_high2 = value & 0b0000_0011;
                    },
                    0x6000..=0x7FFF => { // Banking Mode (1 bit)
                        state.mode = value & 0b1;
                    },
                    0xA000 ..= 0xBFFF => {
                        if !state.ram_enable {return;}
                        if bank_count == 0 {return;}

                        let addr_in_window = (addr - 0xA000) as usize;
                        let selected_bank = if state.mode == 0 {
                            0
                        } else {
                            (state.bank_high2 & 0b11) as usize
                        };
                        let ram_bank = selected_bank % bank_count;
                        let sram_index = ram_bank * 0x2000 + addr_in_window;
                        self.sram[sram_index] = value;
                        self.is_sram_modified = true;
                    },
                    _ => {
                       panic!("MBC_WRITE: Mbc1 unmapped write area");
                    },
                }

            },
            Mbc::Mbc2(ref mut state) => {
                match addr {
                    0x0000 ..= 0x3FFF => {
                        if ((addr >> 8) & 0x1) == 1 { // ROM control (Disable RAM)
                            let mut rom_bank = value & 0xF;
                            if rom_bank == 0 { rom_bank = 1};
                            state.rom_bank = rom_bank;
                        } else { // RAM control
                            if (value & 0xF) == 0xA { // is $A written in lower 4 bits? then enable 
                                state.ram_enable = true;
                            } else {
                                state.ram_enable = false;
                            }
                            
                        }
                    },
                    0xA000..=0xBFFF => {
                        if !state.ram_enable { return;}

                        let write_addr = addr & 0x01FF;
                        self.sram[write_addr as usize] = value & 0x0F;
                        self.is_sram_modified = true;

                    }
                    _ => {
                       panic!("MBC_WRITE: Mbc2 unmapped write area");
                    },   
                }
            },
            Mbc::Mbc3(ref mut state) => {
                match addr {
                    0x0000..=0x1FFF => { // RAM and Timer Enable
                        state.ram_enable = (value & 0x0F) == 0x0A; // Enable read/write to ram and rtc registers 
                    },
                    0x2000..=0x3FFF => { //Set rom bank
                        state.rom_bank = value & 0x7F;
                        if state.rom_bank == 0 {
                            state.rom_bank = 1;
                        }
                    },
                    0x4000..=0x5FFF => { // Set ram_or_rtc_sel register
                        state.ram_or_rtc_sel = value;
                        match value {
                            0x0..=0x7  => { // Write RAM Bank
                                state.ram_or_rtc_sel = value;
                            },
                            0x8..=0xC => { // Write RTC reg
                                state.ram_or_rtc_sel = value;

                            },
                            _=> println!("MBC3 Should not set ram_or_rtc_sel register to unsuported indexes")
                        }
                    },
                    0x6000..=0x7FFF => { // Latch clock data TODO
                            // Do snapshot of rtc_regs to -> rtc_latched
                            let v = value & 0x01;
                            if state.latch_prev == 0 && v == 1 {
                                // Do snapshot rtc_regs -> rtc_latched
                                advance_rtc(state);
                                state.rtc_latched = state.rtc_regs;
                            }
                            state.latch_prev = v                        
                    }, 
                    0xA000 ..=0xBFFF => { // Write SRAM or one rtc register
                        if !state.ram_enable {return;}
                        match state.ram_or_rtc_sel {
                            0x0..=0x7  => { // Write RAM Bank
                                if bank_count == 0 {return;}
                                let addr_in_window: usize = (addr - 0xA000) as usize;
                                let selected_bank: usize = (state.ram_or_rtc_sel & 0b111) as usize; // (0..7)
                                let ram_bank = selected_bank % bank_count;
                                let sram_index: usize = (ram_bank * 0x2000) + addr_in_window;

                                self.sram[sram_index] = value;
                                self.is_sram_modified = true;
                            },
                            0x8..=0xC => { // Write RTC reg
                                advance_rtc(state);
                                
                                match  state.ram_or_rtc_sel {
                                    0x08 => state.rtc_regs[RtcReg::Seconds as usize] = value % 60, // Seconds
                                    0x09 => state.rtc_regs[RtcReg::Minutes as usize] = value % 60, // Minutes
                                    0x0A => state.rtc_regs[RtcReg::Hours as usize] = value % 24, // Hours (0..23)
                                    0x0B => state.rtc_regs[RtcReg::DayLow as usize] = value, //day low
                                    0x0C => { // day high + flags
                                        state.rtc_regs[RtcReg::DayHigh as usize] = (state.rtc_regs[RtcReg::DayHigh as usize]& !0xC1)  | (value & 0xC1)
                                    },
                                    _ => {}, 
                                }
                            },
                            _=> unreachable!("MBC3 Should not write ram_or_rtc_sel register out of supported index")
                        }
                    },
                    _ => {
                           panic!("MBC_WRITE: Mbc3 unmapped write area");
                    }, 
                }
            },
            Mbc::Mbc5(ref mut state) => {
                    match addr {
                    0x0000..=0x1FFF => { // MBC5 RAM Enable
                            state.ram_enable = (value & 0x0F) == 0x0A;
                    },
                    0x2000..=0x2FFF => { // Bank low
                        state.rom_bank_low = value;
                    },
                    0x3000..=0x3FFF => { // Bank high 9th bit
                        state.rom_bank_high = value & 0x01;
                    },
                    0x4000..=0x5FFF => { // 4 Bit register ram bank 
                        if state.has_rumble {
                            state.ram_bank = value & 0b0000_0111;
                        } else {
                            state.ram_bank = value & 0b0000_1111;
                        }
                        
                    },
                    0x6000..=0x7FFF => { // ??
                        // Unused for MBC5
                    },
                    0xA000 ..= 0xBFFF => {
                        if !state.ram_enable {return;}
                        if bank_count == 0 {return;}
                        
                            let addr_in_window = (addr - 0xA000) as usize;
                            let selected_bank = (state.ram_bank & 0x0F) as usize;
                            let ram_bank = selected_bank % bank_count;
                            let sram_index = ram_bank * 0x2000 + addr_in_window;
                            
                            self.sram[sram_index] = value;
                            self.is_sram_modified = true;
                    },
                    _ => {
                       panic!("MBC_WRITE: Mbc5 unmapped write area");
                    },
                }

            },
            // _=> {
            //     let cart_type = self.rom.data[0x0147];
            //     panic!("MBC_WRITE: Unsuported cart type {:#04X} for write {:04X}", cart_type, addr);
            // }
        }
    }

    pub fn set_byte(&mut self, addr: u16, value: u8) {
       match addr {
            0x0000 ..= 0x3FFF => { // MBC Control Registers (Write-Only)
               self.mbc_write(addr, value);
            },
            0x4000 ..= 0x7FFF => { // MBC Control Registers (Write-Only)
               self.mbc_write(addr, value);
            },
            0x8000 ..=0x9FFF => self.vram[addr as usize - 0x8000] = value, // Video RAM
            0xA000 ..=0xBFFF => { // Switchable RAM Bank
                self.mbc_write(addr, value); 
                //panic!("SET_BYTE: Not implemented switchable ram bank");
            },
            0xC000 ..=0xDFFF => self.ram[addr as usize - 0xC000] = value, // Internal Ram 8kb
            0xE000 ..=0xFDFF => self.ram[(addr - 0xE000) as usize % 0x2000] = value, // Echo Internal Ram 7.5kb range
            0xFE00 ..=0xFE9F =>  {self.oam[(addr - 0xFE00) as usize] = value},// Sprite Attrib Memory (OAM)
            0xFEA0 ..=0xFEFF => {}, //Empty but unusuable for I/O
            0xFF00 ..=0xFF7F => { // I/O PORTS
                match addr {
                    0xFF00 => self.joypad_set_mode(value),
                    0xFF01 => self.sb = value,
                    0xFF02 => {
                        self.sc = value;
                        if value & 0x80 != 0 {
                            print!("{}", self.sb as char);
                            self.sc &= 0x7F; // Clean bit 7 (Transfer complete)
                        }
                    },
                    0xFF03 => {}, // Ignore, unusuable
                    0xFF04 => {
                        // Writing DIV set it to 0
                        self.div = 0
                    },
                    0xFF05 => { self.tima = value },
                    0xFF06 => { self.tma = value },
                    0xFF07 => self.tac = value | 0xF8, // Bits 3-7 should be readed as 1
                    0xFF08 ..= 0xFF0E => {}, // Ignore, unusuable
                    0xFF0F => self.iflag = value | 0xE0, // Bits 5-7 should be 1
                    // Only write on bit 7, bits 0-3 read only (bits 6-4 not used always 1):
                    0xFF10 ..= 0xFF3F => {
                        let idx = (addr - 0xFF10) as usize;
                        if addr == 0xFF26 {// NR52 
                            // Only bit 7 is writable, bits 4-6 always readed as 1
                            self.audio_regs[idx] = (value & 0x80) | 0x70;
                        } else {
                            self.audio_regs[idx] = value
                        }
                    },
                    0xFF40 => {
                        self.lcdc = value;
                        if (value & 0x80) == 0 {
                            self.ly = 0; // LCD OFF -> restart counter LY
                        }
                    },
                    0xFF41 =>  self.stat = (self.stat & 0x07) | (value & 0x78) | 0x80, // Only modify bits 6-3, bit 7 is fixed 1(not used)
                    0xFF42 => self.scy = value,
                    0xFF43 => self.scx = value,
                    0xFF44 => self.ly = 0, // Write LY means Restart counter
                    0xFF45 => self.lyc = value, 
                    0xFF46 => {
                        // For example: C0 means: start at C000
                        let source_start = (value as u16) << 8;
                        // Then copy from 00 to 9F: example C000 to C09F
                        for offset in 0..=0x9F {
                            let src_addr = source_start + offset;
                            let byte_to_copy = self.fetch_byte(src_addr);
                            self.set_byte(0xFE00 + offset as u16, byte_to_copy);
                        }
                    }
                    0xFF47 => self.bgp = value,
                    0xFF48 => self.obp0 = value,
                    0xFF49 => self.obp1 = value,
                    0xFF4A => self.wy = value,
                    0xFF4B => self.wx = value,
                    0xFF4C ..=0xFF7F => {}, //Empty but unusuable for I/O
                    _ => {panic!("SET_BYTE: Not implemented MMU I/O PORTS {:04X}", addr)}
                }
            },
            
            0xFF80 ..=0xFFFE => { self.hram[(addr - 0xFF80) as usize] = value },
            0xFFFF => {
                self.ie = value | 0xE0; // Bits 5-7 should be 1
             
            }
            //_ => { panic!("SET_BYTE: Not implemented MMU unexpected area {:04X}", addr);}
        }
    }

    pub fn get_vram(&self) -> &[u8; 0x2000] {
        &self.vram
    } 
}
