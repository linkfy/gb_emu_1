//http://marc.rawer.de/Gameboy/Docs/GBCPUman.pdf
// gameboyprogrammingmanual.pdf

mod cpu;
mod memory;
mod rom;
mod instructions;
mod ppu;
mod apu;
mod input;

use core::time;
use std::cmp::min;
use std::{fs, env, path::PathBuf, process};
use std::io::{self, Read};
use std::path::{Path};
use std::time::{Duration, Instant};
use std::{sync::atomic::Ordering};
use cpal::Sample;
use cpal::traits::StreamTrait;
use cpal::{SampleRate, traits::{DeviceTrait, HostTrait}};

use cpu::CPU;
use memory::{MMU, RtcSnapshot};
use rom::ROM;
use ppu::PPU;
use apu::APU;
use apu::AudioControl;
use minifb::{Key, Window, WindowOptions, Scale};
use input::{JoypadState, Button};

fn main() -> Result<(), Box<dyn std::error::Error>>{

    const GB_FPS: f64 = 59.7275;
    let frame_time = Duration::from_nanos((1_000_000_000.0 / GB_FPS) as u64); // ~16.742 ms
    
    const KB_32: usize = 32 * 1024;
    const WIDTH: usize = 160;
    const HEIGHT: usize = 144;

    const TILE_SIZE: usize = 8;
    const TILE_COLS: usize = 16;
    const TILE_ROWS: usize = 24;
    const TILE_WIN_WIDTH: usize = TILE_COLS * TILE_SIZE; // 128
    const TILE_WIN_HEIGHT: usize = TILE_ROWS * TILE_SIZE; // 192

    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/01-special.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/02-interrupts.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/03-op sp,hl.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/04-op r,imm.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/05-op rp.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/06-ld r,r.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/07-jr,jp,call,ret,rst.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/08-misc instrs.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/09-op r,r.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/10-bit ops.gb");
    //let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/11-op a,(hl).gb");
    
    
    //let rom_path =  Path::new("./blargg_test_roms/ppu/dmg-acid2.gb");
    //let rom_path =  Path::new("./blargg_test_roms/ppu/lcdon_timing-GS.gb");
    //let rom_path =  Path::new("./blargg_test_roms/ppu/lcdon_write_timing-GS.gb");
    //let rom_path =  Path::new("./blargg_test_roms/ppu/vblank_stat_intr-GS.gb");
    //let rom_path =  Path::new("./blargg_test_roms/ppu/stat_lyc_onoff.gb");
    //let rom_path =  Path::new("./blargg_test_roms/ppu/stat_irq_blocking-GS.gb");
    //let rom_path =  Path::new("./blargg_test_roms/ppu/intr_1_2_timing-GS.gb");
    //let rom_path =  Path::new("./blargg_test_roms/ppu/intr_2_oam_ok_timing-GS.gb");
    //let rom_path =  Path::new("./blargg_test_roms/ppu/intr_2_mode0_timing-GS.gb");
    //let rom_path =  Path::new("./blargg_test_roms/ppu/intr_2_mode0_timing_sprites-GS.gb");
    //let rom_path =  Path::new("./blargg_test_roms/ppu/intr_2_mode3_timing-GS.gb");
    //let rom_path =  Path::new("./blargg_test_roms/ppu/hblank_ly_scx_timing-GS.gb");

    // let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/mm.gb");
    // let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/mbc1-sp.gb");
    // let rom_path =  Path::new("./blargg_test_roms/instr_timing/instr_timing.gb");
    
    // let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/mbc1-zd.gb");
    // let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/mbc1-pkr.gb");
    // let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/02-interrupts.gb");
    // let rom_path =  Path::new("./blargg_test_roms/ppu/dmg-acid2.gb");
    // let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/dr.gb");
    // let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/tt.gb");
    
    // let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/mbc1-pkg.gb");
    // let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/mbc3-pkr.gb");
    // let rom_path =  Path::new("./blargg_test_roms/cpu_instrs/individual/mbc3-pkgl.gb");

    let rom_path = get_valid_rom_path_arg();
    
    let mut joypad = JoypadState::default();
    let rom: ROM = ROM::open(rom_path.as_path())?;
    let mut mmu: MMU = MMU::new(&rom);
    let mut cpu = CPU::new();
    let mut ppu = PPU::new();

    let audio_ctrl = AudioControl::new();
    let (audio_stream, _sr) = start_audio_stream(audio_ctrl.clone());
    let _keep_alive = audio_stream;
    let mut apu = APU::new(audio_ctrl);


    // Load Game Data
    let sav_path = rom_path.with_extension("sav"); 
    if sav_path.exists() {
        let data = fs::read(&sav_path)?;
        let sram_len = mmu.sram.len();
        let len = sram_len.min(data.len());
        mmu.sram[..len].copy_from_slice(&data[..len]);

        if mmu.has_mbc3_rtc() && data.len() >= sram_len + 13{
            
            let tail = &data[len..len+13];
            let mut regs = [0u8; 5];
            regs.copy_from_slice(&tail[..5]);

            let mut timestamp_bytes = [0u8; 8];
            timestamp_bytes.copy_from_slice(&tail[5..13]);
            let last_host_unix = u64::from_le_bytes(timestamp_bytes);

            let snap = RtcSnapshot { regs, last_host_unix };
            mmu.rtc_restore(snap);
        
        }
        
    }

    
    // let mut tile_window = Window::new(
    //     "Test - ESC to exit",
    //     TILE_WIN_WIDTH,
    //     TILE_WIN_HEIGHT,
    //     WindowOptions::default(),
    // )
    // .unwrap_or_else(|e| {
    //     panic!("{}", e);
    // });

    let mut window = Window::new(
        "Test - ESC to exit",
        WIDTH,
        HEIGHT,
        WindowOptions {
            scale: Scale::X4,
            scale_mode: minifb::ScaleMode::Stretch,
            ..WindowOptions::default()
        },
    )
    .unwrap_or_else(|e| {
        panic!("{}", e);
    });
    
    let mut screen_buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];
    let mut tiles_buffer: Vec<u32> = vec![0; TILE_WIN_WIDTH * TILE_WIN_HEIGHT];    
    while window.is_open() && !window.is_key_down(Key::Escape) {
        let frame_start = Instant::now();

        joypad.set(Button::Right, window.is_key_down(Key::Right));
        joypad.set(Button::Left, window.is_key_down(Key::Left));
        joypad.set(Button::Up, window.is_key_down(Key::Up));
        joypad.set(Button::Down, window.is_key_down(Key::Down));

        joypad.set(Button::A, window.is_key_down(Key::A));
        joypad.set(Button::B, window.is_key_down(Key::B));
        joypad.set(Button::Start, window.is_key_down(Key::Enter));
        joypad.set(Button::Select, window.is_key_down(Key::RightShift));

        
        let mut frame_cycles: u32 = 0;
        while frame_cycles < 70_224 {
            let old_low = mmu.joypad & 0x0F;
            let jp = mmu.joypad_read(&joypad);
            let new_low = jp & 0x0F;
            // force bits 7-6 to 1, Keep bits 5-4, update bits 3-2-1-0
            mmu.joypad = 0b1100_0000 | (mmu.joypad & 0b0011_0000) | new_low;
             
            if (old_low & !new_low) != 0 {mmu.iflag |= 0x10;}

            let cycles = cpu.step(&mut mmu, false);
            ppu.step(&mut mmu, cycles);
            apu.step(&mut mmu, cycles);
            frame_cycles += cycles as u32 * 4;    
        }
        blit_ppu_to_screen(&ppu, &mut screen_buffer, WIDTH, HEIGHT);
        window
            .update_with_buffer(&screen_buffer, WIDTH, HEIGHT)
            .unwrap();
        blit_tiles_from_vram(&mmu, &mut tiles_buffer, TILE_WIN_WIDTH, TILE_WIN_HEIGHT);
        // tile_window
        //     .update_with_buffer(&tiles_buffer, TILE_WIN_WIDTH, TILE_WIN_HEIGHT)
        //     .unwrap();

        let elapsed = frame_start.elapsed();
        if !window.is_key_down(Key::Space) {

            if elapsed < frame_time {
               std::thread::sleep(frame_time - elapsed);
               //elapsed = frame_start.elapsed();
            } 
        }
        // Save Game Data
        if mmu.is_sram_modified {
            //println!("Saving");
            
            let mut save_data = mmu.sram.to_vec();
            if (mmu.has_mbc3_rtc()) {
                if let Some(rtc_snapshot) = mmu.rtc_snapshot() {
                    let mut buf = Vec::with_capacity(13); // 5 bytes regs + 8 bytes timestamp
                    buf.extend_from_slice(&rtc_snapshot.regs);
                    buf.extend_from_slice(&rtc_snapshot.last_host_unix.to_le_bytes());
                    save_data.append(&mut buf);
                    
                }
            }
            fs::write(&sav_path, &save_data)?;
            mmu.is_sram_modified = false;
        }
        
    };
    Ok(())

}


