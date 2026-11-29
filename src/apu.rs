// this is the nes apu implementation! now techincally the apu is a part of the cpu thingy,
// but logically way different functions so that's why it's here! pretty complex operations hopefully emulated
// accurately enough!

use crate::emulator::Emulator;
use std::sync::atomic::Ordering;

const NOISE_PERIOD_LUT_NTSC: [u16; 16] = [
    4, 8, 16, 32, 64, 96, 128, 160, 202, 254, 380, 508, 762, 1016, 2034, 4068
];

const NOISE_PERIOD_LUT_PAL: [u16; 16] = [
    4, 8, 14, 30, 60, 88, 118, 148, 188, 236, 354, 472, 708, 944, 1890, 3778
];

const APU_CYCLE_LENGTH: u32 = 10000;

pub static SQUARE_LUT: [f32; 31] = {
    let mut lut = [0.0f32; 31];
    let mut i = 1;
    while i < 31 {
        lut[i] = (95.88 * 5000.0) / (8128.0 / (i as f32) + 100.0);
        i += 1;
    }
    lut
};

pub static TND_LUT: [f32; 32768] = {
    let mut lut = [0.0f32; 32768];
    let mut tri = 0;
    while tri < 16 {
        let mut noise = 0;
        while noise < 16 {
            let mut dmc = 0;
            while dmc < 128 {
                let tnd_output = (dmc as f32) + 2.7516713261 * (tri as f32) + 1.8493587125 * (noise as f32);
                let idx = (tri << 11) | (noise << 7) | dmc;
                if tnd_output > 0.0 {
                    lut[idx] = (159.79 * 5000.0) / (22638.0 / tnd_output + 100.0);
                } else {
                    lut[idx] = 0.0;
                }
                dmc += 1;
            }
            noise += 1;
        }
        tri += 1;
    }
    lut
};

impl Emulator {
    const SHIFT_TABLE_A: [u8; 12] = [8, 9, 0, 1, 11, 7, 4, 2, 10, 6, 5, 3];
    const SHIFT_TABLE_B: [u8; 12] = [1, 0, 9, 8, 2, 4, 7, 11, 3, 5, 6, 10];

    fn build_powerpad_data(s: u16, table: &[u8; 12]) -> u16 {
        let mut data: u16 = 0;
        for x in 0..12 {
            data |= (((s >> x) & 1) as u16) << table[x];
        }
        data
    }

    /// sweep periods
    pub fn pulse_target_period(&self, pulse_id: usize, current_period: u16, sweep_reg: u8) -> u16 {
        let shift = sweep_reg & 0x7;
        let negate = (sweep_reg & 0x8) != 0;
        let delta = current_period >> shift;
        if negate {
            if pulse_id == 1 {
                current_period.saturating_sub(delta).saturating_sub(1)
            } else {
                current_period.saturating_sub(delta)
            }
        } else {
            current_period.saturating_add(delta)
        }
    }

