use std::sync::{Arc, atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering}};

use crate::{memory::MMU};

const WAVE_START: usize = 0x20;
const FS_PERIOD_T: u32 = 8192; // 8192 tcycles -> 512Hz

pub struct APU {
    tcycle_accum: u32,
    fs_counter: u32,
    control: AudioControl,
    
    fs_step: u8, // (0..7)

    ch1: PulseChan,
    ch2: PulseChan,
    ch3: PulseChan,
    ch4: NoiseChan,
}

#[repr(usize)]
#[allow(unused)]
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

#[derive(Default)]
struct PulseChan {
    active: bool,
    phase: f32,
    freq_hz: f32,
    amp: f32,

    length: u16,
    length_enabled: bool,

    duty: u8, // 0..3

    env_volume: u8, // 0..15
    env_period: u8, // 0..7
    env_dir: i8, // +1 / -1
    env_timer: u8, // countdown

    sweep_period: u8, // NR10 Bit 6..4 
    sweep_negate: bool, // NR10 bit 3
    sweep_shift: u8, // NR10 bits 2..0
    sweep_timer: u8, // Internal counter, at 0 recalculate
    shadow_freq: u16, // Shadow frequency of 11 bits (0..2047)
    sweep_enabled: bool,
    sweep_neg_used: bool, 


    // for edge/live-updates (per channel)
    prev_1: u8,
    prev_3: u8,
    prev_4: u8,
}
#[derive(Default)]
struct NoiseChan {
    active: bool,
    lfsr: u16,
    env_volume: u8, // 0..15 
    env_period: u8, // 0..7 / Optional POC
    env_dir: i8, // +1 / -1 /Optional POC
    env_timer: u8,
    length: u8,
    length_enabled: bool, // Optinal POC
    timer_t: u32, // Acumulator of t-cycles for NR43
    sample: f32, // -1.0 / +1.0
}

#[derive(Clone, Copy)]
struct PulseRegs {
    nr1: usize, // duty/length
    nr2: usize, // Envelope (NRx2)
    nr3: usize, // freq low (NRx3)
    nr4: usize, // freq high + trigger + len enable (NRx4)
}

const PULSE_CH1_REGS: PulseRegs = PulseRegs {
    nr1: NR::NR11 as usize,
    nr2: NR::NR12 as usize,
    nr3: NR::NR13 as usize,
    nr4: NR::NR14 as usize,
};

const PULSE_CH2_REGS: PulseRegs = PulseRegs {
    nr1: NR::NR21 as usize,
    nr2: NR::NR22 as usize,
    nr3: NR::NR23 as usize,
    nr4: NR::NR24 as usize,
};
//
// const PULSE_CH3_REGS: PulseRegs = PulseRegs {
//     nr1: NR::NR31 as usize,
//     nr2: NR::NR32 as usize,
//     nr3: NR::NR33 as usize,
//     nr4: NR::NR34 as usize,
// };

impl APU {
    pub fn new(control: AudioControl) -> Self {
        Self {
            tcycle_accum: 0,
            fs_counter: 0,
            fs_step: 0,
            control,
            
            ch1: PulseChan::default(),
            ch2: PulseChan::default(),
            ch3: PulseChan::default(),
            ch4: NoiseChan::default(),

        }
    }


    pub fn step(&mut self, mmu: &mut MMU, mcycles: u16) {
        
        let tcycles = mcycles as u32 * 4;
        self.tcycle_accum = self.tcycle_accum.wrapping_add(tcycles);
        
        self.fs_counter = self.fs_counter.wrapping_add(tcycles);
        while self.fs_counter >= FS_PERIOD_T {
            self.fs_counter -= FS_PERIOD_T;
            Self::frame_sequencer_tick(mmu, &self.control, &mut self.fs_step, &mut self.ch1, &mut self.ch2, &mut self.ch3, &mut self.ch4);
            // timer length tick Updated every 256 Hz
            
        }
        
        Self::pulse_tick(&self.control, mmu, &mut self.ch1, PULSE_CH1_REGS); 
        Self::pulse_tick(&self.control, mmu, &mut self.ch2, PULSE_CH2_REGS);
        Self::wave3_tick(&self.control, mmu, &mut self.ch3);
        Self::noise_tick(&self.control, mmu, &mut self.ch4);

        self.control.sound_panning_nr51.store(mmu.audio_regs[NR::NR51 as usize], Ordering::Relaxed);
        Self::publish_mix(&self.control, &self.ch1, &self.ch2, &self.ch3, &self.ch4);

    }