fn get_valid_rom_path_arg() -> PathBuf {
     let rom_path = match env::args().nth(1) {
        Some(p) => PathBuf::from(p),
        None => {
            eprintln!("Use: gb_emu <path.gb|.gbc>");
            process::exit(1);
        }
    };

    if !rom_path.exists() {
        eprintln!("ROM not found: {}", rom_path.display());
        process::exit(1);
    }

    let ext = rom_path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());

    if !matches!(ext.as_deref(), Some("gb" | "gbc")) {
        eprintln!(
            "Invalid extension: {:?}. Please use .gb or .gbc",
            rom_path.extension()
        );
        process::exit(1);
    }

    rom_path
}


fn blit_ppu_to_screen(ppu: &PPU, buffer: &mut [u32], width: usize, height: usize) {
    fn shade_to_color(shade: u8) -> u32 {
        match shade {
            0 => 0xFFFFFFFF, // White
            1 => 0xFFAAAAAA, // Grey-light
            2 => 0xFF555555, // Grey-black
            _ => 0xFF000000, // Black
        }
    }

    for y in 0..height {
        for x in 0..width {
            let shade = ppu.framebuffer[y][x];
            let color = shade_to_color(shade);
            let idx = y * width + x;
            buffer[idx] = color;
        }
    }

}