    pub fn mix_apu(&mut self) -> f32 {
        const PULSE_DUTY_TABLE: [[u8; 8]; 4] = [
            [0, 0, 0, 0, 0, 0, 0, 1],
            [0, 0, 0, 0, 0, 0, 1, 1],
            [0, 0, 0, 0, 1, 1, 1, 1],
            [1, 1, 1, 1, 1, 1, 0, 0],
        ];

        const TRIANGLE_TABLE: [u8; 32] = [
            15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0,
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15
        ];

        // --- pulse 1 ---
        let p1_current_period = (self.apu_register[2] as u16) | (((self.apu_register[3] & 0x7) as u16) << 8);
        let p1_target_period = self.pulse_target_period(1, p1_current_period, self.apu_register[1]);
        let p1_negate = (self.apu_register[1] & 0x08) != 0;
        let mut p1_duty = (self.apu_register[0] >> 6) as usize;
        if self.swap_duty_cycles {
            p1_duty = ((p1_duty & 2) >> 1) | ((p1_duty & 1) << 1);
        }
        let p1_active = self.apu_status_pulse1
            && self.apu_length_counter_pulse1 > 0
            && p1_current_period >= 8
            && (p1_negate || p1_target_period <= 0x7FF)
            && PULSE_DUTY_TABLE[p1_duty][self.pulse1_sequencer_step as usize] == 1;

        let p1_raw: u8 = if p1_active {
            if (self.apu_register[0] & 0x10) != 0 {
                self.apu_register[0] & 0xF
            } else {
                self.pulse1_envelope_decay_level
            }
        } else {
            0
        };

        // --- pulse 2 ---
        let p2_current_period = (self.apu_register[6] as u16) | (((self.apu_register[7] & 0x7) as u16) << 8);
        let p2_target_period = self.pulse_target_period(2, p2_current_period, self.apu_register[5]);
        let p2_negate = (self.apu_register[5] & 0x08) != 0;
        let mut p2_duty = (self.apu_register[4] >> 6) as usize;
        if self.swap_duty_cycles {
            p2_duty = ((p2_duty & 2) >> 1) | ((p2_duty & 1) << 1);
        }
        let p2_active = self.apu_status_pulse2
            && self.apu_length_counter_pulse2 > 0
            && p2_current_period >= 8
            && (p2_negate || p2_target_period <= 0x7FF)
            && PULSE_DUTY_TABLE[p2_duty][self.pulse2_sequencer_step as usize] == 1;

        let p2_raw: u8 = if p2_active {
            if (self.apu_register[4] & 0x10) != 0 {
                self.apu_register[4] & 0xF
            } else {
                self.pulse2_envelope_decay_level
            }
        } else {
            0
        };

        // --- triangle ---
        let tri_active = self.apu_length_counter_triangle > 0 && self.triangle_linear_counter > 0;
        let tri_raw: u8 = if tri_active {
            TRIANGLE_TABLE[self.triangle_sequencer_step as usize]
        } else {
            0
        };

        // --- noise ---
        let noise_active = self.apu_status_noise
            && self.apu_length_counter_noise > 0
            && (self.noise_shift_register & 1) == 0;

        let noise_raw: u8 = if noise_active {
            if (self.apu_register[0xC] & 0x10) != 0 {
                self.apu_register[0xC] & 0xF
            } else {
                self.noise_envelope_decay_level
            }
        } else {
            0
        };

        // --- dmc ---
        let dmc_raw: u8 = self.apu_dmc_output;

        if self.expansion_audio_type == crate::mapper::ExpansionAudioType::None
            && self.square1_volume == 1.0
            && self.square2_volume == 1.0
            && self.triangle_volume == 1.0
            && self.noise_volume == 1.0
            && self.pcm_volume == 1.0
        {
            let key = (p1_raw as u32)
                | ((p2_raw as u32) << 4)
                | ((tri_raw as u32) << 8)
                | ((noise_raw as u32) << 12)
                | ((dmc_raw as u32) << 16);
            if key == self.apu_last_mix_key {
                return self.apu_last_mix_value;
            }
            let square_idx = (p1_raw + p2_raw) as usize;
            let tnd_idx = ((tri_raw as usize) << 11) | ((noise_raw as usize) << 7) | (dmc_raw as usize);
            let out = SQUARE_LUT[square_idx] + TND_LUT[tnd_idx];
            self.apu_last_mix_key = key;
            self.apu_last_mix_value = out;
            return out;
        }

        let (square_volume, tnd_volume) = if self.square1_volume == 1.0
            && self.square2_volume == 1.0
            && self.triangle_volume == 1.0
            && self.noise_volume == 1.0
            && self.pcm_volume == 1.0
        {
            let square_idx = (p1_raw + p2_raw) as usize;
            let tnd_idx = ((tri_raw as usize) << 11) | ((noise_raw as usize) << 7) | (dmc_raw as usize);
            (
                SQUARE_LUT[square_idx],
                TND_LUT[tnd_idx],
            )
        } else {
            let p1_val = (p1_raw as f32) * self.square1_volume;
            let p2_val = (p2_raw as f32) * self.square2_volume;
            let tri_val = (tri_raw as f32) * self.triangle_volume;
            let noise_val = (noise_raw as f32) * self.noise_volume;
            let dmc_val = (dmc_raw as f32) * self.pcm_volume;

            let square_output = p1_val + p2_val;
            let tnd_output = dmc_val + 2.7516713261 * tri_val + 1.8493587125 * noise_val;

            let square_volume = if square_output > 0.0 {
                (95.88 * 5000.0) / (8128.0 / square_output + 100.0)
            } else {
                0.0
            };

            let tnd_volume = if tnd_output > 0.0 {
                (159.79 * 5000.0) / (22638.0 / tnd_output + 100.0)
            } else {
                0.0
            };

            (square_volume, tnd_volume)
        };

        let ext_mix = if self.expansion_audio_type == crate::mapper::ExpansionAudioType::None {
            0.0
        } else if let Some(cart) = &self.cart {
            let ext_val = cart.mapper_chip.audio_sample();
            match self.expansion_audio_type {
                crate::mapper::ExpansionAudioType::None => 0.0,
                crate::mapper::ExpansionAudioType::Fds => ext_val * 20.0 * self.fds_volume,
                crate::mapper::ExpansionAudioType::Mmc5 => ext_val * 43.0 * self.mmc5_volume,
                crate::mapper::ExpansionAudioType::Vrc6 => ext_val * 5.0 * self.vrc6_volume,
                crate::mapper::ExpansionAudioType::Vrc7 => ext_val * 1.0 * self.vrc7_volume,
                crate::mapper::ExpansionAudioType::Namco163 => ext_val * 20.0 * self.n163_volume,
                crate::mapper::ExpansionAudioType::Sunsoft5b => ext_val * 15.0 * self.sunsoft5b_volume,
                crate::mapper::ExpansionAudioType::Nsf => ext_val * self.expansion_volume,
                crate::mapper::ExpansionAudioType::Other => ext_val * 0.1 * 5000.0 * self.expansion_volume,
            }
        } else {
            0.0
        };

        square_volume + tnd_volume + ext_mix
    }

