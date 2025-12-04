use std::default;

use crate::memory::MMU;

pub struct PPU {
    mode: u8,
    dot: u16,
    pub framebuffer: [[u8; 160]; 144], // Index color 0..3

}

impl PPU {
    pub fn new() -> Self {
        PPU {
            mode: 2,
            dot: 0,
            framebuffer: [[0; 160]; 144],
        }
    }


    pub fn step(&mut self, mmu: &mut MMU, mcycles: u16) {
        let dots = (mcycles as u16) * 4;
        self.dot += dots;

        if self.dot > 456 {
            self.dot -= 456;
            mmu.ly = mmu.ly.wrapping_add(1);
            if mmu.ly >= 154 {
                mmu.ly = 0;
            }

        }

        self.update_mode_for_current_dot(mmu);
    }

    pub fn update_mode_for_current_dot(&mut self, mmu: &mut MMU) {

        ///////////////////////////////////
        // SET NEW STAT AND LY REGISTERS //
        ///////////////////////////////////
        
        // Save olf mode to detect chagnes
        let old_mode = self.mode;

        // Calculate actual mode nased on LY and dot values
        if mmu.ly >= 144 {
            self.mode = 1; // VBlank
        } else {    
            self.mode = match self.dot {
                0..=79 => 2, // OAM
                80..=252 => 3, // Draw Pixels
                253..456 => 0, // HBlank
                _ => self.mode,
            };
        }

        // Update STAT (ff41): mode + coincidence
        let mut stat = mmu.fetch_byte(0xFF41);
        
        // Get old bit 2: LYC == LY
        let old_coincidence = (stat & 0b0000_0100) != 0;
        // Bit 0-1 Cleaning and Set to mode
        stat &= !0b0000_0011; 
        stat |= self.mode & 0b0000_0011; 
        
        // Check LY == LYC
        let lyc = mmu.fetch_byte(0xFF45);
        let coincidence = mmu.ly as u8 == lyc;
        // Set new LY == LYC in bit 2
        if coincidence {
            stat |= 0b0000_0100; // Bit 2 = 1
        } else {
            stat &= !0b0000_0100; // Bit 2 = 0
        }
        // Write Stat and LY to memory
        mmu.set_byte(0xFF41, stat);
        // We can not do this directly: it resets ly called from memory bus: mmu.set_byte(0xFF44, mmu.ly as u8);
        // Instead we used mmu.ly to avoid bus reset

        /////////////////////////
        // Generate interrupts //
        /////////////////////////
        
        // VBlank Interrupt: we are at line 144 and dot is 0
        if mmu.ly == 144 && self.dot == 0 {
            // IF: 7,6,5    4       3     2    1   0
            //     ---    joypad Serial Timer LCD VBlank
            let if_reg = mmu.fetch_byte(0xFF0F); // Interrupt Flag
            mmu.set_byte(0xFF0F, if_reg | 0b0000_0001); // Set bit 1: VBlank Flag
        }

        let stat_int_mode_0 = (stat & 0b0000_1000) != 0; // Hblank mode
        let stat_int_mode_1 = (stat & 0b0001_0000) != 0; // VBlank mode
        let stat_int_mode_2 = (stat & 0b0010_0000) != 0; // OAM Mode
        let stat_int_lyc = (stat & 0b0100_0000) != 0; // LYC=LY interrupt enable

        let mode_changed = old_mode != self.mode; // 0-1-2-3 Mode has changed?
        let coincidence_changed = old_coincidence != coincidence; // LYC == LY has changed?

        let mut request_stat_interrupt = false;
        // If we are entering a new mode, compare first the flag requesting mode chagne
        if mode_changed {
            match self.mode {
                0 => { // HBlank
                    if stat_int_mode_0 {
                        request_stat_interrupt = true;
                    }
                }
                
                1 => { // VBlank
                    if stat_int_mode_1 {
                        request_stat_interrupt = true;
                    }
                }
                
                2 => { // OAM
                    if stat_int_mode_2 {
                        request_stat_interrupt = true;
                    }
                }
                
                _=> {}
            }
        }

        // Interrupt by coincidence LY == LYC
        if coincidence_changed && coincidence && stat_int_lyc {
            request_stat_interrupt = true;
        }

        if request_stat_interrupt {
            let if_reg = mmu.fetch_byte(0xFF0F);
            mmu.set_byte(0xFF0F, if_reg | 0b0000_0010); // bit 1 = LCD STAT
        }

        // Render
        // if mode_changed && self.mode == 0 && mmu.ly < 144 {
        //     self.render_scanline(mmu);
        // }


    }



   

}