    fn pulse_tick(control: &AudioControl, mmu: &mut MMU, ch: &mut PulseChan, regs: PulseRegs) {
        let nr52 = mmu.audio_regs[NR::NR52 as usize];
        let apu_on = (nr52 & 0x80) != 0;

        if !apu_on {
            // Master OFF -> silence
            Self::pulse_force_off(control, ch);
            return;
        }


        let nr1 = mmu.audio_regs[regs.nr1]; // duty_length
        let nr2 = mmu.audio_regs[regs.nr2]; // envelope  (will use innitial volume at the moment)
        let nr3 = mmu.audio_regs[regs.nr3]; // freq_low
        let nr4 = mmu.audio_regs[regs.nr4]; // freq high + trigger

        let dac_on = (nr2 & 0xF8) != 0;
        // Dac off? channel off then
        if !dac_on {
            if ch.active {
                Self::pulse_force_off(control, ch);
            }
            // Clean status
            ch.prev_1 = nr1;
            ch.prev_3 = nr3;
            ch.prev_4 = nr4;
            // Clean trigger
            mmu.audio_regs[regs.nr4] &= 0x7F; 
            return;

        }

        let trigger_now = (nr4 & 0x80) != 0;
        let trigger_edge = trigger_now && (ch.prev_4 & 0x80) == 0;
        
        let freq_changed = (nr3 != ch.prev_3) || ((nr4 & 0x07) != (ch.prev_4 & 0x07));
        let duty_changed = (nr1 >> 6) != (ch.prev_1 >> 6);

        // Live updates -> sound active without trigger
        if ch.active {
            Self::pulse_apply_live(control, mmu, ch, regs, freq_changed, duty_changed);
        }
    
        // Trigger -> reset + load params
        if trigger_edge {
            Self::pulse_apply_trigger(control, mmu, ch, regs);
            // Clean trigger after compsumption
            mmu.audio_regs[regs.nr4] &= 0x7F; 

        }

        ch.prev_1 = nr1;
        ch.prev_3 = nr3;
        ch.prev_4 = nr4;
        
    }

    fn wave3_tick(control: &AudioControl, mmu: &mut MMU, ch: &mut PulseChan) {
        let nr52 = mmu.audio_regs[NR::NR52 as usize];
        let apu_on = (nr52 & 0x80) != 0;
        if !apu_on {
            ch.active = false;
            ch.amp = 0.0;
            mmu.audio_regs[NR::NR52 as usize] &= !(1 << 2); // CH3 Disable
            control.ch3_enabled.store(false, Ordering::Relaxed);
            return;
        }

        let nr30 = mmu.audio_regs[NR::NR30 as usize];
        let nr31 = mmu.audio_regs[NR::NR31 as usize];
        let nr32 = mmu.audio_regs[NR::NR32 as usize];
        let nr33 = mmu.audio_regs[NR::NR33 as usize];
        let nr34 = mmu.audio_regs[NR::NR34 as usize];

        

        let dac_on = (nr30 & 0x80) != 0;
        if !dac_on {
            ch.active = false;
            ch.amp = 0.0;
            mmu.audio_regs[NR::NR52 as usize] &= !(1 << 2); // CH3 Disable
            control.ch3_enabled.store(false, Ordering::Relaxed); 
            return;
        }
        

        let trigger_now = (nr34 & 0x80) != 0;
        let trigger_edge = trigger_now && (ch.prev_4 & 0x80) == 0;
        if trigger_edge {
            for i in 0..16 {
                control.ch3_wave[i].store(mmu.audio_regs[WAVE_START + i], Ordering::Relaxed);
            }
            
            ch.length = 256u16.wrapping_sub(nr31 as u16);
            ch.phase = 0.0;
            ch.active = true;
            // Clean trigger
            mmu.audio_regs[NR::NR34 as usize] &= 0x7F;
            // Increment trigger sequencer
            control.ch3_trigger_seq.fetch_add(1, Ordering::Relaxed);
        }

        ch.length_enabled = (nr34 & 0x40) != 0;
        ch.prev_4 = nr34;

        if !ch.active {
            mmu.audio_regs[NR::NR52 as usize] &= !(1 << 2); // CH3 Disable
            control.ch3_enabled.store(false, Ordering::Relaxed);
            return;
        }

        // Freq
        ch.freq_hz = Self::ch3_compute_freq_hz(nr33, nr34);

        // Volume CH3: NR32 bits 6..5  (00,01,10,11) -> (0%, 100%, 50%, 25%)
        let level = (nr32 >> 5) & 0x03;
        let base = 0.06_f32; // Same as other channels
        if level == 0 {
            ch.active = false;
            ch.amp = 0.0;
            mmu.audio_regs[NR::NR52 as usize] &= !(1 << 2); // CR3 Disable
            control.ch3_enabled.store(false, Ordering::Relaxed);
            return;
        }
        ch.amp = match level {
            0 => 0.0,
            1 => base,
            2 => base * 0.5,
            _ => base * 0.25,
        };
        mmu.audio_regs[NR::NR52 as usize] |= 1 << 2; // CH3 enable
        // Publish
        control.ch3_enabled.store(true, Ordering::Relaxed);
        control.ch3_freq_millihz.store((ch.freq_hz * 1000.0) as u32 , Ordering::Relaxed);
        control.ch3_amp_milli.store((ch.amp * 1000.0) as u32, Ordering::Relaxed);


    }