    // apu emulation every cpu cycle
    pub fn emulate_apu(&mut self) {
        if self.um6578_dma_busy > 0 {
            self.um6578_dma_busy -= 1;
        }
        // controller clocking
        if !self.apu_controller_ports_strobing {
            if self.controller1_shift_counter > 0 {
                self.controller1_shift_counter -= 1;
                if self.controller1_shift_counter == 0 {
                    self.controller_shift_register1 <<= 1;
                    if !(self.cart.as_ref().map_or(false, |c| c.is_vs_system) && self.controller1_type == crate::config::ControllerType::Zapper) {
                        self.controller_shift_register1 |= 1;
                    }
                }
            }
            if self.controller2_shift_counter > 0 {
                self.controller2_shift_counter -= 1;
                if self.controller2_shift_counter == 0 {
                    self.controller_shift_register2 <<= 1;
                    self.controller_shift_register2 |= 1;
                }
            }
        } else {
            self.controller1_shift_counter = 0;
            self.controller2_shift_counter = 0;
        }

        if !self.apu_put_cycle {
            // get cycle

            // controller strobing
            if self.apu_controller_ports_strobing {
                if !self.apu_controller_ports_strobed {
                    self.apu_controller_ports_strobed = true;
                    // vs system zapper
                    if self.controller1_type == crate::config::ControllerType::Zapper {
                        if self.cart.as_ref().map(|c| c.is_vs_system).unwrap_or(false) {
                            let mut zapper_bits = 0x08u8;
                            if self.zapper_check_hit() {
                                zapper_bits |= 0x02;
                            }
                            if self.zapper_trigger.load(Ordering::Relaxed) {
                                zapper_bits |= 0x01;
                            }
                            self.controller_port1.store(zapper_bits, Ordering::Relaxed);
                            self.controller_shift_register1 = zapper_bits;
                        }
                    }
                    if self.expansion_adapter_type == crate::config::ExpansionAdapterType::TwoPlayer {
                        self.controller_shift_register1 = self.controller_sampled(self.expansion_adapter_ports[0].load(Ordering::Relaxed));
                        self.controller_shift_register2 = self.controller_sampled(self.expansion_adapter_ports[1].load(Ordering::Relaxed));
                    } else if self.expansion_adapter_type == crate::config::ExpansionAdapterType::FourPlayer || self.expansion_adapter_type == crate::config::ExpansionAdapterType::HoriFourPlayer {
                        for p in 0..4usize {
                            self.expansion_adapter_shift_register[p] = self.controller_sampled(self.expansion_adapter_ports[p].load(Ordering::Relaxed));
                        }
                        self.fourscore_readbit[0] = 0;
                        self.fourscore_readbit[1] = 0;
                        self.controller_shift_register1 = self.controller_sampled(self.controller_port1.load(Ordering::Relaxed));
                        self.controller_shift_register2 = self.controller_sampled(self.controller_port2.load(Ordering::Relaxed));
                    } else if self.cart.as_ref().map(|c| c.is_vs_system).unwrap_or(false) {
                        let (p1, p2) = self.get_vs_controller_bytes();
                        if self.controller1_type != crate::config::ControllerType::Zapper {
                            self.controller_shift_register1 = self.controller_sampled(p1);
                        }
                        self.controller_shift_register2 = self.controller_sampled(p2);
                    } else {
                        self.controller_shift_register1 = self.controller_sampled(self.controller_port1.load(Ordering::Relaxed));
                        self.controller_shift_register2 = self.controller_sampled(self.controller_port2.load(Ordering::Relaxed));
                    }
                    // powerpad
                    {
                        let pp = self.powerpad_state.lock().unwrap();
                        if self.controller1_type == crate::config::ControllerType::PowerPadA || self.controller1_type == crate::config::ControllerType::PowerPadB {
                            let s = pp[0];
                            self.powerpad_shift_data[0] = if self.controller1_type == crate::config::ControllerType::PowerPadA {
                                Self::build_powerpad_data(s, &Self::SHIFT_TABLE_A)
                            } else {
                                Self::build_powerpad_data(s, &Self::SHIFT_TABLE_B)
                            };
                            self.powerpad_shift_count[0] = 0;
                        }
                        if self.controller2_type == crate::config::ControllerType::PowerPadA || self.controller2_type == crate::config::ControllerType::PowerPadB {
                            let s = pp[1];
                            self.powerpad_shift_data[1] = if self.controller2_type == crate::config::ControllerType::PowerPadA {
                                Self::build_powerpad_data(s, &Self::SHIFT_TABLE_A)
                            } else {
                                Self::build_powerpad_data(s, &Self::SHIFT_TABLE_B)
                            };
                            self.powerpad_shift_count[1] = 0;
                        }
                    }
                    if self.controller1_type == crate::config::ControllerType::SNESPad {
                        self.snes_readbit[0] = 0;
                    }
                    if self.controller2_type == crate::config::ControllerType::SNESPad {
                        self.snes_readbit[1] = 0;
                    }
                    if self.controller1_type == crate::config::ControllerType::SNESMouse {
                        self.snes_mouse_readbit[0] = 0;
                    }
                    if self.controller2_type == crate::config::ControllerType::SNESMouse {
                        self.snes_mouse_readbit[1] = 0;
                    }
                    if self.expansion_type == crate::config::ExpansionType::HoriTrack {
                        self.hori_track_readbit[0] = 0;
                        self.hori_track_readbit[1] = 0;
                    }
                    if self.expansion_type == crate::config::ExpansionType::BandaiHyperShot {
                        self.bandai_hyper_readbit[0] = 0;
                    }
                    if self.controller1_type == crate::config::ControllerType::VirtualBoy {
                        self.virtualboy_readbit[0] = 0;
                        let vb_lock = self.virtualboy_state.lock().unwrap();
                        self.virtualboy_state_buffer[0] = crate::config::build_vb_state(vb_lock[0]);
                        drop(vb_lock);
                    }
                    if self.controller2_type == crate::config::ControllerType::VirtualBoy {
                        self.virtualboy_readbit[1] = 0;
                        let vb_lock = self.virtualboy_state.lock().unwrap();
                        self.virtualboy_state_buffer[1] = crate::config::build_vb_state(vb_lock[1]);
                        drop(vb_lock);
                    }
                }
            } else {
                self.apu_controller_ports_strobed = false;
            }

            // clock channel timers
            self.apu_channel_timer_pulse1 = self.apu_channel_pulse1_sub();
            self.apu_channel_timer_pulse2 = self.apu_channel_pulse2_sub();
            // clock detailed oscillators on apu get cycles
            // pulse 1
            if self.pulse1_timer == 0 {
                let period = (self.apu_register[2] as u16) | (((self.apu_register[3] & 0x7) as u16) << 8);
                self.pulse1_timer = period;
                self.pulse1_sequencer_step = self.pulse1_sequencer_step.wrapping_sub(1) & 7;
            } else {
                self.pulse1_timer = self.pulse1_timer.saturating_sub(1);
            }

            // pulse 2
            if self.pulse2_timer == 0 {
                let period = (self.apu_register[6] as u16) | (((self.apu_register[7] & 0x7) as u16) << 8);
                self.pulse2_timer = period;
                self.pulse2_sequencer_step = self.pulse2_sequencer_step.wrapping_sub(1) & 7;
            } else {
                self.pulse2_timer = self.pulse2_timer.saturating_sub(1);
            }

            // dmc timer (9-bit LFSR, stepped once per APU get cycle)
            self.apu_dmc_step_lfsr();
            if self.cannot_run_dmc_dma_right_now > 0 {
                self.cannot_run_dmc_dma_right_now = self.cannot_run_dmc_dma_right_now.wrapping_sub(2);
            }
        } else {
            // put cycle
            if self.clearing_apu_frame_interrupt {
                self.clearing_apu_frame_interrupt = false;
                self.apu_status_frame_interrupt = false;
                self.irq_level_detector = false;
            }
            if self.dmc_dma_delay > 0 {
                self.dmc_dma_delay -= 1;
                if self.dmc_dma_delay == 0 && !self.do_dmc_dma {
                    self.do_dmc_dma = true;
                    self.dmc_dma_halt = true;
                    self.apu_dmc_shifter = self.apu_dmc_buffer;
                    self.apu_silent = false;
                }
            }
        }

        // delayed dmc $4015
        if self.apu_delayed_dmc_4015 > 0 {
            self.apu_delayed_dmc_4015 -= 1;
            if self.apu_delayed_dmc_4015 == 0 {
                self.apu_status_dmc = self.apu_status_delayed_dmc;
                if !self.apu_status_dmc {
                    self.apu_dmc_bytes_remaining = 0;
                }
            }
        }

        // clock triangle & noise oscillators (they clock on every cpu cycle)
        // triangle
        if self.triangle_timer == 0 {
            let period = (self.apu_register[0xA] as u16) | (((self.apu_register[0xB] & 0x7) as u16) << 8);
            self.triangle_timer = period;
            if self.apu_length_counter_triangle > 0 && self.triangle_linear_counter > 0 && period >= 2 {
                self.triangle_sequencer_step = (self.triangle_sequencer_step + 1) & 31;
            }
        } else {
            self.triangle_timer = self.triangle_timer.saturating_sub(1);
        }

        // noise
        if self.noise_timer == 0 {
            let rate_index = (self.apu_register[0xE] & 0xF) as usize;
            let period = if self.is_pal() { NOISE_PERIOD_LUT_PAL[rate_index] } else { NOISE_PERIOD_LUT_NTSC[rate_index] };
            self.noise_timer = period.saturating_sub(1);
            let mode = (self.apu_register[0xE] & 0x80) != 0;
            let feedback = (self.noise_shift_register & 1) ^ ((self.noise_shift_register >> (if mode { 6 } else { 1 })) & 1);
            self.noise_shift_register = (self.noise_shift_register >> 1) | (feedback << 14);
        } else {
            self.noise_timer = self.noise_timer.saturating_sub(1);
        }



        // frame counter reset
        if (self.apu_frame_counter_reset & 0x80) == 0 {
            self.apu_frame_counter_reset = self.apu_frame_counter_reset.wrapping_sub(1);
            if (self.apu_frame_counter_reset & 0x80) != 0 {
                self.apu_framecounter = 0;
            }
        }
        self.apu_framecounter = self.apu_framecounter.wrapping_add(1);

        // frame counter sequencer (ntsc vs pal vs dendy values)
        if self.is_dendy() {
            if self.apu_frame_counter_mode {
                // 5-step (Dendy)
                if self.apu_framecounter == 8866 {
                    self.apu_quarter_frame_clock = true;
                } else if self.apu_framecounter == 17732 {
                    self.apu_quarter_frame_clock = true; self.apu_half_frame_clock = true;
                } else if self.apu_framecounter == 26598 {
                    self.apu_quarter_frame_clock = true;
                } else if self.apu_framecounter == 44330 {
                    self.apu_quarter_frame_clock = true; self.apu_half_frame_clock = true;
                } else if self.apu_framecounter == 44331 {
                    self.apu_framecounter = 0;
                }
            } else {
                // 4-step (Dendy)
                if self.apu_framecounter == 8866 {
                    self.apu_quarter_frame_clock = true;
                } else if self.apu_framecounter == 17732 {
                    self.apu_quarter_frame_clock = true; self.apu_half_frame_clock = true;
                } else if self.apu_framecounter == 26598 {
                    self.apu_quarter_frame_clock = true;
                } else if self.apu_framecounter == 35464 {
                    self.apu_status_frame_interrupt = true;
                } else if self.apu_framecounter == 35465 {
                    self.apu_quarter_frame_clock = true;
                    self.apu_status_frame_interrupt = true;
                    self.irq_level_detector |= !self.apu_frame_counter_inhibit_irq;
                    self.apu_half_frame_clock = true;
                } else if self.apu_framecounter == 35466 {
                    self.apu_status_frame_interrupt = !self.apu_frame_counter_inhibit_irq;
                    self.irq_level_detector |= !self.apu_frame_counter_inhibit_irq;
                    self.apu_framecounter = 0;
                }
            }
        } else if self.is_pal() {
            if self.apu_frame_counter_mode {
                // 5-step (PAL)
                if self.apu_framecounter == 8313 {
                    self.apu_quarter_frame_clock = true;
                } else if self.apu_framecounter == 16627 {
                    self.apu_quarter_frame_clock = true; self.apu_half_frame_clock = true;
                } else if self.apu_framecounter == 24939 {
                    self.apu_quarter_frame_clock = true;
                } else if self.apu_framecounter == 41565 {
                    self.apu_quarter_frame_clock = true; self.apu_half_frame_clock = true;
                } else if self.apu_framecounter == 41566 {
                    self.apu_framecounter = 0;
                }
            } else {
                // 4-step (PAL)
                if self.apu_framecounter == 8313 {
                    self.apu_quarter_frame_clock = true;
                } else if self.apu_framecounter == 16627 {
                    self.apu_quarter_frame_clock = true; self.apu_half_frame_clock = true;
                } else if self.apu_framecounter == 24939 {
                    self.apu_quarter_frame_clock = true;
                } else if self.apu_framecounter == 33252 {
                    self.apu_status_frame_interrupt = true;
                } else if self.apu_framecounter == 33253 {
                    self.apu_quarter_frame_clock = true;
                    self.apu_status_frame_interrupt = true;
                    self.irq_level_detector |= !self.apu_frame_counter_inhibit_irq;
                    self.apu_half_frame_clock = true;
                } else if self.apu_framecounter == 33254 {
                    self.apu_status_frame_interrupt = !self.apu_frame_counter_inhibit_irq;
                    self.irq_level_detector |= !self.apu_frame_counter_inhibit_irq;
                    self.apu_framecounter = 0;
                }
            }
        } else {
            // NTSC
            if self.apu_frame_counter_mode {
                // 5-step (NTSC)
                if self.apu_framecounter == 7457 {
                    self.apu_quarter_frame_clock = true;
                } else if self.apu_framecounter == 14913 {
                    self.apu_quarter_frame_clock = true; self.apu_half_frame_clock = true;
                } else if self.apu_framecounter == 22371 {
                    self.apu_quarter_frame_clock = true;
                } else if self.apu_framecounter == 37281 {
                    self.apu_quarter_frame_clock = true; self.apu_half_frame_clock = true;
                } else if self.apu_framecounter == 37282 {
                    self.apu_framecounter = 0;
                }
            } else {
                // 4-step (NTSC)
                if self.apu_framecounter == 7457 {
                    self.apu_quarter_frame_clock = true;
                } else if self.apu_framecounter == 14913 {
                    self.apu_quarter_frame_clock = true; self.apu_half_frame_clock = true;
                } else if self.apu_framecounter == 22371 {
                    self.apu_quarter_frame_clock = true;
                } else if self.apu_framecounter == 29828 {
                    self.apu_status_frame_interrupt = true;
                } else if self.apu_framecounter == 29829 {
                    self.apu_quarter_frame_clock = true;
                    self.apu_status_frame_interrupt = true;
                    self.irq_level_detector |= !self.apu_frame_counter_inhibit_irq;
                    self.apu_half_frame_clock = true;
                } else if self.apu_framecounter == 29830 {
                    self.apu_status_frame_interrupt = !self.apu_frame_counter_inhibit_irq;
                    self.irq_level_detector |= !self.apu_frame_counter_inhibit_irq;
                    self.apu_framecounter = 0;
                }
            }
        }

        // quarter frame
        if self.apu_quarter_frame_clock {
            self.apu_quarter_frame_clock = false;
            if self.apu_envelope_start_flag {
                self.apu_envelope_start_flag = false;
                self.apu_envelope_decay_level = 15;
            } else {
                self.apu_envelope_divider_clock = true;
            }

            // pulse 1 envelope
            let p1_env_param = self.apu_register[0] & 0xF;
            let p1_loop = (self.apu_register[0] & 0x20) != 0;
            if self.pulse1_envelope_start_flag {
                self.pulse1_envelope_start_flag = false;
                self.pulse1_envelope_decay_level = 15;
                self.pulse1_envelope_divider = p1_env_param;
            } else {
                if self.pulse1_envelope_divider == 0 {
                    self.pulse1_envelope_divider = p1_env_param;
                    if self.pulse1_envelope_decay_level > 0 {
                        self.pulse1_envelope_decay_level -= 1;
                    } else if p1_loop {
                        self.pulse1_envelope_decay_level = 15;
                    }
                } else {
                    self.pulse1_envelope_divider = self.pulse1_envelope_divider.saturating_sub(1);
                }
            }

            // pulse 2 envelope
            let p2_env_param = self.apu_register[4] & 0xF;
            let p2_loop = (self.apu_register[4] & 0x20) != 0;
            if self.pulse2_envelope_start_flag {
                self.pulse2_envelope_start_flag = false;
                self.pulse2_envelope_decay_level = 15;
                self.pulse2_envelope_divider = p2_env_param;
            } else {
                if self.pulse2_envelope_divider == 0 {
                    self.pulse2_envelope_divider = p2_env_param;
                    if self.pulse2_envelope_decay_level > 0 {
                        self.pulse2_envelope_decay_level -= 1;
                    } else if p2_loop {
                        self.pulse2_envelope_decay_level = 15;
                    }
                } else {
                    self.pulse2_envelope_divider = self.pulse2_envelope_divider.saturating_sub(1);
                }
            }

            // noise envelope
            let noise_env_param = self.apu_register[0xC] & 0xF;
            let noise_loop = (self.apu_register[0xC] & 0x20) != 0;
            if self.noise_envelope_start_flag {
                self.noise_envelope_start_flag = false;
                self.noise_envelope_decay_level = 15;
                self.noise_envelope_divider = noise_env_param;
            } else {
                if self.noise_envelope_divider == 0 {
                    self.noise_envelope_divider = noise_env_param;
                    if self.noise_envelope_decay_level > 0 {
                        self.noise_envelope_decay_level -= 1;
                    } else if noise_loop {
                        self.noise_envelope_decay_level = 15;
                    }
                } else {
                    self.noise_envelope_divider = self.noise_envelope_divider.saturating_sub(1);
                }
            }

            // triangle linear counter
            let triangle_control = (self.apu_register[8] & 0x80) != 0;
            let triangle_reload_value = self.apu_register[8] & 0x7F;
            if self.triangle_linear_counter_reload_flag {
                self.triangle_linear_counter = triangle_reload_value;
            } else if self.triangle_linear_counter > 0 {
                self.triangle_linear_counter -= 1;
            }
            if !triangle_control {
                self.triangle_linear_counter_reload_flag = false;
            }
        }

        // half frame
        if self.apu_half_frame_clock {
            // length counter reload on half frame
            if self.apu_length_counter_reload_pulse1 && self.apu_length_counter_pulse1 == 0 {
                self.apu_length_counter_pulse1 = self.apu_length_counter_reload_value_pulse1;
            } else { self.apu_length_counter_reload_pulse1 = false; }
            if self.apu_length_counter_reload_pulse2 && self.apu_length_counter_pulse2 == 0 {
                self.apu_length_counter_pulse2 = self.apu_length_counter_reload_value_pulse2;
            } else { self.apu_length_counter_reload_pulse2 = false; }
            if self.apu_length_counter_reload_triangle && self.apu_length_counter_triangle == 0 {
                self.apu_length_counter_triangle = self.apu_length_counter_reload_value_triangle;
            } else { self.apu_length_counter_reload_triangle = false; }
            if self.apu_length_counter_reload_noise && self.apu_length_counter_noise == 0 {
                self.apu_length_counter_noise = self.apu_length_counter_reload_value_noise;
            } else { self.apu_length_counter_reload_noise = false; }

            self.apu_half_frame_clock = false;

            if !self.apu_status_pulse1 { self.apu_length_counter_pulse1 = 0; }
            if !self.apu_status_pulse2 { self.apu_length_counter_pulse2 = 0; }
            if !self.apu_status_triangle { self.apu_length_counter_triangle = 0; }
            if !self.apu_status_noise { self.apu_length_counter_noise = 0; }

            if self.apu_length_counter_pulse1 != 0 && !self.apu_length_counter_halt_pulse1 && !self.apu_length_counter_reload_pulse1 {
                self.apu_length_counter_pulse1 -= 1;
            }
            if self.apu_length_counter_pulse2 != 0 && !self.apu_length_counter_halt_pulse2 && !self.apu_length_counter_reload_pulse2 {
                self.apu_length_counter_pulse2 -= 1;
            }
            if self.apu_length_counter_triangle != 0 && !self.apu_length_counter_halt_triangle && !self.apu_length_counter_reload_triangle {
                self.apu_length_counter_triangle -= 1;
            }
            if self.apu_length_counter_noise != 0 && !self.apu_length_counter_halt_noise && !self.apu_length_counter_reload_noise {
                self.apu_length_counter_noise -= 1;
            }

            // pulse 1 sweep
            let p1_sweep_reg = self.apu_register[1];
            let p1_sweep_enabled = (p1_sweep_reg & 0x80) != 0;
            let p1_sweep_period = ((p1_sweep_reg >> 4) & 0x7) + 1;
            let p1_sweep_shift = p1_sweep_reg & 0x7;
            let p1_current_period = (self.apu_register[2] as u16) | (((self.apu_register[3] & 0x7) as u16) << 8);
            let p1_target_period = self.pulse_target_period(1, p1_current_period, p1_sweep_reg);

            self.pulse1_sweep_divider = self.pulse1_sweep_divider.wrapping_sub(1);
            if self.pulse1_sweep_divider == 0 {
                if p1_sweep_enabled && p1_sweep_shift > 0 && p1_current_period >= 8 && p1_target_period <= 0x7FF {
                    self.apu_register[2] = (p1_target_period & 0xFF) as u8;
                    self.apu_register[3] = (self.apu_register[3] & !0x7) | ((p1_target_period >> 8) & 0x7) as u8;
                    self.apu_channel_timer_pulse1 = (self.apu_channel_timer_pulse1 & !0x700) | (p1_target_period & 0x700);
                }
                self.pulse1_sweep_divider = p1_sweep_period;
            }

            if self.pulse1_sweep_reload {
                self.pulse1_sweep_divider = p1_sweep_period;
                self.pulse1_sweep_reload = false;
            }

            // pulse 2 sweep
            let p2_sweep_reg = self.apu_register[5];
            let p2_sweep_enabled = (p2_sweep_reg & 0x80) != 0;
            let p2_sweep_period = ((p2_sweep_reg >> 4) & 0x7) + 1;
            let p2_sweep_shift = p2_sweep_reg & 0x7;
            let p2_current_period = (self.apu_register[6] as u16) | (((self.apu_register[7] & 0x7) as u16) << 8);
            let p2_target_period = self.pulse_target_period(2, p2_current_period, p2_sweep_reg);

            self.pulse2_sweep_divider = self.pulse2_sweep_divider.wrapping_sub(1);
            if self.pulse2_sweep_divider == 0 {
                if p2_sweep_enabled && p2_sweep_shift > 0 && p2_current_period >= 8 && p2_target_period <= 0x7FF {
                    self.apu_register[6] = (p2_target_period & 0xFF) as u8;
                    self.apu_register[7] = (self.apu_register[7] & !0x7) | ((p2_target_period >> 8) & 0x7) as u8;
                    self.apu_channel_timer_pulse2 = (self.apu_channel_timer_pulse2 & !0x700) | (p2_target_period & 0x700);
                }
                self.pulse2_sweep_divider = p2_sweep_period;
            }

            if self.pulse2_sweep_reload {
                self.pulse2_sweep_divider = p2_sweep_period;
                self.pulse2_sweep_reload = false;
            }
        } else {
            // non-half-frame reload
            if self.apu_length_counter_reload_pulse1 { self.apu_length_counter_pulse1 = self.apu_length_counter_reload_value_pulse1; }
            if self.apu_length_counter_reload_pulse2 { self.apu_length_counter_pulse2 = self.apu_length_counter_reload_value_pulse2; }
            if self.apu_length_counter_reload_triangle { self.apu_length_counter_triangle = self.apu_length_counter_reload_value_triangle; }
            if self.apu_length_counter_reload_noise { self.apu_length_counter_noise = self.apu_length_counter_reload_value_noise; }
            self.apu_length_counter_reload_pulse1 = false;
            self.apu_length_counter_reload_pulse2 = false;
            self.apu_length_counter_reload_triangle = false;
            self.apu_length_counter_reload_noise = false;
        }

        // update halt flags from registers
        self.apu_length_counter_halt_pulse1 = (self.apu_register[0] & 0x20) != 0;
        self.apu_length_counter_halt_pulse2 = (self.apu_register[4] & 0x20) != 0;
        self.apu_length_counter_halt_triangle = (self.apu_register[8] & 0x80) != 0;
        self.apu_length_counter_halt_noise = (self.apu_register[0xC] & 0x20) != 0;

        let current_mix = self.mix_apu();
        if let Some(ref mut blip) = self.blip {
            let cur = (current_mix * 4.0) as i32;
            let delta = cur - self.audio_previous_output;
            self.audio_previous_output = cur;
            if delta != 0 {
                blip.add_delta(self.audio_frame_cycle, delta);
            }
        }
        self.audio_frame_cycle = self.audio_frame_cycle.wrapping_add(1);

        if self.audio_frame_cycle >= APU_CYCLE_LENGTH - 1 {
            self.flush_audio_frame();
        }
    }