fn blit_tiles_from_vram(mmu: &MMU, buffer: &mut [u32], width: usize, height: usize) {
    fn shade_to_color(shade: u8) -> u32 {
        match shade {
            0 => 0xFFFFFFFF, // White
            1 => 0xFFAAAAAA, // Grey-light
            2 => 0xFF555555, // Grey-black
            _ => 0xFF000000, // Black
        }
    }

    // Clear buffer
    for px in buffer.iter_mut() {
        *px = shade_to_color(0);
    }

    const TILE_SIZE: usize = 8;
    const TILE_COLS: usize = 16;
    const BYTES_PER_TILE: usize = 16;

    let vram = mmu.get_vram();

    // In 8KB are 8192 / 16 = 512 tiles, but normally 384 used
    let max_tiles = vram.len() / BYTES_PER_TILE;
    let num_tiles = max_tiles.min((width / TILE_SIZE) * (height/TILE_SIZE));

    for tile_index in 0..num_tiles {
        let tile_x = tile_index % TILE_COLS;
        let tile_y = tile_index / TILE_COLS;

        let base_screen_x = tile_x * TILE_SIZE;
        let base_screen_y = tile_y * TILE_SIZE;

        let tile_addr = tile_index * BYTES_PER_TILE;

        for row in 0..8 {
            let lo = vram[tile_addr + row * 2];
            let hi = vram[tile_addr + row * 2 + 1];

            for col in 0..8 {
                let bit = 7 - col;
                let lo_bit = (lo >> bit) & 1;
                let hi_bit = (hi >> bit) & 1;
                let color_id = (hi_bit << 1) | lo_bit; // 0..3

                let x = base_screen_x + col;
                let y = base_screen_y + row;
                if x < width && y < height {
                    let idx = y * width + x;
                    buffer[idx] = shade_to_color(color_id);
                }
            }
        }
    }


}