    fn noise_tick(control: &AudioControl, mmu: &mut MMU, ch: &mut NoiseChan) {
        // Detect ch4 enabled
        let nr52 = mmu.audio_regs[NR::NR52 as usize];
        let apu_on = (nr52 & 0x80) != 0;
        if !apu_on {
            ch.active = false;
            ch.env_volume = 0;
            ch.sample = 0.0;
            mmu.audio_regs[NR::NR52 as usize] &= !(1 << 3); // CH4 Disable
            return;
        }

        let nr41 = mmu.audio_regs[NR::NR41 as usize];
        let nr42 = mmu.audio_regs[NR::NR42 as usize];
        let nr43 = mmu.audio_regs[NR::NR43 as usize];
        let nr44 = mmu.audio_regs[NR::NR44 as usize];
        control.ch4_nr43.store(nr43, Ordering::Relaxed);

        // DAc off => channel off -> sweep space
        if (nr42 & 0xF8) == 0 {
            ch.active = false;
            ch.env_volume = 0;
            ch.sample = 0.0;
            mmu.audio_regs[NR::NR52 as usize] &= !(1<<3);
            mmu.audio_regs[NR::NR44 as usize] &= 0x7F; // Trigger off
            return;

        }

        let trigger = (nr44 & 0b1000_0000) >> 7;
        let length_enable = (nr44 & 0b0100_0000) >> 6;
        let initial_vol = (nr42 & 0b1111_0000) >> 4;
        let env_dir = if ((nr42 & 0b0000_1000) >> 3) == 0 {-1} else {1};
        let env_period = nr42 & 0x07;
        let load = nr41 & 0b0011_1111;
        ch.length_enabled = length_enable != 0;
        if trigger != 0 {
            // Activate channel
            ch.active = true;
            // Length timer NR41 actions
            // ..
            // Reset Lfsr
            ch.lfsr = 0x7FFF;
            ch.env_volume = initial_vol;
            // Env timer is reset
            ch.env_period = env_period;
            ch.env_dir = env_dir;
            
            // Interna;=l counter for noise
            ch.timer_t = 0;
            ch.env_timer = if ch.env_period == 0 { 8 } else {ch.env_period};  
            ch.length = 64 - load; // 64: CH4 has 6 bits (0..63)
            
            control.ch4_trigger_seq.fetch_add(1, Ordering::Relaxed);
            mmu.audio_regs[NR::NR44 as usize] &= 0x7F;// Consume trigger
        }

        if !ch.active {
            mmu.audio_regs[NR::NR52 as usize] &= !(1<<3);
            return;
        } 

        // output: invert bit0
        ch.sample = if(ch.lfsr & 1) == 0 { 1.0 } else { -1.0 };
        mmu.audio_regs[NR::NR52 as usize] |= 1 << 3;



        
    }