    pub fn flush_audio_frame(&mut self) {
        let mut apu_out = std::mem::take(&mut self.apu_out_scratch);
        apu_out.clear();
        if let Some(ref mut blip) = self.blip {
            if self.audio_frame_cycle > 0 {
                blip.end_frame(self.audio_frame_cycle);
                self.audio_frame_cycle = 0;
            }

            let mut available = blip.samples_available();
            if available == 0 {
                self.apu_out_scratch = apu_out;
                return;
            }

            let mut samples = [0i32; 1024];
            while available > 0 {
                let to_read = available.min(samples.len());
                blip.read_samples(&mut samples[..to_read], to_read);
                available -= to_read;
                for &s in &samples[..to_read] {
                    let mut v = (s as f32 / 32767.0) * self.master_volume;
                    if v > 1.0 {
                        v = 1.0;
                    } else if v < -1.0 {
                        v = -1.0;
                    }
                    if self.audio_depth == 8 {
                        v = (v * 127.0).round() / 127.0;
                    }
                    apu_out.push(v);
                }
            }
        }

        let mut extra = std::mem::take(&mut self.apu_extra_scratch);
        extra.clear();
        if let Some(cart) = self.cart.as_mut() {
            cart.mapper_chip
                .extra_audio(&mut extra, apu_out.len(), self.audio_host_sample_rate as u32);
        }

        let nsf_vol = if self.is_nsf_cart {
            if let Some(ref mut player) = self.nsf_player {
                let v = if player.is_paused { 0.0 } else { player.current_volume };
                let mixed: Vec<f32> = (0..apu_out.len())
                    .map(|i| ((apu_out[i] + extra.get(i).copied().unwrap_or(0.0)) * v).clamp(-1.0, 1.0))
                    .collect();
                player.push_audio_samples(&mixed);
                v
            } else {
                1.0
            }
        } else {
            1.0
        };

        if self.audio_enabled {
            if let Some(ref buffer) = self.audio_buffer {
                let mut ring = buffer.lock().unwrap();
                for i in 0..apu_out.len() {
                    let s = (apu_out[i] + extra.get(i).copied().unwrap_or(0.0)) * nsf_vol;
                    ring.push(s.clamp(-1.0, 1.0));
                }
            }
        }
        self.apu_out_scratch = apu_out;
        self.apu_extra_scratch = extra;
    }

