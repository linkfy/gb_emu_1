use std::sync::{Arc, atomic::{AtomicBool, AtomicU32, Ordering}};

use crate::{apu, memory::MMU};

const WAVE_START: usize = 0x20;
const FS_PERIOD_T: u32 = 8192; // 8192 tcycles -> 512Hz

pub struct APU {
    tcycle_accum: u32,
    fs_counter: u32,
    control: AudioControl,
    
    fs_step: u8, // (0..7)

    ch2_active: bool,
    ch2_phase: f32,
    ch2_freq_hz: f32,
    ch2_amp: f32,
    ch2_length: u8,
    ch2_length_enabled: bool,
    ch2_duty: u8, // 0.. 3
    ch2_env_volume: u8, // (0..15) actual vol
    ch2_env_period: u8, // (0..7)
    ch2_env_dir: i8, // 1 | -1
    ch2_env_timer: u8, // countdown

    prev_n21: u8,
    prev_n23: u8,
    prev_n24: u8,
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
            fs_step: 0,
            control,
            
            ch2_active: false,
            ch2_phase: 0.0,
            ch2_freq_hz: 0.0,
            ch2_amp: 0.0,
            ch2_length: 0,
            ch2_length_enabled: false,
            ch2_duty: 2, // 50% by default at the moment
            ch2_env_volume: 0, // (0..15) actual vol
            ch2_env_period: 0, // (0..7)
            ch2_env_dir: 0, // 1 | -1
            ch2_env_timer: 0, // countdown