    fn noise_envelope_tick(ch: &mut NoiseChan) {
        if !ch.active {
            return;
        }

        if ch.env_period == 0 {
            return; // No sweep in volume
        }

        ch.env_timer = ch.env_timer.saturating_sub(1);
        if ch.env_timer == 0 {
            ch.env_timer = ch.env_period;

            let next = ch.env_volume as i16 + ch.env_dir as i16;
            if(0..=15).contains(&next) {
                ch.env_volume = next as u8;
            }
        }
    }

    fn noise_length_tick(ch: &mut NoiseChan) {
        if ch.active && ch.length_enabled && ch.length > 0 {
            ch.length -=1;
            if ch.length == 0 {
                ch.active = false;
            }
        }
    }

    fn frame_sequencer_tick(
        mmu: &mut MMU, 
        control: &AudioControl, 
        fs_step: &mut u8, 
        ch1: &mut PulseChan, 
        ch2: &mut PulseChan, 
        ch3: &mut PulseChan, 
        ch4: &mut NoiseChan) {
        // Ticks % 8 -> Envelope sweep
        // Ticks % 2 -> Sound length
        // Ticks % 4 -> CH1 freq sweep

        let step = *fs_step & 7;

        if (step & 1) == 0 {
                Self::ch_len_tick(control, ch1);
                Self::ch_len_tick(control, ch2);
                Self::ch_len_tick(control, ch3);
                Self::noise_length_tick(ch4);
        }

        if step == 2 || step == 6 {
            Self::pulse_sweep_tick(mmu, ch1);
        }

        if step == 7 {
            Self::pulse_envelope_tick(ch1);
            Self::pulse_envelope_tick(ch2);
            Self::noise_envelope_tick(ch4);
        }

        *fs_step = (step + 1) & 7;
    }

    fn ch_len_tick(control: &AudioControl, ch: &mut PulseChan) {
        if ch.active && ch.length_enabled && (ch.length > 0) {
            ch.length = ch.length.wrapping_sub(1);
            if ch.length == 0 {
                Self::pulse_force_off(control, ch);
            }
        }
    }

    fn pulse_envelope_tick(ch: &mut PulseChan) {
        if !ch.active {
            return;
        }
        // Period=0 means "no envelope stepping" in this minimal model
        if ch.env_period == 0 {
            return; 
        }
        if ch.env_period > 0 {
            //ch.env_timer -= 1;
            ch.env_timer = ch.env_timer.saturating_sub(1);
        }
        if ch.env_timer == 0 {
            ch.env_timer = ch.env_period;
            let v = ch.env_volume as i16 + ch.env_dir as i16;
            let new_v = v.clamp(0, 15) as u8;

            // If it is in the limit, do not slow it more (minimum)
            if new_v != ch.env_volume {
                ch.env_volume = new_v;
                // Refresh amp published to callback
                ch.amp = (ch.env_volume as f32) * 0.004;
            }
        }

    }

    fn ch_read_freq_11 (mmu: &mut MMU, regs: PulseRegs) -> u16 {
        let nr3 = mmu.audio_regs[regs.nr3];
        let nr4 = mmu.audio_regs[regs.nr4];
        (((nr4 as u16) & 0x07) << 8) | (nr3 as u16)
    }

    fn ch_write_freq_11(mmu: &mut MMU, regs: PulseRegs, freq: u16) {
        let f = freq & 0x7FF;
        mmu.audio_regs[regs.nr3] = (f & 0x00FF) as u8;

        let old = mmu.audio_regs[regs.nr4];
        mmu.audio_regs[regs.nr4] = (old & 0xF8) | ((f >> 8) as u8 & 0x07);
    }

    fn ch1_sweep_reload_timer(ch: &mut PulseChan) {
        ch.sweep_timer = if ch.sweep_period == 0 { 8 } else { ch.sweep_period };
    }