    fn apu_dmc_step_lfsr(&mut self) {
        let lfsr = self.apu_dmc_lfsr;
        let b0 = (lfsr & 1) != 0;
        let b4 = (lfsr & 16) != 0;
        let zero = lfsr == 0;
        let expired = lfsr == 1;
        let shift_in = !((b0 && b4) || !(b0 || b4 || zero));

        if expired {
            self.apu_dmc_lfsr = if self.is_pal() {
                crate::bus::APU_DMC_RATE_LFSR_LUT_PAL[self.apu_dmc_rate4 as usize]
            } else {
                crate::bus::APU_DMC_RATE_LFSR_LUT_NTSC[self.apu_dmc_rate4 as usize]
            };
            self.apu_dmc_step_sample();
        } else {
            self.apu_dmc_lfsr = (lfsr >> 1) | if shift_in { 0x100 } else { 0 };
        }
    }

    fn apu_dmc_step_sample(&mut self) {
        if !self.apu_silent {
            self.dpcm_up = (self.apu_dmc_shifter & 1) == 1;
            if self.dpcm_up {
                if self.apu_dmc_output <= 125 {
                    self.apu_dmc_output += 2;
                }
            } else if self.apu_dmc_output >= 2 {
                self.apu_dmc_output -= 2;
            }
        }
        self.apu_dmc_shifter >>= 1;
        self.apu_dmc_shifter_bits_remaining -= 1;
        if self.apu_dmc_shifter_bits_remaining == 0 {
            self.apu_dmc_shifter_bits_remaining = 8;
            if self.apu_dmc_bytes_remaining > 0 || self.apu_set_implicit_abort_dmc_4015 {
                if !self.do_dmc_dma && self.cannot_run_dmc_dma_right_now != 2 {
                    self.do_dmc_dma = true;
                    self.dmc_dma_halt = true;
                }
                if self.apu_set_implicit_abort_dmc_4015 {
                    self.apu_implicit_abort_dmc_4015 = true;
                    self.apu_set_implicit_abort_dmc_4015 = false;
                }
                self.apu_dmc_shifter = self.apu_dmc_buffer;
                self.apu_silent = false;
            } else {
                self.apu_silent = true;
            }
        }
    }

fn apu_channel_pulse1_sub(&self) -> u16 {
        self.apu_channel_timer_pulse1.wrapping_sub(1)
    }

    fn apu_channel_pulse2_sub(&self) -> u16 {
        self.apu_channel_timer_pulse2.wrapping_sub(1)
    }
}