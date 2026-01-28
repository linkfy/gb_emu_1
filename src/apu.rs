use std::sync::{Arc, atomic::{AtomicBool, AtomicU32, Ordering}};

use crate::memory::MMU;

const WAVE_START: usize = 0x20;
const FS_PERIOD_T: u32 = 8192; // 8192 tcycles -> 512Hz

pub struct APU {
    tcycle_accum: u32,
    fs_counter: u32,
    control: AudioControl,
}

#[repr(usize)]
enum NR {
    NR10 = 0x00, // FF10
    NR11 = 0x01, // FF11
    NR12 = 0x02, // FF12
    NR13 = 0x03, // FF13
    NR14 = 0x04, // FF14

    NR21 = 0x06, // FF16
    NR22 = 0x07, // FF17
    NR23 = 0x08, // FF18
    NR24 = 0x09, // FF19

    NR30 = 0x0A, // FF1A
    NR31 = 0x0B, // FF1B
    NR32 = 0x0C, // FF1C
    NR33 = 0x0D, // FF1D
    NR34 = 0x0E, // FF1E

    NR41 = 0x10, // FF20
    NR42 = 0x11, // FF21
    NR43 = 0x12, // FF22
    NR44 = 0x13, // FF23

    NR50 = 0x14, // FF24
    NR51 = 0x15, // FF25
    NR52 = 0x16, // FF26
}

impl APU {
    pub fn new(control: AudioControl) -> Self {
        Self {
           tcycle_accum: 0,
           fs_counter: 0, 
           control,
        }
    }


    pub fn step(&mut self, mmu: &mut MMU, mcycles: u16) {
        let audio_regs = &mut mmu.audio_regs;
        let tcycles = mcycles as u32 * 4;
        self.tcycle_accum = self.tcycle_accum.wrapping_add(tcycles);
        
        self.fs_counter = self.fs_counter.wrapping_add(tcycles);
        while self.fs_counter >= FS_PERIOD_T {
            self.fs_counter -= FS_PERIOD_T;
            self.frame_sequencer_tick(mmu);
        }

        let nr52 = mmu.audio_regs[NR::NR52 as usize];
        let apu_on = (nr52 & 0x80) != 0;
        self.control.enabled.store(apu_on, Ordering::Relaxed);

    }


    fn frame_sequencer_tick(&mut self, mmu: &mut MMU) {
        // Ticks % 8 -> Envelope sweep
        // Ticks % 2 -> Sound length
        // Ticks % 4 -> CH1 freq sweep
    }
}

#[derive(Clone)]
pub struct AudioControl {
    pub enabled: Arc<AtomicBool>,
    pub freq_millihz: Arc<AtomicU32>, // 440_000 = 440Hz
    pub amp_milli: Arc<AtomicU32>
}

impl AudioControl {
    pub fn new() -> Self {
        Self {
            enabled: Arc::new(AtomicBool::new(false)),
            freq_millihz: Arc::new(AtomicU32::new(440_000)),
            amp_milli: Arc::new(AtomicU32::new(60)), // 0.06
        }
    }
}