use crate::memory::MMU;

pub struct PPU {
    mode: u8,
    dot: u16,
    pub framebuffer: [[u8; 160]; 144], // Index color 0..3
    bgwin_color_id_line: [u8; 160], // 0 .. 3 priority OBJ/BG
    win_line_counter: u8,
    frame_ready: bool,
}

impl PPU {
    pub fn new() -> Self {
        PPU {
            mode: 2,
            dot: 0,
            framebuffer: [[0; 160]; 144],
            bgwin_color_id_line: [0; 160],
            win_line_counter: 0,
            frame_ready: false,
        }
    }

    pub fn take_frame_ready(&mut self) -> bool {
        let ready = self.frame_ready;
        self.frame_ready = false;
        ready
    }
    // Recalculate STAT register from actual mode and LY/LYC
    // Return (old_coincidence, new_coincidence)
    fn write_stat_from_mode_and_ly(&self, mmu: &mut MMU) -> (bool, bool) {
        // Update stat before return
            let prev_stat = mmu.stat;
            // Bit 2 from Stat before update
            let old_coincidence = (prev_stat & 0b0000_0100) != 0;
            let coincidence = mmu.ly == mmu.lyc;
            let stat_high = prev_stat & 0b0111_1000; // Bits 3-6 maintained by cpu
            let stat_low = (self.mode & 0b0000_0011) | if coincidence { 0b0000_0100} else {0};
            mmu.stat = stat_high | stat_low | 0b1000_0000; // Bit 7 always 1

            (old_coincidence, coincidence)
    }

    pub fn step(&mut self, mmu: &mut MMU, mcycles: u16) {
        // LCD is off? PPU Frozen
        if (mmu.lcdc & 0x80) == 0 {
            //println!("LCD is off");
            self.dot = 0;
            self.mode = 0; // OAM - Initial mode when LCD ON
            self.win_line_counter = 0;
            mmu.ly = 0;
            let _ = self.write_stat_from_mode_and_ly(mmu);

            return;
        }

        let dots = (mcycles as u16) * 4;
        self.dot += dots;

        if self.dot >= 456 {
            self.dot -= 456;
            mmu.ly = mmu.ly.wrapping_add(1);
            if mmu.ly >= 154 {
                mmu.ly = 0;
                self.win_line_counter = 0;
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
                80..=251 => 3, // Draw Pixels
                252..=455 => 0, // HBlank
                _ => self.mode,
            };
        }

        // Update STAT (ff41): mode + coincidence        
        let (old_coincidence, coincidence) = self.write_stat_from_mode_and_ly(mmu);

        /////////////////////////
        // Generate interrupts //
        /////////////////////////
        let mode_changed = old_mode != self.mode; // 0-1-2-3 Mode has changed?

        // VBlank Interrupt: we are at line 144 and dot is 0
        //if mmu.ly == 144 && self.dot == 0 {
        if mode_changed && self.mode == 1 {
            // IF: 7,6,5    4       3     2    1   0
            //     ---    joypad Serial Timer LCD VBlank
            let if_reg = mmu.fetch_byte(0xFF0F); // Interrupt Flag
            //mmu.set_byte(0xFF0F, if_reg | 0b0000_0001); // Set bit 1: VBlank Flag
            mmu.iflag =if_reg | 0b0000_0001;
            self.frame_ready = true;
        }
        let stat = mmu.stat;
        
        
        let stat_int_mode_0 = (stat & 0b0000_1000) != 0; // Hblank mode
        let stat_int_mode_1 = (stat & 0b0001_0000) != 0; // VBlank mode
        let stat_int_mode_2 = (stat & 0b0010_0000) != 0; // OAM Mode
        let stat_int_lyc = (stat & 0b0100_0000) != 0; // LYC=LY interrupt enable

        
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
            //mmu.set_byte(0xFF0F, if_reg | 0b0000_0010); // bit 1 = LCD STAT
            mmu.iflag = if_reg | 0b0000_0010;
        }