pub fn start_audio_stream(ctrl: AudioControl) -> (cpal::Stream , u32) {
    // TODO: Apply nr51 panning on all channels
    let host = cpal::default_host();
    let device = host.default_output_device().expect("No output device");

    let supported = device.default_output_config().expect("No default output config");
    let sample_rate = supported.sample_rate();
    let channels = supported.channels() as usize;
    let mut ch3_last_trigger_seq = ctrl.ch3_trigger_seq.load(Ordering::Relaxed);

    // local status of oscillator (not shared)
    let mut phase1: f32 = 0.0;
    let mut phase2: f32 = 0.0;
    let mut phase3: f32 = 0.0;


    let mut lfsr4: u16 = 0x7FFF;
    let mut timer4_t: f32 = 0.0;
    let mut ch4_last_trigger_seq = ctrl.ch4_trigger_seq.load(Ordering::Relaxed);



    let err_fn = |e| eprintln!("audio error: {e}");

    let stream = match supported.sample_format() {
        cpal::SampleFormat::F32 => device.build_output_stream(
            &supported.config(),
            move |out: &mut [f32], _| {
                let ch1_on = ctrl.ch1_enabled.load(Ordering::Relaxed); 
                let ch1_freq = ctrl.ch1_freq_millihz.load(Ordering::Relaxed) as f32 / 1000.0; 
                let ch1_amp = ctrl.ch1_amp_milli.load(Ordering::Relaxed) as f32 / 1000.0; 
                let ch1_duty = ctrl.ch1_duty.load(Ordering::Relaxed) as u8;

                let ch2_on = ctrl.ch2_enabled.load(Ordering::Relaxed); 
                let ch2_freq = ctrl.ch2_freq_millihz.load(Ordering::Relaxed) as f32 / 1000.0; 
                let ch2_amp = ctrl.ch2_amp_milli.load(Ordering::Relaxed) as f32 / 1000.0; 
                let ch2_duty = ctrl.ch2_duty.load(Ordering::Relaxed) as u8; 
                
                let sound_panning_nr51 = ctrl.sound_panning_nr51.load(Ordering::Relaxed) as u8; 

                let sr = sample_rate as f32;
                
                let duty_ratio = |d: u8| -> f32 {
                    match d & 0x03 {
                        0 => 1.0 / 8.0, // 12.5%
                        1 => 2.0 / 8.0, // 25%
                        2 => 4.0 / 8.0, // 50%
                        _=> 6.0 / 8.0, // 75%
                    }
                };

                // precompute ratios
                let ch1_dr = duty_ratio(ch1_duty);
                let ch2_dr = duty_ratio(ch2_duty);
                

                for frame in out.chunks_mut(channels) {
                    let mut v1: f32 = 0.0;
                    let mut v2: f32 = 0.0;
                    let mut v3: f32 = 0.0;


                    let ch3_on = ctrl.ch3_enabled.load(Ordering::Relaxed); 
                    let ch3_freq = ctrl.ch3_freq_millihz.load(Ordering::Relaxed) as f32 / 1000.0; 
                    let ch3_amp = ctrl.ch3_amp_milli.load(Ordering::Relaxed) as f32 / 1000.0; 
                    

                    if ch1_on && ch1_freq > 0.0 {
                        let period1 = sr / ch1_freq;
                        phase1 += 1.0;
                        if phase1 >= period1 { phase1 -= period1; }
                        v1 = if (phase1 / period1 ) < ch1_dr {ch1_amp} else {-ch1_amp};

                    } else {
                        phase1 = 0.0;
                    }

                    if ch2_on && ch2_freq > 0.0 {
                        let period2 = sr / ch2_freq;
                        phase2 += 1.0;
                        if phase2 >= period2 { phase2 -= period2; }
                        v2 = if (phase2 / period2 ) < ch2_dr {ch2_amp} else {-ch2_amp};

                    } else {
                        phase2 = 0.0;
                    }
                    let ch3_current_trigger_seq = ctrl.ch3_trigger_seq.load(Ordering::Relaxed);
                    if ch3_current_trigger_seq != ch3_last_trigger_seq {
                        ch3_last_trigger_seq = ch3_current_trigger_seq;
                        phase3 = 0.0; 
                    }
                    
                    if ch3_on && ch3_freq > 0.0 {
                        let idx = (phase3 as usize) & 31;
                        let byte = ctrl.ch3_wave[idx/2].load(Ordering::Relaxed);
                        // idx 0 = nibble high, 1 low, etc
                        let nibble = if (idx & 1) == 0 { (byte >> 4) & 0x0F} else {byte & 0x0F};
                        // 0..15 -> -1..+1
                        let sample = (nibble as f32 / 15.0) * 2.0 -1.0;
                        v3 = sample * ch3_amp;
                        // Apply sound panning:
                        let ch3_routed = sound_panning_nr51 & ((1 << 2) | (1 << 6)) != 0;
                        if !ch3_routed {
                            v3 = 0.0;
                        }

                        if phase3 >= 32.0 {
                            phase3 -= 32.0 * (phase3 / 32.0).floor();
                        }
                        let step = (ch3_freq * 32.0) / sr;
                        phase3 += step;

                    } else {
                        phase3 = 0.0;
                    }


                    let ch4_on = ctrl.ch4_enabled.load(Ordering::Relaxed);
                    let ch4_amp = ctrl.ch4_amp_milli.load(Ordering::Relaxed) as f32 / 1000.0; 
                    let ch4_nr43 = ctrl.ch4_nr43.load(Ordering::Relaxed);
                    let ch4_trigger_seq = ctrl.ch4_trigger_seq.load(Ordering::Relaxed);

                    if ch4_trigger_seq != ch4_last_trigger_seq {
                        ch4_last_trigger_seq = ch4_trigger_seq;
                        lfsr4 = 0x7FFF;
                        timer4_t = 0.0;
                    }
                    
                    let mut v4 = 0.0;
                    if ch4_on {
                        let divisors: [u32; 8] = [8, 16, 32, 48, 64, 80, 96, 112];
                        let div_code = (ch4_nr43 & 0x7) as usize; // Clock divider
                        let shift = ((ch4_nr43 >> 4) & 0x0F) as u32;
                        let period_t = (divisors[div_code] << shift) as f32; // t-cycles x tick LFSR (POC probe of concept)
                        let width_mode_7 = (ch4_nr43 & 0x08) != 0; 
                        
                        let tcycles_per_sample = 4_194_304.0 / sr;

                        timer4_t += tcycles_per_sample;
                        while period_t > 0.0 && timer4_t >= period_t {
                            timer4_t -= period_t;
                            // One shift per tick
                            let xor = (lfsr4 & 1) ^ ((lfsr4>>1) & 1);
                            lfsr4 = lfsr4 >> 1;
                            lfsr4 |= xor << 14; // Bit 14 (MSB 15-bit element)

                            if width_mode_7 {
                                
                                // Clear bit 7 and Bit 15 copies to bit 7
                                lfsr4 = (lfsr4 & !(1<<6)) |  (xor << 6);
                            }
                        }
                        let noise = if (lfsr4 & 1) == 0 { 1.0 } else { -1.0 };
                        v4 = noise * ch4_amp;
                    }

                    //let v3 = 0.0; // TODO FOR TEST later delete this
                    let v = (v1 + v2 + v3 + v4) * 1.0;
                    

                    // Duplicate to all channels (stereo)
                    for c in frame.iter_mut() {
                        *c = v;
                    }
                }
            },
            err_fn,
            None
        ).unwrap(),
        other => panic!("Sample format not supported in minimal path {:?}", other),
    };
    stream.play().expect("Play failed");
    (stream, sample_rate)
}