    fn ch1_sweep_calc(ch: &mut PulseChan) -> Option<u16> {
        if ch.sweep_shift == 0 {
            return Some(ch.shadow_freq);
        } 
        let delta = ch.shadow_freq >> ch.sweep_shift;
        let new_freq = if ch.sweep_negate {
            ch.sweep_neg_used = true;
            ch.shadow_freq.wrapping_sub(delta)
        } else {
            ch.shadow_freq.wrapping_add(delta)
        };
        if new_freq > 0x07FF {
            None
        } else {
            Some(new_freq)
        }
    }

    fn ch1_sweep_trigger_init(mmu: &mut MMU, ch: &mut PulseChan) {
        // Read NR10
        let nr10 = mmu.audio_regs[NR::NR10 as usize];
        ch.sweep_period = (nr10 >> 4) & 0x07;
        ch.sweep_negate = (nr10 & 0x08) != 0;
        ch.sweep_shift = nr10 & 0x07;

        ch.shadow_freq = Self::ch_read_freq_11(mmu, PULSE_CH1_REGS);
        ch.sweep_enabled = (ch.sweep_period != 0) || (ch.sweep_shift != 0);
        ch.sweep_neg_used = false;
        Self::ch1_sweep_reload_timer(ch);

        // Overflow pre-check
        if ch.sweep_shift != 0 {
            if Self::ch1_sweep_calc(ch).is_none() {
                ch.active = false;
                ch.amp = 0.0;
            }
        }
    }

    fn pulse_sweep_tick(mmu: &mut MMU, ch1: &mut PulseChan) {
        // Only for ch1
        if !ch1.active || !ch1.sweep_enabled {
            return;
        }

        // Clock sweep timer
        if ch1.sweep_timer > 0 {
            ch1.sweep_timer -=1;
        }

        if ch1.sweep_timer !=0 {
            return;
        }

        // Reload timer
        Self::ch1_sweep_reload_timer(ch1);
        // If period is 0 hardware reloads, but the sweep unit not apply changes
        // Keep minimal: only applu when period != 0
        if ch1.sweep_period == 0 {
            return;
        }
        // Calculate new freq
        let new_freq = match Self::ch1_sweep_calc(ch1) {
            Some(v) => v,
            None => {
                ch1.active = false;
                ch1.amp = 0.0;
                return;
            }
        };

        // Apply when shift != 0
        if ch1.sweep_shift != 0 {
            ch1.shadow_freq = new_freq;
            Self::ch_write_freq_11(mmu, PULSE_CH1_REGS, new_freq);

            // Refresh cached Hz to avoid drift
            let nr3 = mmu.audio_regs[PULSE_CH1_REGS.nr3];
            let nr4 = mmu.audio_regs[PULSE_CH1_REGS.nr4];
            ch1.freq_hz = Self::ch_compute_freq_hz(nr3, nr4);

            // Second overflow check 
            if Self::ch1_sweep_calc(ch1).is_none() {
                ch1.active = false;
                ch1.amp = 0.0;
            }
        }
    }

    fn ch_compute_freq_hz(nrx3: u8,  nrx4: u8) -> f32 {
        let x: u16 = (((nrx4 as u16) & 0x07) << 8) | (nrx3 as u16);
        let denom = 2048u16.saturating_sub(x);
        if denom != 0 { 131072.0 / (denom as f32) } else { 0.0 }
    }

    fn ch3_compute_freq_hz(nr33: u8,  nr34: u8) -> f32 {
        let x: u16 = (((nr34 as u16) & 0x07) << 8) | (nr33 as u16);
        let denom = 2048u16.saturating_sub(x);
        if denom != 0 { 65536.0 / (denom as f32) } else { 0.0 }
    }

    fn ch_compute_duty(nrx1: u8) -> u8 {
       (nrx1 >> 6) & 0x03
    }