            prev_n21: 0,
            prev_n23: 0,
            prev_n24: 0,

        }
    }


    pub fn step(&mut self, mmu: &mut MMU, mcycles: u16) {
        
        let tcycles = mcycles as u32 * 4;
        self.tcycle_accum = self.tcycle_accum.wrapping_add(tcycles);
        
        self.fs_counter = self.fs_counter.wrapping_add(tcycles);
        while self.fs_counter >= FS_PERIOD_T {
            self.fs_counter -= FS_PERIOD_T;
            self.frame_sequencer_tick(mmu);
            // timer length tick Updated every 256 Hz
            if self.fs_step & 1 == 0 {
                self.ch2_len_tick();
            }
        }
        self.ch2_trigger(mmu);
        

    }

    fn ch2_trigger(&mut self, mmu: &mut MMU) {
        let nr52 = mmu.audio_regs[NR::NR52 as usize];
        let apu_on = (nr52 & 0x80) != 0;

        if !apu_on {
            // Master OFF -> silence
            self.ch2_force_off();
            return;
        }


        let nr21 = mmu.audio_regs[NR::NR21 as usize]; // duty_length
        let nr22 = mmu.audio_regs[NR::NR22 as usize]; // envelope  (will use innitial volume at the moment)
        let nr23 = mmu.audio_regs[NR::NR23 as usize]; // freq_low
        let nr24 = mmu.audio_regs[NR::NR24 as usize]; // freq high + trigger

        let dac_on = (nr22 & 0xF8) != 0;
        // Dac off? channel off then
        if !dac_on {
            if self.ch2_active {
                self.ch2_force_off();
            }
            // Clean status
            self.prev_n21 = nr21;
            self.prev_n23 = nr23;
            self.prev_n24 = nr24;
            // Clean trigger
            mmu.audio_regs[NR::NR24 as usize] &= 0x7F; 
            return;

        }

        let trigger_now = (nr24 & 0x80) != 0;
        let trigger_edge = trigger_now && (self.prev_n24 & 0x80) == 0;
        
        let freq_changed = (nr23 != self.prev_n23) || ((nr24 & 0x07) != (self.prev_n24 & 0x07));
        let duty_changed = (nr21 >> 6) != (self.prev_n21 >> 6);

        // Live updates -> sound active without trigger
        if apu_on && self.ch2_active {
            self.ch2_apply_live_updates(nr21, nr23, nr24, freq_changed, duty_changed);
        }
    
        // Trigger -> reset + load params
        if apu_on && trigger_edge {
            self.ch2_apply_trigger(nr21, nr22, nr23, nr24);
            // Clean trigger after compsumption
            mmu.audio_regs[NR::NR24 as usize] &= 0x7F; 

        }

        self.prev_n21 = nr21;
        self.prev_n23 = nr23;
        self.prev_n24 = nr24;
        
    }

    fn frame_sequencer_tick(&mut self, mmu: &mut MMU) {
        // Ticks % 8 -> Envelope sweep
        // Ticks % 2 -> Sound length
        // Ticks % 4 -> CH1 freq sweep
        if self.fs_step == 7 {
            self.ch2_envelope_tick();
        }
        self.fs_step = (self.fs_step + 1) & 7;
    }

    fn ch2_len_tick(&mut self) {
        if self.ch2_active && self.ch2_length_enabled && (self.ch2_length > 0) {
            self.ch2_length = self.ch2_length.wrapping_sub(1);
            if self.ch2_length == 0 {
                self.ch2_force_off();
            }
        }
    }

    fn ch2_envelope_tick(&mut self) {
        if !self.ch2_active {
            return;
        }
        // Period=0 means "no envelope stepping" in this minimal model
        if self.ch2_env_period == 0 {
            return; 
        }
        if self.ch2_env_period > 0 {
            //self.ch2_env_timer -= 1;
            self.ch2_env_timer = self.ch2_env_timer.saturating_sub(1);
        }
        if self.ch2_env_timer == 0 {
            self.ch2_env_timer = self.ch2_env_period;
            let v = self.ch2_env_volume as i16 + self.ch2_env_dir as i16;
            let new_v = v.clamp(0, 15) as u8;

            // If it is in the limit, do not slow it more (minimum)
            if new_v != self.ch2_env_volume {
                self.ch2_env_volume = new_v;
                // Refresh amp published to callback
                let amp = (self.ch2_env_volume as f32) * 0.004;
                self.control
                    .amp_milli
                    .store((amp * 1000.0) as u32, Ordering::Relaxed);
            }
        }

    }

    fn ch2_compute_freq_hz(nr23: u8, nr24: u8) -> f32 {
        let x: u16 = (((nr24 as u16) & 0x07) << 8) | (nr23 as u16);
        let denom = 2048u16.saturating_sub(x);
        if denom != 0 { 131072.0 / (denom as f32) } else { 0.0 }
    }

    fn ch2_compute_duty(nr21: u8) -> u8 {
       (nr21 >> 6) & 0x03
    }

    fn publish_ch2(&self) {
        if self.ch2_active {
            self.control.enabled.store(true, Ordering::Relaxed);
            self.control.freq_millihz.store((self.ch2_freq_hz * 1000.0) as u32, Ordering::Relaxed);
            self.control.amp_milli.store((self.ch2_amp * 1000.0) as u32, Ordering::Relaxed);
            self.control.duty.store(self.ch2_duty as u32, Ordering::Relaxed);
        } else {
            self.control.enabled.store(false, Ordering::Relaxed);
            self.control.freq_millihz.store(0, Ordering::Relaxed);
            self.control.amp_milli.store(0, Ordering::Relaxed);
            self.control.duty.store(0, Ordering::Relaxed);
        }
    }

    fn ch2_apply_live_updates(&mut self, nr21: u8, nr23: u8, nr24: u8, freq_changed: bool, duty_changed: bool) {
       if freq_changed {
            self.ch2_freq_hz = Self::ch2_compute_freq_hz(nr23, nr24);
            self.control.freq_millihz.store((self.ch2_freq_hz * 1000.0) as u32, Ordering::Relaxed);
        }
        if duty_changed {
            self.ch2_duty = Self::ch2_compute_duty(nr21);
            self.control.duty.store(self.ch2_duty as u32, Ordering::Relaxed);
        } 
    }

    fn ch2_apply_trigger(&mut self, nr21: u8, nr22: u8, nr23: u8, nr24: u8) {
        // calculate length timer 
        let load = nr21 & 0x3F; // first 6 bits = Initial length timer
        self.ch2_length = 64 - load;
        self.ch2_length_enabled = (nr24 & 0x40) != 0; // Bit 6 -> length enable  

        self.ch2_duty = Self::ch2_compute_duty(nr21);
        self.ch2_freq_hz = Self::ch2_compute_freq_hz(nr23, nr24);

        // Envelope init
        let initial = (nr22 >> 4) & 0x0F;
        let dir_up = (nr22 & 0x08) != 0;
        let period = nr22 & 0x07;
        
        self.ch2_env_volume = initial;
        self.ch2_env_dir = if dir_up { 1 } else { -1 };
        self.ch2_env_period = period;
        self.ch2_env_timer = period; // timer: in Hardware is loaded with 'period' if it is 0 no advance

        // Initial vol: NR22 bits 7..4 (0..15)
        let dac_on = (nr22 & 0xF8) != 0;
        self.ch2_amp = if dac_on { (self.ch2_env_volume as f32) * 0.004} else { 0.0 }; // 0..0.06 aprox
        self.ch2_active = dac_on;

        self.publish_ch2();
    }

    fn ch2_force_off(&mut self) {
        self.ch2_active = false;
        self.ch2_amp = 0.0;
        self.ch2_phase = 0.0;
        self.publish_ch2();
    }

}

#[derive(Clone)]
pub struct AudioControl {
    pub enabled: Arc<AtomicBool>,
    pub freq_millihz: Arc<AtomicU32>, // 440_000 = 440Hz
    pub amp_milli: Arc<AtomicU32>,
    pub duty: Arc<AtomicU32>,
}

impl AudioControl {
    pub fn new() -> Self {
        Self {
            enabled: Arc::new(AtomicBool::new(false)),
            freq_millihz: Arc::new(AtomicU32::new(440_000)),
            amp_milli: Arc::new(AtomicU32::new(60)), // 0.06
            duty: Arc::new(AtomicU32::new(2)),
        }
    }
}