        // Render
        if mode_changed && self.mode == 0 && mmu.ly < 144 {
             self.render_bg_line(mmu);
             self.render_window_line(mmu);
             self.render_sprites_line(mmu);
             //self.dump_buffer();
        }


    }

    
    fn render_bg_line(&mut self, mmu: &mut MMU) {
        // Is LCD off? do not draw
        if (mmu.lcdc & 0x80) == 0 {
            self.win_line_counter = 0;
            return;
        }
        let ly = mmu.ly;
        if ly >= 144 {
            return; // Only visible lines
        }
        // BG deactivated? Fill line with color 0
        if(mmu.lcdc & 0x01) == 0 {
            for x in 0..160 {
                self.bgwin_color_id_line[x] = 0;
                self.framebuffer[ly as usize][x] = 0;
            }
            return;
        }

        // Select BG tile map
        let bg_tilemap_base: u16 = if(mmu.lcdc & 0x08) == 0 {
            0x9800
        } else {
            0x9C00
        };

        // Scroll 
        let scx = mmu.scx as u16;
        let scy = mmu.scy as u16;
        // Coord Y
        let bg_y = (ly as u16).wrapping_add(scy) & 0xFF; //0-255 
        for screen_x in 0..160u16 {
            let bg_x = screen_x.wrapping_add(scx) & 0xFF; // 0-255

            // Tiles are 8x8
            let tile_x = bg_x / 8;
            let tile_y = bg_y / 8;

            let tilemap_addr = bg_tilemap_base + tile_y * 32 + tile_x;
            let tile_index = mmu.fetch_byte(tilemap_addr);
            let tile_addr = if(mmu.lcdc & 0x10) != 0 {
                0x8000 + (tile_index as u16) * 16
            } else {
                let tile_index_signed = tile_index as i8 as i32;
                let addr = 0x9000i32 + tile_index_signed * 16;
                addr as u16
            };

            // Line inside tile 0..7
            let line_in_tile = (bg_y % 8) * 2;
            let low = mmu.fetch_byte(tile_addr + line_in_tile);
            let high: u8 = mmu.fetch_byte(tile_addr + line_in_tile + 1);

            // Bit inside byte (7..0)
            let bit = 7 - (bg_x % 8);
            let lo = (low >> bit) & 1;
            let hi = (high >> bit) & 1;
            let color_id = (hi<<1) | lo; // 0..3
            // Apply palette BGP (2 bits per color);
            let shade = (mmu.bgp >> (color_id * 2)) & 0b11;
            self.bgwin_color_id_line[screen_x as usize] = color_id;
            self.framebuffer[ly as usize][screen_x as usize] = shade;

            
        }
    }

    fn render_window_line(&mut self, mmu: &mut MMU) {
        // LCD Off: no draw
        if(mmu.lcdc & 0x80) == 0{
            self.win_line_counter = 0;
            return;
        }

        let ly = mmu.ly;
        if ly >= 144 {
            return;
        }

        if (mmu.lcdc & 0x20) == 0 {
            return;
        }

        // In DMG: if BG/WIN is disabled (bit 0) widnows is disabled too
        if (mmu.lcdc & 0x01) == 0 {
            return;
        }

        let wx = mmu.wx as i16;
        let wy: i16 = mmu.wy as i16;
        let ly_i = ly;

        if ly_i < wy as u8 {
            return;
        }

        let win_left = wx - 7;

        let mut window_drew_any_pixel = false;
        let win_y = self.win_line_counter as u16;//(ly_i - wy as u8) as u16;

        // Tilemap selection: bit 6
        let win_tilemap_base: u16 = if (mmu.lcdc & 0x40) == 0 {
            0x9800
        } else {
            0x9C00
        };


        for screen_x in 0..160i16 {
            if screen_x < win_left {
                continue;
            }

            // x coord inside window
            let win_x = (screen_x - win_left) as u16;

            let tile_x = win_x / 8; // 0..31
            let tile_y = win_y / 8; // 0..31
            let tilemap_addr = win_tilemap_base + tile_y * 32 + tile_x;

            let tile_index = mmu.fetch_byte(tilemap_addr);

            let tile_addr = if(mmu.lcdc & 0x10) != 0 {
                0x8000 + (tile_index as u16) * 16
            } else {
                let tile_index_signed = tile_index as i8 as i32;
                let addr = 0x9000i32 + tile_index_signed * 16;
                addr as u16
            };

            // Line inside tile 0..7
            let line_in_tile = (win_y % 8) * 2;
            let low = mmu.fetch_byte(tile_addr + line_in_tile);
            let high: u8 = mmu.fetch_byte(tile_addr + line_in_tile + 1);

            // Bit inside byte (7..0)
            let bit = 7 - (win_x % 8);
            let lo = (low >> bit) & 1;
            let hi = (high >> bit) & 1;
            let color_id = (hi<<1) | lo; // 0..3
            // Apply palette BGP (2 bits per color);
            let shade = (mmu.bgp >> (color_id * 2)) & 0b11;
            self.bgwin_color_id_line[screen_x as usize] = color_id;
            self.framebuffer[ly as usize][screen_x as usize] = shade;
            window_drew_any_pixel = true;

        }

        if window_drew_any_pixel {
            self.win_line_counter = self.win_line_counter.wrapping_add(1);
        }

    }


    fn render_sprites_line(&mut self, mmu: &mut MMU) {
        if(mmu.lcdc & 0b0000_0010) == 0 { // Bit 1 = obj enable
            return; // Sprites disabled
        }
        let ly = mmu.ly as i16;
        if ly < 0 || ly >= 144 {
            return;
        }
        // Total = 40 entries
        let obj_height = if (mmu.lcdc & 0b0000_0100) == 0 {8} else {16};  // bit 2 = obj size

        // Hwardware limit 10 sprites per line
        //let mut sprites_on_line = 0;

        let mut line_sprites: Vec<(i16, u16)> = Vec::new(); // (x, oam_index)
        
        // Selection priority:
        // Order sprites based on X bigger to X Minor
        // Minor X should be rendered the last to appear upfront
        // If same X, Bigger OAM position first
        for i in 0..40 {  
            let base = 0xFE00 + i * 4;
            let y = mmu.fetch_byte(base) as i16 - 16;
            let x = mmu.fetch_byte(base + 1) as i16 - 8;
            // Is line LY touching sprite?
            if ly < y || ly >= y + obj_height {
                continue;
            }
            line_sprites.push((x, i));
            if line_sprites.len() >= 10 {
                break; // Only 10 sprites per line OAM
            }

        }

        line_sprites.sort_by(|(xa, ia),(xb,ib)| {
            // Bigger X goes first, if tie (same), OAM bigger first
            // xb.cmp(xa) Order descendent (Bigger X first)
            // xb > xa greater? then put xb before xa
            xb.cmp(xa).then_with(|| ib.cmp(ia)) // Then if xa >= xb, order by ib > ia, greater OAM first
        });

        // Render line:
        for (_x, i) in line_sprites {
            let base = 0xFE00 + i * 4;
            let y = mmu.fetch_byte(base) as i16 - 16;
            let x = mmu.fetch_byte(base + 1) as i16 - 8;
            let mut tile_index = mmu.fetch_byte(base + 2);
            let attr = mmu.fetch_byte(base + 3);

            // sprites_on_line += 1;
            // if sprites_on_line > 10 {
            //     break;
            // }

            // Calculate line inside sprite
            let mut line_in_sprite = ly - y; // 0..obj_height -1 
            let yflip = (attr & 0b0100_0000) != 0;
            if yflip {
                line_in_sprite = (obj_height -1) - line_in_sprite;
            }

            // If sprite is 8x16 index ignore bit 0,
            // use bottom tile for lines 8..15
            if obj_height == 16 {
                tile_index &= 0xFE;
                if line_in_sprite >= 8 {
                    tile_index += 1;
                    line_in_sprite -=8;
                }
            }
            // Base addres of tile in VRAM 0x8000 for OBJ
            let tile_addr = 0x8000u16 + (tile_index as u16) * 16;
            let line_addr = tile_addr + (line_in_sprite as u16) * 2;

            let low = mmu.fetch_byte(line_addr);
            let high = mmu.fetch_byte(line_addr + 1);

            // X flip (bit 5)
            let xflip = (attr & 0b0010_0000) != 0;

            // Select palette
            let palette = if(attr & 0b0001_0000) == 0 {
                mmu.obp0
            } else {
                mmu.obp1
            };

            for px in 0..8 {
                let screen_x = x + px;

                if screen_x < 0 || screen_x >= 160 {
                    continue;
                }
                 // Is object behind bg?
                let obj_behind_bg = (attr & 0b1000_0000) != 0; // Priority bit
                if obj_behind_bg && self.bgwin_color_id_line[screen_x as usize] != 0 { // 0 = Transparent
                    continue;
                }
            

                let bit_index = if xflip {px} else {7 - px};
                let lo = (low >> bit_index) & 1;
                let hi = (high >> bit_index) & 1;
                let color_id = (hi << 1) | lo;
                // Transparent
                if color_id == 0 {
                    continue;
                }
                // Apply palette of OBJ (2 bits per color)
                let shade = (palette >> (color_id * 2)) & 0b11;
                //TODO priority OBJ vs BG (bit 7 of attr)
                self.framebuffer[ly as usize][screen_x as usize] = shade;
            }

        }

    }
    #[allow(unused)]
    fn dump_buffer(&self) {
        println!("------FRAMEBFFER-----");
        for y in 0..144usize {
            for x in 0..160usize {
                let shade = self.framebuffer[y][x];

                let ch = match shade {
                    0 => ' ', // White
                    1 => '.',
                    2 => '*',
                    _=> '#', // Black
                };
                print!("{ch}");
            }
            println!();
        }
        println!("--------------");
    }


}