    fn publish_pulse(control: &AudioControl, ch: &PulseChan, ch_number: u8) {
        let enabled = ch.active;
        let freq_millihz = (ch.freq_hz * 1000.0) as u32;
        let amp_milli = (ch.amp * 1000.0) as u32;
        let duty = ch.duty as u32;
        if ch_number == 1 {
            control.ch1_enabled.store(enabled, Ordering::Relaxed);
            control.ch1_freq_millihz.store(if enabled { freq_millihz } else { 0 }, Ordering::Relaxed);
            control.ch1_amp_milli.store(if enabled {amp_milli} else {0}, Ordering::Relaxed);
            control.ch1_duty.store(duty, Ordering::Relaxed);
        } else if ch_number == 2 {
            control.ch2_enabled.store(enabled, Ordering::Relaxed);
            control.ch2_freq_millihz.store(if enabled { freq_millihz } else { 0 }, Ordering::Relaxed);
            control.ch2_amp_milli.store(if enabled {amp_milli} else {0}, Ordering::Relaxed);
            control.ch2_duty.store(duty, Ordering::Relaxed);
        } else if ch_number == 3 {
            control.ch3_enabled.store(enabled, Ordering::Relaxed);
            control.ch3_freq_millihz.store(if enabled { freq_millihz } else { 0 }, Ordering::Relaxed);
            control.ch3_amp_milli.store(if enabled {amp_milli} else {0}, Ordering::Relaxed);
        }
    }
    fn publish_noise(control: &AudioControl, ch: &NoiseChan) {
        let enabled = ch.active;
        let amp = (ch.env_volume as f32) * 0.004; // same scaling as pulse
        let amp_milli = (amp * 1000.0) as u32;
        let sample_milli = (ch.sample * 1000.0 + 1000.0).clamp(0.0, 2000.0) as u32;

        control.ch4_enabled.store(enabled, Ordering::Relaxed);
        control.ch4_amp_milli.store(if enabled { amp_milli } else { 0 },  Ordering::Relaxed);
        control.ch4_sample_milli.store(if enabled { sample_milli } else { 1000 }, Ordering::Release);
        control.ch4_freq_millihz.store(0, Ordering::Release);
    }


    fn publish_mix(control: &AudioControl, ch1: &PulseChan, ch2: &PulseChan, ch3: &PulseChan, ch4: &NoiseChan) {
        // Decide enabled channels
        Self::publish_pulse(control, ch1, 1);
        Self::publish_pulse(control, ch2, 2);
        Self::publish_pulse(control, ch3, 3);
        Self::publish_noise(control, ch4);
        
    }

    fn pulse_apply_live(_control: &AudioControl, mmu: &mut MMU, ch: &mut PulseChan, regs: PulseRegs, freq_changed: bool, duty_changed: bool) {
        let nr1 = mmu.audio_regs[regs.nr1];
        let nr3 = mmu.audio_regs[regs.nr3];
        let nr4 = mmu.audio_regs[regs.nr4];

        if freq_changed {
            ch.freq_hz= Self::ch_compute_freq_hz(nr3, nr4);
            //control.freq_millihz.store((ch.freq_hz* 1000.0) as u32, Ordering::Relaxed);
        }
        if duty_changed {
            ch.duty = Self::ch_compute_duty(nr1);
            //control.duty.store(ch.duty as u32, Ordering::Relaxed);
        } 
    }

    fn pulse_apply_trigger(_control: &AudioControl, mmu: &mut MMU, ch: &mut PulseChan, regs: PulseRegs,) {
        // calculate length timer 
        let nr1 = mmu.audio_regs[regs.nr1];
        let nr2 = mmu.audio_regs[regs.nr2];
        let nr3 = mmu.audio_regs[regs.nr3];
        let nr4 = mmu.audio_regs[regs.nr4];

        let load = nr1 & 0x3F; // first 6 bits = Initial length timer
        ch.length = 64 - load as u16;
        ch.length_enabled = (nr4 & 0x40) != 0; // Bit 6 -> length enable  

        ch.duty = Self::ch_compute_duty(nr1);
        ch.freq_hz= Self::ch_compute_freq_hz(nr3, nr4);

        // Envelope init
        let initial = (nr2 >> 4) & 0x0F;
        let dir_up = (nr2 & 0x08) != 0;
        let period = nr2 & 0x07;
        
        ch.env_volume = initial as u8;
        ch.env_dir = if dir_up { 1 } else { -1 };
        ch.env_period = period as u8;
        ch.env_timer = period as u8; // timer: in Hardware is loaded with 'period' if it is 0 no advance

        // Initial vol: NR22 bits 7..4 (0..15)
        let dac_on = (nr2 & 0xF8) != 0;
        ch.amp = if dac_on { (ch.env_volume as f32) * 0.004} else { 0.0 }; // 0..0.06 aprox
        ch.active = dac_on;

        // CH1 sweep init on trigger (NR10). For CH2 this is a no-op
        if regs.nr1 == PULSE_CH1_REGS.nr1 {
            Self::ch1_sweep_trigger_init(mmu, ch);
        }

        // Publish AudioControl happens in publish_mix() only
    }

    fn pulse_force_off(_control: &AudioControl, ch: &mut PulseChan) {
        ch.active= false;
        ch.amp = 0.0;
        ch.phase = 0.0;
        // Publish AudioControl happens in publish_mix() only
    }

}

#[derive(Clone)]
pub struct AudioControl {
    pub ch1_enabled: Arc<AtomicBool>,
    pub ch1_freq_millihz: Arc<AtomicU32>, // 440_000 = 440Hz
    pub ch1_amp_milli: Arc<AtomicU32>,
    pub ch1_duty: Arc<AtomicU32>,

    pub ch2_enabled: Arc<AtomicBool>,
    pub ch2_freq_millihz: Arc<AtomicU32>, // 440_000 = 440Hz
    pub ch2_amp_milli: Arc<AtomicU32>,
    pub ch2_duty: Arc<AtomicU32>,
    
    pub ch3_enabled: Arc<AtomicBool>,
    pub ch3_freq_millihz: Arc<AtomicU32>, // 440_000 = 440Hz
    pub ch3_amp_milli: Arc<AtomicU32>,
    pub ch3_wave: Arc<[AtomicU8; 16]>,
    pub ch3_trigger_seq: Arc<AtomicU32>,

    pub ch4_enabled: Arc<AtomicBool>,
    pub ch4_freq_millihz: Arc<AtomicU32>, // 440_000 = 440Hz
    pub ch4_amp_milli: Arc<AtomicU32>,
    pub ch4_sample_milli: Arc<AtomicU32>,
    pub ch4_trigger_seq: Arc<AtomicU32>,
    pub ch4_nr43: Arc<AtomicU8>,

    pub sound_panning_nr51: Arc<AtomicU8>,
}

impl AudioControl {
    pub fn new() -> Self {
        Self {
            ch1_enabled: Arc::new(AtomicBool::new(false)),
            ch1_freq_millihz: Arc::new(AtomicU32::new(440_000)),
            ch1_amp_milli: Arc::new(AtomicU32::new(60)), // 0.06
            ch1_duty: Arc::new(AtomicU32::new(2)),

            ch2_enabled: Arc::new(AtomicBool::new(false)),
            ch2_freq_millihz: Arc::new(AtomicU32::new(440_000)),
            ch2_amp_milli: Arc::new(AtomicU32::new(60)), // 0.06
            ch2_duty: Arc::new(AtomicU32::new(2)),

            ch3_enabled: Arc::new(AtomicBool::new(false)),
            ch3_freq_millihz: Arc::new(AtomicU32::new(440_000)),
            ch3_amp_milli: Arc::new(AtomicU32::new(60)), // 0.06
            ch3_wave: Arc::new(std::array::from_fn(|_| AtomicU8::new(0))),
            ch3_trigger_seq: Arc::new(AtomicU32::new(0)), // 0
            
            ch4_enabled: Arc::new(AtomicBool::new(false)),
            ch4_freq_millihz: Arc::new(AtomicU32::new(440_000)),
            ch4_amp_milli: Arc::new(AtomicU32::new(60)), // 0.06
            ch4_sample_milli: Arc::new(AtomicU32::new(1000)), // 0.06
            ch4_trigger_seq: Arc::new(AtomicU32::new(0)), // 0
            ch4_nr43: Arc::new(AtomicU8::new(0)), // 0


            
            sound_panning_nr51: Arc::new(AtomicU8::new(0)),
        }
    }
}
