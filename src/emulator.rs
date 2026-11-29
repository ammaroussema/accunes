// the heart of this nes emulator, handles basically every component interacting with the other and itself

use crate::cartridge::Cartridge;
use crate::config;
use crate::region::{Region, TvSystem};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

#[derive(Clone, Copy, Default)]
pub struct Vt369SpriteEntry {
    pub data: [u8; 16],
    pub start_x: i16,
    pub priority: bool,
    pub sprite0: bool,
}

#[derive(Clone, Copy)]
pub struct Vt369SpriteHiEntry {
    pub data_even: [u8; 64],
    pub data_odd: [u8; 64],
    pub start_x: i16,
    pub mask_x: i16,
    pub sprite0: bool,
}

impl Default for Vt369SpriteHiEntry {
    fn default() -> Self {
        Self {
            data_even: [0u8; 64],
            data_odd: [0u8; 64],
            start_x: 0,
            mask_x: 0,
            sprite0: false,
        }
    }
}

// so of course it'd only make sense for this to start with a massive struct with like thousands of public variable declarations!!

pub struct Emulator {
    pub cart: Option<Cartridge>,

    pub ppu_clock: u8,
    pub cpu_clock: u8,

    pub program_counter: u16,
    pub stack_pointer: u8,
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub h: u8,
    pub ignore_h: bool,
    pub data_bus: u8,
    pub internal_bus: u8,
    pub address_bus: u16,
    pub special_bus: u8,
    pub dl: u8,
    pub op_code: u8,
    pub operation_cycle: u8,
    pub temporary_address: u16,
    pub total_cycles: u64,

    pub flag_carry: bool,
    pub flag_zero: bool,
    pub flag_interrupt: bool,
    pub flag_decimal: bool,
    pub flag_overflow: bool,
    pub flag_negative: bool,

    pub cpu_read: bool,
    pub do_brk: bool,
    pub do_nmi: bool,
    pub do_irq: bool,
    pub do_reset: bool,
    pub fix_high_byte: bool,

    pub do_oam_dma: bool,
    pub first_cycle_of_oam_dma: bool,
    pub do_dmc_dma: bool,
    pub dmc_dma_delay: u8,
    pub cannot_run_dmc_dma_right_now: u8,
    pub dma_page: u8,
    pub dma_address: u8,
    pub oam_dma_aligned: bool,
    pub oam_dma_halt: bool,
    pub dmc_dma_halt: bool,
    pub oam_internal_bus: u8,
    pub breakpoints: Vec<u16>,
    pub step_over_target: Option<u16>,
    pub step_out: bool,
    pub breakpoint_hit: bool,

    pub nmi_pins_signal: bool,
    pub nmi_previous_pins_signal: bool,
    pub irq_level_detector: bool,
    pub nmi_line: bool,
    pub irq_line: bool,

    pub ram: [u8; 0x2000],
    pub cpu_ram_mask: u16,
    pub um6578_extra_ram: [u8; 0x800],
    pub um6578_vram: [[u8; 0x400]; 0xA],
    pub um6578_chr_ram: [u8; 0x8000],
    pub um6578_reg2008: u8,
    pub um6578_color_mask: u8,
    pub um6578_dma_control: u8,
    pub um6578_dma_page: u8,
    pub um6578_dma_source: u16,
    pub um6578_dma_target: u16,
    pub um6578_dma_length: u16,
    pub um6578_dma_busy: u32,
    pub um6578_nt_tile_byte: u8,
    pub um6578_nt_attr_byte: u8,
    pub um6578_bg_palette: u8,
    pub um6578_bg_palette_lo: u8,
    pub vram: [u8; 0x800],
    pub oam: [u8; 0x100],
    pub oam2: [u8; 32],
    pub palette_ram: [u8; 0x400],

    pub ppu_bus: u8,
    pub ppu_bus_decay: [i32; 8],
    pub ppu_bus_decay_countdown: i32,
    pub ppu_oam_address: u8,
    pub ppu_status_vblank: bool,
    pub ppu_status_sprite_zero_hit: bool,
    pub ppu_status_sprite_zero_hit_delayed: bool,
    pub ppu_status_sprite_overflow: bool,
    pub ppu_status_sprite_overflow_delayed: bool,
    pub ppu_status_pending_sprite_zero_hit: bool,
    pub ppu_status_pending_sprite_zero_hit2: bool,
    pub ppu_pending_vblank: bool,
    pub ppu_vset: bool,
    pub ppu_vset_latch1: bool,
    pub ppu_vset_latch2: bool,
    pub ppu_read_2002: bool,

    pub ppu_v: u16,
    pub ppu_t: u16,
    pub ppu_fine_x_scroll: u8,
    pub ppu_addr_latch: bool,
    pub ppu_control_increment_mode_32: bool,
    pub ppu_control_nmi_enabled: bool,
    pub ppu_sprite_x16: bool,
    pub ppu_pattern_select_sprites: bool,
    pub ppu_pattern_select_background: bool,

    pub ppu_scanline: u16,
    pub ppu_dot: u16,
    pub ppu_odd_frame: bool,
    pub ppu_address_bus: u16,
    pub ppu_ale: bool,
    pub ppu_octal_latch: u8,
    pub ppu_read_buffer: u8,
    pub ppu_reset: bool,

    pub ppu_mask_greyscale: bool,
    pub ppu_mask_8px_show_background: bool,
    pub ppu_mask_8px_show_sprites: bool,
    pub ppu_mask_show_background: bool,
    pub ppu_mask_show_sprites: bool,
    pub ppu_mask_emphasize_red: bool,
    pub ppu_mask_emphasize_green: bool,
    pub ppu_mask_emphasize_blue: bool,
    pub ppu_mask_show_background_instant: bool,
    pub ppu_mask_show_sprites_instant: bool,
    pub ppu_mask_show_background_delayed: bool,
    pub ppu_mask_show_sprites_delayed: bool,
    pub render_background_enabled: bool,
    pub render_sprites_enabled: bool,

    pub ppu_bg_pattern_sr_l: u16,
    pub ppu_bg_pattern_sr_h: u16,
    pub ppu_bg_pattern_sr_l2: u16,
    pub ppu_bg_pattern_sr_h2: u16,
    pub ppu_bg_attr_sr_l: u16,
    pub ppu_bg_attr_sr_h: u16,
    pub ppu_attr_latch_register: u8,
    pub ppu_low_bit_plane: u8,
    pub ppu_high_bit_plane: u8,
    pub ppu_low_bit_plane_hi: u8,
    pub ppu_high_bit_plane_hi: u8,
    pub ppu_attribute: u8,
    pub ppu_onebus_eva: u16,
    pub ppu_onebus_chr: crate::mappers::one_bus::OneBusChrCtx,
    pub vt369_tile_data: [u8; 272],
    pub vt369_tile_data_even: [u8; 272 * 2],
    pub vt369_tile_data_odd: [u8; 272 * 2],
    pub vt369_pat_addr: usize,
    pub vt369_nt_byte: u8,
    pub vt369_sprite_buf: [Vt369SpriteEntry; 64],
    pub vt369_sprite_buf_hi: [Vt369SpriteHiEntry; 64],
    pub vt369_sprite_count: u8,
    pub vt369_sprite_count_hi: u8,
    pub vt369_sprite_ram: [u8; 512],
    pub vt369_spr_addr_high: u8,
    pub vt369_dma_target_addr: u16,

    pub ppu_sprite_sr_l: [u8; 8],
    pub ppu_sprite_sr_h: [u8; 8],
    pub ppu_sprite_sr_l2: [u8; 8],
    pub ppu_sprite_sr_h2: [u8; 8],
    pub ppu_sprite_attribute: [u8; 8],
    pub ppu_sprite_pattern: [u8; 8],
    pub ppu_sprite_x_position: [u8; 8],
    pub ppu_sprite_y_position: [u8; 8],
    pub ppu_sprite_shifter_counter: [u8; 8],
    pub ppu_sprite_pattern_l: u8,
    pub ppu_sprite_pattern_h: u8,
    pub ppu_sprite_pattern_l2: u8,
    pub ppu_sprite_pattern_h2: u8,
    pub ppu_next_scanline_contains_sprite_zero: bool,
    pub ppu_current_scanline_contains_sprite_zero: bool,
    pub ppu_can_detect_sprite_zero_hit: bool,

    pub vs_ppu_variant: u8,

    pub oam2_address: u8,
    pub secondary_oam_full: bool,
    pub oam2_reset_signal: u8,
    pub sprite_evaluation_tick: u8,
    pub oam_address_overflowed_during_sprite_evaluation: bool,
    pub ppu_oam_latch: u8,
    pub ppu_oam_buffer: u8,
    pub ppu_oam_read_latch: u8,
    pub ppu_render_temp: u8,

    pub in_range_check: u16,
    pub nine_objects_on_this_scanline: bool,
    pub ppu_oam_corruption_rendering_disabled_out_of_vblank: bool,
    pub ppu_oam_corruption_rendering_disabled_out_of_vblank_instant: bool,

    pub ppu_v_register_changed_out_of_vblank: bool,
    pub ppu_pending_oam_corruption: bool,
    pub ppu_oam_corruption_index: u8,
    pub ppu_oam_corruption_rendering_enabled_out_of_vblank: bool,
    pub ppu_oam_evaluation_corruption_odd_cycle: bool,
    pub ppu_oam_evaluation_object_in_range: bool,
    pub ppu_oam_evaluation_object_in_x_range: bool,
    pub ppu_palette_corruption_rendering_disabled_out_of_vblank: bool,
    pub oam_corrupted_on_odd_cycle: bool,

    pub ppu_update_2006_delay: u8,
    pub ppu_update_2005_delay: u8,
    pub ppu_update_2001_delay: u8,
    pub ppu_update_2001_oam_corruption_delay: u8,
    pub ppu_update_2001_emphasis_bits_delay: u8,
    pub ppu_update_2005_value: u8,
    pub ppu_update_2001_value: u8,
    pub ppu_update_2006_value: u16,
    pub ppu_update_2006_value_temp: u16,
    pub ppu_was_rendering_before_2001_write: bool,

    pub ppu_2007_read: bool, pub ppu_2007_read_sr: bool,
    pub ppu_2007_read_latches: [bool; 5],
    pub ppu_2007_pd_rb: bool, pub ppu_2007_read_ale: bool,
    pub ppu_2007_read_h0_latch: bool, pub ppu_2007_read_xrb: bool,
    pub ppu_read: bool,
    pub ppu_2007_write: bool, pub ppu_2007_write_sr: bool,
    pub ppu_2007_write_latches: [bool; 5],
    pub ppu_2007_db_par: bool,
    pub ppu_2007_write_ale: bool,
    pub ppu_2007_tstep_latch: bool,
    pub ppu_2007_tstep: bool,
    pub ppu_2007_blnk_latch: bool,
    pub ppu_2007_palette_ram_enable: bool,
    pub ppu_2007_write_data: u8,
    pub ppu_write: bool,
    pub ppu_pattern_address_register_nt: u16,
    pub ppu_pattern_address_register_at: u16,
    pub ppu_pattern_address_register_chr: u16,
    pub ppu_commit_nametable_fetch: bool,
    pub ppu_commit_attribute_fetch: bool,
    pub ppu_commit_pattern_low_fetch: bool,
    pub ppu_commit_pattern_high_fetch: bool,

    pub ppu_a12_prev: bool,
    pub copy_v: bool,
    pub skipped_pre_render_dot_341: bool,

    pub dot_color: u8,
    pub prev_dot_color: u8,
    pub prev_prev_dot_color: u8,
    pub prev_prev_prev_dot_color: u8,
    pub dot_color_rgb: u32,
    pub prev_dot_color_rgb: u32,
    pub prev_prev_dot_color_rgb: u32,
    pub prev_prev_prev_dot_color_rgb: u32,
    pub palette_ram_address: u8,
    pub this_dot_read_from_palette_ram: bool,

    pub apu_alignment: u8,
    pub apu_put_cycle: bool,
    pub apu_status_dmc_interrupt: bool,
    pub apu_status_frame_interrupt: bool,
    pub apu_status_dmc: bool,
    pub apu_status_delayed_dmc: bool,
    pub apu_status_noise: bool,
    pub apu_status_triangle: bool,
    pub apu_status_pulse2: bool,
    pub apu_status_pulse1: bool,
    pub clearing_apu_frame_interrupt: bool,

    pub apu_delayed_dmc_4015: u8,
    pub apu_implicit_abort_dmc_4015: bool,
    pub apu_set_implicit_abort_dmc_4015: bool,

    pub apu_register: [u8; 0x10],
    pub apu_frame_counter_mode: bool,
    pub apu_frame_counter_inhibit_irq: bool,
    pub apu_frame_counter_reset: u8,
    pub apu_framecounter: u16,
    pub apu_quarter_frame_clock: bool,
    pub apu_half_frame_clock: bool,

    pub apu_envelope_start_flag: bool,
    pub apu_envelope_divider_clock: bool,
    pub apu_envelope_decay_level: u8,

    pub apu_length_counter_pulse1: u8,
    pub apu_length_counter_pulse2: u8,
    pub apu_length_counter_triangle: u8,
    pub apu_length_counter_noise: u8,
    pub apu_length_counter_halt_pulse1: bool,
    pub apu_length_counter_halt_pulse2: bool,
    pub apu_length_counter_halt_triangle: bool,
    pub apu_length_counter_halt_noise: bool,
    pub apu_length_counter_reload_pulse1: bool,
    pub apu_length_counter_reload_pulse2: bool,
    pub apu_length_counter_reload_triangle: bool,
    pub apu_length_counter_reload_noise: bool,
    pub apu_length_counter_reload_value_pulse1: u8,
    pub apu_length_counter_reload_value_pulse2: u8,
    pub apu_length_counter_reload_value_triangle: u8,
    pub apu_length_counter_reload_value_noise: u8,

    pub apu_channel_timer_pulse1: u16,
    pub apu_channel_timer_pulse2: u16,
    pub apu_channel_timer_triangle: u16,
    pub apu_channel_timer_noise: u16,
    pub apu_channel_timer_dmc: u16,
    pub apu_dmc_lfsr: u16,
    pub apu_dmc_rate4: u8,

    pub apu_dmc_enable_irq: bool,
    pub apu_dmc_loop: bool,
    pub apu_dmc_rate: u16,
    pub apu_dmc_output: u8,
    pub apu_dmc_sample_address: u16,
    pub apu_dmc_sample_length: u16,
    pub apu_dmc_bytes_remaining: u16,
    pub apu_dmc_buffer: u8,
    pub apu_dmc_address_counter: u16,
    pub apu_dmc_shifter: u8,
    pub apu_dmc_shifter_bits_remaining: u8,
    pub dpcm_up: bool,
    pub apu_silent: bool,

        pub audio_buffer: Option<std::sync::Arc<std::sync::Mutex<crate::audio::AudioRingBuffer>>>,
    pub audio_cycles_accumulator: f64,
    pub audio_sample_accumulator: f32,
    pub audio_sample_count: f32,
    pub audio_host_sample_rate: f64,
    pub blip: Option<crate::blip::BlipBuf>,
    pub audio_frame_cycle: u32,
    pub audio_previous_output: i32,

    pub master_volume: f32,
    pub square1_volume: f32,
    pub square2_volume: f32,
    pub triangle_volume: f32,
    pub noise_volume: f32,
    pub pcm_volume: f32,
    pub expansion_volume: f32,
    pub fds_volume: f32,
    pub mmc5_volume: f32,
    pub vrc6_volume: f32,
    pub vrc7_volume: f32,
    pub n163_volume: f32,
    pub sunsoft5b_volume: f32,
    pub audio_enabled: bool,
    pub audio_depth: u8,
    pub swap_duty_cycles: bool,

    pub filter_lp_alpha: f32,
    pub filter_lp_prev_out: f32,
    pub filter_hp1_alpha: f32,
    pub filter_hp1_prev_in: f32,
    pub filter_hp1_prev_out: f32,
    pub filter_hp2_alpha: f32,
    pub filter_hp2_prev_in: f32,
    pub filter_hp2_prev_out: f32,

    pub pulse1_timer: u16,
    pub pulse1_sequencer_step: u8,
    pub pulse1_envelope_divider: u8,
    pub pulse1_envelope_decay_level: u8,
    pub pulse1_envelope_start_flag: bool,
    pub pulse1_sweep_divider: u8,
    pub pulse1_sweep_reload: bool,

    pub pulse2_timer: u16,
    pub pulse2_sequencer_step: u8,
    pub pulse2_envelope_divider: u8,
    pub pulse2_envelope_decay_level: u8,
    pub pulse2_envelope_start_flag: bool,
    pub pulse2_sweep_divider: u8,
    pub pulse2_sweep_reload: bool,

    pub triangle_timer: u16,
    pub triangle_sequencer_step: u8,
    pub triangle_linear_counter: u8,
    pub triangle_linear_counter_reload_flag: bool,

    pub noise_timer: u16,
    pub noise_shift_register: u16,
    pub noise_envelope_divider: u8,
    pub noise_envelope_decay_level: u8,
    pub noise_envelope_start_flag: bool,


    pub apu_controller_ports_strobing: bool,
    pub apu_controller_ports_strobed: bool,
    pub controller_port1: Arc<AtomicU8>,
    pub controller_port2: Arc<AtomicU8>,
    pub autofire_enabled: Arc<AtomicBool>,
    pub rapid_alternator: bool,
    pub controller_shift_register1: u8,
    pub controller_shift_register2: u8,
    pub controller1_shift_counter: u8,
    pub controller2_shift_counter: u8,
    pub data_pins_are_not_floating: bool,

    pub zapper_x: Arc<Mutex<f32>>,
    pub zapper_y: Arc<Mutex<f32>>,
    pub zapper_trigger: Arc<AtomicBool>,
    pub zapper_bogo: Arc<AtomicU8>,
    pub expansion_zapper_trigger: Arc<AtomicBool>,
    pub oeka_click: Arc<AtomicBool>,
    pub oeka_strobe: bool,
    pub oeka_shift: bool,
    pub oeka_state_buffer: u32,
    pub family_trainer_state: Arc<Mutex<[u8; 12]>>,
    pub family_trainer_ignore_rows: u8,
    pub hyper_shot_state: Arc<Mutex<[u8; 4]>>,
    pub hyper_shot_enable_p1: bool,
    pub hyper_shot_enable_p2: bool,
    pub bandai_hyper_state: [u32; 2],
    pub bandai_hyper_readbit: [u8; 2],
    pub bandai_hyper_buttons: Arc<Mutex<[u8; 9]>>,
    pub turbo_file_data: [u8; 0x2000],
    pub turbo_file_position: u16,
    pub turbo_file_last_write: u8,
    pub battle_box_data: [u8; 0x200],
    pub battle_box_last_write: u8,
    pub battle_box_address: u8,
    pub battle_box_chip_select: u8,
    pub battle_box_output: u8,
    pub battle_box_write_enabled: bool,
    pub battle_box_input_bit_position: u8,
    pub battle_box_input_data: u16,
    pub battle_box_is_write: bool,
    pub battle_box_is_read: bool,
    pub family_basic_state: Arc<Mutex<[u8; 72]>>,
    pub family_basic_row: u8,
    pub family_basic_column: u8,
    pub family_basic_enabled: bool,
    pub party_tap_state: Arc<Mutex<[u8; 6]>>,
    pub party_tap_buffer: u8,
    pub party_tap_read_count: u8,
    pub party_tap_strobe: bool,
    pub pachinko_state: Arc<Mutex<[u8; 10]>>,
    pub pachinko_analog: u8,
    pub pachinko_buffer: u16,
    pub pachinko_strobe: bool,
    pub punching_bag_state: Arc<Mutex<[u8; 8]>>,
    pub punching_bag_selected_sensors: u8,
    pub jissen_mahjong_state: Arc<Mutex<[u8; 21]>>,
    pub jissen_mahjong_row: u8,
    pub jissen_mahjong_state_buffer: u32,
    pub jissen_mahjong_strobe: bool,
    pub subor_keyboard_state: Arc<Mutex<[u8; 104]>>,
    pub subor_keyboard_row: u8,
    pub subor_keyboard_column: u8,
    pub subor_keyboard_enabled: bool,
    pub pec586_keyboard_state: Arc<Mutex<[u8; 104]>>,
    pub pec586_kspos: u8,
    pub pec586_ksindex: u8,
    pub pec586_kstrobe: u8,
    pub bit79_keyboard_state: Arc<Mutex<[u8; 104]>>,
    pub bit79_keyboard_row: u8,
    pub bit79_keyboard_column: u8,
    pub bit79_keyboard_strobe: u8,
    pub keda_keyboard_state: Arc<Mutex<[u8; 104]>>,
    pub keda_keyboard_row: u8,
    pub keda_keyboard_column: u8,
    pub keda_keyboard_strobe: u8,
    pub kingwon_keyboard_state: Arc<Mutex<[u8; 104]>>,
    pub kingwon_keyboard_row: u8,
    pub kingwon_keyboard_column: u8,
    pub kingwon_keyboard_bits: u8,
    pub zecheng_keyboard_bits1: u8,
    pub zecheng_keyboard_bits2: u8,
    pub zecheng_keyboard_strobe: bool,
    pub zecheng_keyboard_buttons: Arc<Mutex<u8>>,
    pub zecheng_keyboard_keys: Arc<Mutex<u8>>,
    pub zecheng_keyboard_dx: Arc<Mutex<i32>>,
    pub zecheng_keyboard_dy: Arc<Mutex<i32>>,
    pub quiz_king_buttons: Arc<Mutex<[u8; 6]>>,
    pub quiz_king_data_r: u8,
    pub quiz_king_funky_mode: bool,
    pub quiz_king_strobe: bool,
    pub top_rider_buttons: Arc<Mutex<[u8; 8]>>,
    pub top_rider_bs: u32,
    pub top_rider_bss: u32,
    pub top_rider_boop: u32,
    pub fami_net_sys_buttons: Arc<Mutex<[u8; 24]>>,
    pub fami_net_sys_data: u32,
    pub fami_net_sys_readbit: u8,
    pub fami_net_sys_prev_strobe: bool,
    pub city_patrolman_input: Arc<Mutex<[u8; 4]>>,
    pub city_patrolman_strobe: u8,
    pub city_patrolman_time_out: u32,
    pub city_patrolman_shift_reg: u32,
    pub moguraa_buttons: Arc<Mutex<[u8; 12]>>,
    pub moguraa_bits: u16,
    pub moguraa_sel: u8,
    pub sharpc1_tape_state: u8,
    pub sharpc1_tape_data: Vec<u8>,
    pub sharpc1_tape_bits: u32,
    pub sharpc1_tape_position: u32,
    pub sharpc1_tape_level: bool,
    pub sharpc1_tape_file_format: u8,
    pub sharpc1_tape_path: Option<std::path::PathBuf>,
    pub golden_nugget_buttons: Arc<Mutex<[u8; 11]>>,
    pub golden_nugget_strobe: u8,
    pub golden_nugget_shift: u8,
    pub abl_pinball_buttons: Arc<Mutex<[u8; 6]>>,
    pub abl_pinball_wheel: Arc<Mutex<i32>>,
    pub abl_pinball_count: i16,
    pub abl_pinball_plunger: i16,
    pub abl_pinball_plunger_reset_count: i32,
    pub tv_pump_buttons: Arc<Mutex<[u8; 6]>>,
    pub triface_mahjong_buttons: Arc<Mutex<[u8; 22]>>,
    pub triface_mahjong_column: u8,
    pub triface_mahjong_row: u8,
    pub triface_mahjong_keys: [u8; 10],
    pub mahjong_gekitou_buttons: Arc<Mutex<[u8; 22]>>,
    pub mahjong_gekitou_bits: u8,
    pub mahjong_gekitou_bit_ptr: u8,
    pub mahjong_gekitou_strobe: u8,
    pub master_cycle_counter: u64,
    pub barcode_battler_stream: [u8; 200],
    pub barcode_battler_insert_cycle: u64,
    pub barcode_battler_active: bool,
    pub famicom_mic: Arc<AtomicBool>,
    pub paddle_x: Arc<Mutex<[u8; 3]>>,
    pub paddle_button: Arc<Mutex<[bool; 3]>>,
    pub paddle_readbit: [u8; 3],
    pub powerpad_state: Arc<Mutex<[u16; 2]>>,
    pub powerpad_shift_data: [u16; 2],
    pub powerpad_shift_count: [u8; 2],
    pub snes_state: Arc<Mutex<[u16; 2]>>,
    pub snes_readbit: [u8; 2],
    pub snes_mouse_state: [u32; 2],
    pub snes_mouse_readbit: [u8; 2],
    pub snes_mouse_delta_x: Arc<Mutex<[f32; 2]>>,
    pub snes_mouse_delta_y: Arc<Mutex<[f32; 2]>>,
    pub snes_mouse_buttons: Arc<Mutex<[u8; 2]>>,
    pub subor_mouse_buttons: Arc<Mutex<[u8; 2]>>,
    pub subor_mouse_dx: Arc<Mutex<[i32; 2]>>,
    pub subor_mouse_dy: Arc<Mutex<[i32; 2]>>,
    pub subor_mouse_latch: [u8; 2],
    pub hori_track_state: [u32; 2],
    pub hori_track_dx: Arc<Mutex<[f32; 2]>>,
    pub hori_track_dy: Arc<Mutex<[f32; 2]>>,
    pub hori_track_readbit: [u8; 2],
    pub yuxing_mouse_bits: [VecDeque<bool>; 2],
    pub yuxing_mouse_port: [u8; 2],
    pub yuxing_mouse_x_mov: [i32; 2],
    pub yuxing_mouse_y_mov: [i32; 2],
    pub yuxing_mouse_delta_x: Arc<Mutex<[f32; 2]>>,
    pub yuxing_mouse_delta_y: Arc<Mutex<[f32; 2]>>,
    pub yuxing_mouse_buttons: Arc<Mutex<[u8; 2]>>,
    pub belsonic_mouse_bits: [u32; 2],
    pub belsonic_mouse_bitptr: [u8; 2],
    pub belsonic_mouse_strobe: [u8; 2],
    pub belsonic_mouse_byte_num: [u8; 2],
    pub belsonic_mouse_x_mov: [i32; 2],
    pub belsonic_mouse_y_mov: [i32; 2],
    pub belsonic_mouse_delta_x: Arc<Mutex<[f32; 2]>>,
    pub belsonic_mouse_delta_y: Arc<Mutex<[f32; 2]>>,
    pub belsonic_mouse_buttons: Arc<Mutex<[u8; 2]>>,
    pub megabook_mouse_bits: [u32; 2],
    pub megabook_mouse_bitptr: [u8; 2],
    pub megabook_mouse_strobe: [u8; 2],
    pub megabook_mouse_byte_num: [u8; 2],
    pub megabook_mouse_x_mov: [i32; 2],
    pub megabook_mouse_y_mov: [i32; 2],
    pub megabook_mouse_delta_x: Arc<Mutex<[f32; 2]>>,
    pub megabook_mouse_delta_y: Arc<Mutex<[f32; 2]>>,
    pub megabook_mouse_buttons: Arc<Mutex<[u8; 2]>>,
    pub ps2_mouse_port: [crate::ps2_device_port::Ps2DevicePort; 2],
    pub ps2_mouse_x_delta: [i32; 2],
    pub ps2_mouse_y_delta: [i32; 2],
    pub ps2_mouse_buttons: [u8; 2],
    pub ps2_mouse_direction: [bool; 2],
    pub ps2_mouse_delta_x: Arc<Mutex<[f32; 2]>>,
    pub ps2_mouse_delta_y: Arc<Mutex<[f32; 2]>>,
    pub ps2_mouse_acc_buttons: Arc<Mutex<[u8; 2]>>,

    pub controller_port3: Arc<AtomicU8>,
    pub controller_port4: Arc<AtomicU8>,
    pub fourscore_readbit: [u8; 2],
    pub virtualboy_state: Arc<Mutex<[u16; 2]>>,
    pub virtualboy_state_buffer: [u16; 2],
    pub virtualboy_readbit: [u8; 2],

    pub controller1_type: config::ControllerType,
    pub controller2_type: config::ControllerType,
    pub expansion_type: config::ExpansionType,
    pub expansion_adapter_type: config::ExpansionAdapterType,
    pub expansion_adapter_ports: [Arc<AtomicU8>; 4],
    pub expansion_adapter_shift_register: [u8; 4],

    pub frame_advance_reached_vblank: bool,

    pub screen: Vec<u32>,

    pub ppu_out: Vec<u16>,
    pub ppu_dot_count: u64,
    pub video_phase: u32,
    pub completed_frames: u64,
    pub lag_frames: u64,
    pub frame_had_nmi: bool,
    pub last_frame_was_lag: bool,

    pub region_preference: Region,
    pub resolved_region: Region,
    pub palette_mode: config::PaletteMode,
    pub custom_ntsc_palette: Option<[u32; 512]>,
    pub custom_pal_palette: Option<[u32; 512]>,
    pub custom_vs_palette: Option<[u32; 512]>,

    pub is_um6578_cart: bool,
    pub is_vt32_cart: bool,
    pub is_vt369_ppu_cart: bool,
    pub is_vt369_enhanced_ppu_cart: bool,
    pub is_vs_system_cart: bool,
    pub is_vs_dual_system_cart: bool,
    pub is_vs_sub_system: bool,
    pub vs_sub_system: Option<Box<Emulator>>,
    pub vs_cross_irq_in: Arc<AtomicBool>,
    pub vs_cross_irq_out: Arc<AtomicBool>,
    pub vs_dual_screen_select: u8,
    pub vs_flags: u8,
    pub vs_protection_count: u8,
    pub vs_ppu_type: u8,
    pub vs_ppu_is_2c05: bool,
    pub vs_2c05_security: u8,
    pub vs_input_type: u8,
    pub vt03_4bpp_bg_cart: bool,
    pub vt03_4bpp_sp_cart: bool,
    pub is_onebus_cart: bool,
    pub is_nsf_cart: bool,
    pub mapper_handles_cpu_read: bool,
    pub mapper_cpu_ram_override: bool,
    pub mapper_handles_cpu_write: bool,
    pub mapper_needs_ppu_clock: bool,
    pub mapper_needs_cpu_clock: bool,
    pub mapper_needs_cpu_clock_rise: bool,
    pub mapper_unscrambles_opcode: bool,
    pub mapper_unscramble_enabled: bool,
    pub mapper_um6578_probe: bool,
    pub mapper_onebus_vt03_probe: bool,
    pub mapper_vt369_enhanced_probe: bool,
    pub nrom_fast_path: bool,
    pub prg_addr_mask: usize,
    pub chr_addr_mask: usize,
    pub chr_len: usize,
    pub using_chr_ram_cart: bool,
    pub nt_horizontal: bool,
    pub nt_alternative: bool,
    pub onebus_chr_routing_cart: bool,
    pub expansion_audio_type: crate::mapper::ExpansionAudioType,
    pub apu_last_mix_key: u32,
    pub apu_last_mix_value: f32,
    pub apu_out_scratch: Vec<f32>,
    pub apu_extra_scratch: Vec<f32>,
    pub pal_region: bool,
    pub dendy_region: bool,
    pub pal_or_dendy: bool,
    pub total_sl: u16,
    pub pre_render_sl: u16,
    pub nmi_sl: u16,
    pub palette_lut: [u32; 512],
    pub nsf_player: Option<crate::nsf_player::NsfPlayer>,
    pub current_theme: String,
    pub cheats: crate::cheats::CheatManager,
    pub rewind_states: VecDeque<Vec<u8>>,
    pub rewind_total_bytes: usize,
    pub(crate) movie: crate::movie::MovieEngine,
}

const REWIND_MAX_STATES: usize = 2400;
const REWIND_MAX_BYTES: usize = 64 * 1024 * 1024;

impl Emulator {
    pub fn init_ram(ram: &mut [u8; 0x2000], vram: &mut [u8; 0x800], mode: config::InitialRam) {
        match mode {
            config::InitialRam::Default => {
                for i in 0..0x2000usize {
                    let j = i & 0x2;
                    let swap = (i & 0x1F) >= 0x10;
                    if (j < 0x2) != swap {
                        if i < 0x800 {
                            vram[i] = 0xF0;
                        }
                        ram[i] = 0xF0;
                    } else {
                        if i < 0x800 {
                            vram[i] = 0x0F;
                        }
                        ram[i] = 0x0F;
                    }
                }
            }
            config::InitialRam::Fceux => {
                for i in 0..0x2000usize {
                    let v = if (i & 4) != 0 { 0xFF } else { 0x00 };
                    if i < 0x800 {
                        vram[i] = v;
                    }
                    ram[i] = v;
                }
            }
            config::InitialRam::Zero => {
                for b in ram.iter_mut() { *b = 0; }
                for b in vram.iter_mut() { *b = 0; }
            }
            config::InitialRam::AllFF => {
                for b in ram.iter_mut() { *b = 0xFF; }
                for b in vram.iter_mut() { *b = 0xFF; }
            }
            config::InitialRam::Random => {
                #[cfg(not(target_arch = "wasm32"))]
                let seed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos();
                #[cfg(target_arch = "wasm32")]
                let seed = (js_sys::Date::now() * 1000.0) as u128;
                let mut state = seed as u32;
                for i in 0..0x2000usize {
                    state = state.wrapping_mul(1103515245).wrapping_add(12345);
                    ram[i] = (state >> 16) as u8;
                    if i < 0x800 {
                        state = state.wrapping_mul(1103515245).wrapping_add(12345);
                        vram[i] = (state >> 16) as u8;
                    }
                }
            }
        }
    }

    pub fn new() -> Self {
        let mut ram = [0u8; 0x2000];
        let mut vram = [0u8; 0x800];

        Self::init_ram(&mut ram, &mut vram, config::InitialRam::Default);
        let oam2 = [0xFFu8; 32];

        let mut palette_ram = [0u8; 0x400];
        let pal_init: [u8; 0x20] = [
            0x00,0x00,0x28,0x00,0x00,0x08,0x00,0x00,
            0x00,0x01,0x01,0x20,0x00,0x08,0x00,0x02,
            0x00,0x00,0x00,0x00,0x00,0x02,0x21,0x00,
            0x00,0x00,0x00,0x00,0x00,0x10,0x00,0x00,
        ];
        palette_ram[..0x20].copy_from_slice(&pal_init);

        Emulator {
            cart: None,
            ppu_clock: 0, cpu_clock: 0,
            program_counter: 0xFFFF, stack_pointer: 0x00,
            a: 0, x: 0, y: 0, h: 0, ignore_h: false,
            data_bus: 0, internal_bus: 0, address_bus: 0, special_bus: 0, dl: 0,
            op_code: 0, operation_cycle: 0, temporary_address: 0,
            total_cycles: 0,
            flag_carry: false, flag_zero: false, flag_interrupt: true,
            flag_decimal: false, flag_overflow: false, flag_negative: false,
            cpu_read: false, do_brk: false, do_nmi: false, do_irq: false,
            do_reset: true, fix_high_byte: false,
            do_oam_dma: false, first_cycle_of_oam_dma: false,
            do_dmc_dma: false, dmc_dma_delay: 0, cannot_run_dmc_dma_right_now: 0,
            dma_page: 0, dma_address: 0,
            oam_dma_aligned: false, oam_dma_halt: false, dmc_dma_halt: false,
            oam_internal_bus: 0,
            nmi_pins_signal: false, nmi_previous_pins_signal: false,
            irq_level_detector: false, nmi_line: false, irq_line: false,
            ram, cpu_ram_mask: 0x7FF, um6578_extra_ram: [0u8; 0x800], um6578_vram: [[0u8; 0x400]; 0xA], um6578_chr_ram: [0u8; 0x8000], um6578_reg2008: 0, um6578_color_mask: 0x3, um6578_dma_control: 0, um6578_dma_page: 0, um6578_dma_source: 0, um6578_dma_target: 0, um6578_dma_length: 0, um6578_dma_busy: 0, um6578_nt_tile_byte: 0, um6578_nt_attr_byte: 0, um6578_bg_palette: 0, um6578_bg_palette_lo: 0, vram, oam: [0u8; 0x100], oam2, palette_ram,
            ppu_bus: 0, ppu_bus_decay: [0i32; 8], ppu_bus_decay_countdown: 0, ppu_oam_address: 0,
            ppu_status_vblank: false, ppu_status_sprite_zero_hit: false,
            ppu_status_sprite_zero_hit_delayed: false,
            ppu_status_sprite_overflow: false, ppu_status_sprite_overflow_delayed: false,
            ppu_status_pending_sprite_zero_hit: false,
            ppu_status_pending_sprite_zero_hit2: false,
            ppu_pending_vblank: false,
            ppu_vset: false, ppu_vset_latch1: false, ppu_vset_latch2: false,
            ppu_read_2002: false,
            ppu_v: 0, ppu_t: 0, ppu_fine_x_scroll: 0, ppu_addr_latch: false,
            ppu_control_increment_mode_32: false, ppu_control_nmi_enabled: false,
            ppu_sprite_x16: false,
            ppu_pattern_select_sprites: false, ppu_pattern_select_background: false,
            ppu_scanline: 0, ppu_dot: 7,
            ppu_odd_frame: true,
            ppu_address_bus: 0, ppu_ale: false, ppu_octal_latch: 0,
            ppu_read_buffer: 0, ppu_reset: false,
            ppu_mask_greyscale: false,
            ppu_mask_8px_show_background: false, ppu_mask_8px_show_sprites: false,
            ppu_mask_show_background: false, ppu_mask_show_sprites: false,
            ppu_mask_emphasize_red: false, ppu_mask_emphasize_green: false,
            ppu_mask_emphasize_blue: false,
            ppu_mask_show_background_instant: false, ppu_mask_show_sprites_instant: false,
            ppu_mask_show_background_delayed: false, ppu_mask_show_sprites_delayed: false,
            render_background_enabled: config::load_render_background(),
            render_sprites_enabled: config::load_render_sprites(),
            ppu_bg_pattern_sr_l: 0, ppu_bg_pattern_sr_h: 0,
            ppu_bg_pattern_sr_l2: 0, ppu_bg_pattern_sr_h2: 0,
            ppu_bg_attr_sr_l: 0, ppu_bg_attr_sr_h: 0,
            ppu_attr_latch_register: 0,
            ppu_low_bit_plane: 0, ppu_high_bit_plane: 0,
            ppu_low_bit_plane_hi: 0, ppu_high_bit_plane_hi: 0,
            ppu_attribute: 0,
            ppu_onebus_eva: 0,
            ppu_onebus_chr: crate::mappers::one_bus::OneBusChrCtx::default(),
            vt369_tile_data: [0; 272],
            vt369_tile_data_even: [0; 272 * 2],
            vt369_tile_data_odd: [0; 272 * 2],
            vt369_pat_addr: 0,
            vt369_nt_byte: 0,
            vt369_sprite_buf: [Vt369SpriteEntry::default(); 64],
            vt369_sprite_buf_hi: [Vt369SpriteHiEntry::default(); 64],
            vt369_sprite_count: 0,
            vt369_sprite_count_hi: 0,
            vt369_sprite_ram: [0; 512],
            vt369_spr_addr_high: 0,
            vt369_dma_target_addr: 0,
            ppu_sprite_sr_l: [0; 8], ppu_sprite_sr_h: [0; 8],
            ppu_sprite_sr_l2: [0; 8], ppu_sprite_sr_h2: [0; 8],
            ppu_sprite_attribute: [0; 8], ppu_sprite_pattern: [0; 8],
            ppu_sprite_x_position: [0; 8], ppu_sprite_y_position: [0; 8],
            ppu_sprite_shifter_counter: [0; 8],
            vs_ppu_variant: 3,
            ppu_sprite_pattern_l: 0, ppu_sprite_pattern_h: 0,
            ppu_sprite_pattern_l2: 0, ppu_sprite_pattern_h2: 0,
            ppu_next_scanline_contains_sprite_zero: false,
            ppu_current_scanline_contains_sprite_zero: false,
            ppu_can_detect_sprite_zero_hit: false,
            oam2_address: 0, secondary_oam_full: false, oam2_reset_signal: 0,
            sprite_evaluation_tick: 0,
            oam_address_overflowed_during_sprite_evaluation: false,
            ppu_oam_latch: 0, ppu_oam_buffer: 0, ppu_oam_read_latch: 0, ppu_render_temp: 0,
            in_range_check: 0, nine_objects_on_this_scanline: false,
            ppu_oam_corruption_rendering_disabled_out_of_vblank: false,
            ppu_oam_corruption_rendering_disabled_out_of_vblank_instant: false,
            ppu_v_register_changed_out_of_vblank: false,
            ppu_pending_oam_corruption: false, ppu_oam_corruption_index: 0,
            ppu_oam_corruption_rendering_enabled_out_of_vblank: false,
            ppu_oam_evaluation_corruption_odd_cycle: false,
            ppu_oam_evaluation_object_in_range: false,
            ppu_oam_evaluation_object_in_x_range: false,
            ppu_palette_corruption_rendering_disabled_out_of_vblank: false,
            oam_corrupted_on_odd_cycle: false,
            ppu_update_2006_delay: 0, ppu_update_2005_delay: 0,
            ppu_update_2001_delay: 0, ppu_update_2001_oam_corruption_delay: 0,
            ppu_update_2001_emphasis_bits_delay: 0,
            ppu_update_2005_value: 0, ppu_update_2001_value: 0,
            ppu_update_2006_value: 0, ppu_update_2006_value_temp: 0,
            ppu_was_rendering_before_2001_write: false,
            ppu_2007_read: false, ppu_2007_read_sr: false,
            ppu_2007_read_latches: [false; 5],
            ppu_2007_pd_rb: false, ppu_2007_read_ale: false,
            ppu_2007_read_h0_latch: false, ppu_2007_read_xrb: false,
            ppu_read: false,
            ppu_2007_write: false, ppu_2007_write_sr: false,
            ppu_2007_write_latches: [false; 5],
            ppu_2007_db_par: false, ppu_2007_write_ale: false,
            ppu_2007_tstep_latch: false, ppu_2007_tstep: false,
            ppu_2007_blnk_latch: false, ppu_2007_palette_ram_enable: false,
            ppu_2007_write_data: 0, ppu_write: false,
            ppu_pattern_address_register_nt: 0,
            ppu_pattern_address_register_at: 0, ppu_pattern_address_register_chr: 0,
            ppu_commit_nametable_fetch: false, ppu_commit_attribute_fetch: false,
            ppu_commit_pattern_low_fetch: false, ppu_commit_pattern_high_fetch: false,
            ppu_a12_prev: false, copy_v: false, skipped_pre_render_dot_341: false,
            dot_color: 0, prev_dot_color: 0, prev_prev_dot_color: 0,
            prev_prev_prev_dot_color: 0,
            dot_color_rgb: 0, prev_dot_color_rgb: 0, prev_prev_dot_color_rgb: 0,
            prev_prev_prev_dot_color_rgb: 0, palette_ram_address: 0,
            this_dot_read_from_palette_ram: false,
            apu_alignment: 0,
            apu_put_cycle: true,
            apu_status_dmc_interrupt: false, apu_status_frame_interrupt: false,
            apu_status_dmc: false, apu_status_delayed_dmc: false,
            apu_status_noise: false, apu_status_triangle: false,
            apu_status_pulse2: false, apu_status_pulse1: false,
            clearing_apu_frame_interrupt: false,
            apu_delayed_dmc_4015: 0,
            apu_implicit_abort_dmc_4015: false,
            apu_set_implicit_abort_dmc_4015: false,
            apu_register: [0u8; 0x10],
            apu_frame_counter_mode: false, apu_frame_counter_inhibit_irq: false,
            apu_frame_counter_reset: 0xFF, apu_framecounter: 0,
            apu_quarter_frame_clock: false, apu_half_frame_clock: false,
            apu_envelope_start_flag: false, apu_envelope_divider_clock: false,
            apu_envelope_decay_level: 0,
            apu_length_counter_pulse1: 0, apu_length_counter_pulse2: 0,
            apu_length_counter_triangle: 0, apu_length_counter_noise: 0,
            apu_length_counter_halt_pulse1: false, apu_length_counter_halt_pulse2: false,
            apu_length_counter_halt_triangle: false, apu_length_counter_halt_noise: false,
            apu_length_counter_reload_pulse1: false, apu_length_counter_reload_pulse2: false,
            apu_length_counter_reload_triangle: false, apu_length_counter_reload_noise: false,
            apu_length_counter_reload_value_pulse1: 0,
            apu_length_counter_reload_value_pulse2: 0,
            apu_length_counter_reload_value_triangle: 0,
            apu_length_counter_reload_value_noise: 0,
            apu_channel_timer_pulse1: 0, apu_channel_timer_pulse2: 0,
            apu_channel_timer_triangle: 0, apu_channel_timer_noise: 0,
            apu_channel_timer_dmc: 1022,
            apu_dmc_lfsr: 0,
            apu_dmc_rate4: 15,
            apu_dmc_enable_irq: false, apu_dmc_loop: false,
            apu_dmc_rate: 428, apu_dmc_output: 0,
            apu_dmc_sample_address: 0xC000, apu_dmc_sample_length: 1,
            apu_dmc_bytes_remaining: 0, apu_dmc_buffer: 0,
            apu_dmc_address_counter: 0xC000, apu_dmc_shifter: 0,
            apu_dmc_shifter_bits_remaining: 8, dpcm_up: false, apu_silent: true,
            audio_buffer: None,
            audio_cycles_accumulator: 0.0,
            audio_sample_accumulator: 0.0,
            audio_sample_count: 0.0,
            audio_host_sample_rate: 44100.0,
            blip: None,
            audio_frame_cycle: 0,
            audio_previous_output: 0,
            master_volume: 1.0,
            square1_volume: 1.0,
            square2_volume: 1.0,
            triangle_volume: 1.0,
            noise_volume: 1.0,
            pcm_volume: 1.0,
            expansion_volume: 1.0,
            fds_volume: 1.0,
            mmc5_volume: 1.0,
            vrc6_volume: 1.0,
            vrc7_volume: 1.0,
            n163_volume: 1.0,
            sunsoft5b_volume: 1.0,
            audio_enabled: true,
            audio_depth: 16,
            swap_duty_cycles: false,
            filter_lp_alpha: 0.815686,
            filter_lp_prev_out: 0.0,
            filter_hp1_alpha: 0.996039,
            filter_hp1_prev_in: 0.0,
            filter_hp1_prev_out: 0.0,
            filter_hp2_alpha: 0.999835,
            filter_hp2_prev_in: 0.0,
            filter_hp2_prev_out: 0.0,
            pulse1_timer: 0,
            pulse1_sequencer_step: 0,
            pulse1_envelope_divider: 0,
            pulse1_envelope_decay_level: 0,
            pulse1_envelope_start_flag: false,
            pulse1_sweep_divider: 0,
            pulse1_sweep_reload: false,
            pulse2_timer: 0,
            pulse2_sequencer_step: 0,
            pulse2_envelope_divider: 0,
            pulse2_envelope_decay_level: 0,
            pulse2_envelope_start_flag: false,
            pulse2_sweep_divider: 0,
            pulse2_sweep_reload: false,
            triangle_timer: 0,
            triangle_sequencer_step: 0,
            triangle_linear_counter: 0,
            triangle_linear_counter_reload_flag: false,
            noise_timer: 0,
            noise_shift_register: 1,
            noise_envelope_divider: 0,
            noise_envelope_decay_level: 0,
            noise_envelope_start_flag: false,

            apu_controller_ports_strobing: false, apu_controller_ports_strobed: false,
            controller_port1: Arc::new(AtomicU8::new(0)), controller_port2: Arc::new(AtomicU8::new(0)),
            autofire_enabled: Arc::new(AtomicBool::new(false)), rapid_alternator: false,
            controller_shift_register1: 0, controller_shift_register2: 0,
            controller1_shift_counter: 0, controller2_shift_counter: 0,
            data_pins_are_not_floating: false,
            zapper_x: Arc::new(Mutex::new(0.0)), zapper_y: Arc::new(Mutex::new(0.0)),
            zapper_trigger: Arc::new(AtomicBool::new(false)), zapper_bogo: Arc::new(AtomicU8::new(0)),
            expansion_zapper_trigger: Arc::new(AtomicBool::new(false)),
            oeka_click: Arc::new(AtomicBool::new(false)),
            oeka_strobe: false, oeka_shift: false, oeka_state_buffer: 0,
            family_trainer_state: Arc::new(Mutex::new([0; 12])), family_trainer_ignore_rows: 0,
            hyper_shot_state: Arc::new(Mutex::new([0; 4])), hyper_shot_enable_p1: true, hyper_shot_enable_p2: true,
            bandai_hyper_state: [0; 2], bandai_hyper_readbit: [0; 2],
            bandai_hyper_buttons: Arc::new(Mutex::new([0; 9])),
            turbo_file_data: [0; 0x2000], turbo_file_position: 0, turbo_file_last_write: 0,
            battle_box_data: [0; 0x200], battle_box_last_write: 0, battle_box_address: 0, battle_box_chip_select: 0, battle_box_output: 0, battle_box_write_enabled: false, battle_box_input_bit_position: 0, battle_box_input_data: 0, battle_box_is_write: false, battle_box_is_read: false,
            family_basic_state: Arc::new(Mutex::new([0; 72])), family_basic_row: 0, family_basic_column: 0, family_basic_enabled: false,
            party_tap_state: Arc::new(Mutex::new([0; 6])), party_tap_buffer: 0, party_tap_read_count: 0, party_tap_strobe: false,
            pachinko_state: Arc::new(Mutex::new([0; 10])), pachinko_analog: 0, pachinko_buffer: 0, pachinko_strobe: false,
            punching_bag_state: Arc::new(Mutex::new([0; 8])), punching_bag_selected_sensors: 0,
            jissen_mahjong_state: Arc::new(Mutex::new([0; 21])), jissen_mahjong_row: 0, jissen_mahjong_state_buffer: 0, jissen_mahjong_strobe: false,
            subor_keyboard_state: Arc::new(Mutex::new([0; 104])), subor_keyboard_row: 0, subor_keyboard_column: 0, subor_keyboard_enabled: false,
            pec586_keyboard_state: Arc::new(Mutex::new([0; 104])), pec586_kspos: 0, pec586_ksindex: 0, pec586_kstrobe: 0,
            bit79_keyboard_state: Arc::new(Mutex::new([0; 104])), bit79_keyboard_row: 0, bit79_keyboard_column: 0, bit79_keyboard_strobe: 0,
            keda_keyboard_state: Arc::new(Mutex::new([0; 104])), keda_keyboard_row: 0, keda_keyboard_column: 0, keda_keyboard_strobe: 0,
            kingwon_keyboard_state: Arc::new(Mutex::new([0; 104])), kingwon_keyboard_row: 0, kingwon_keyboard_column: 0, kingwon_keyboard_bits: 0,
            zecheng_keyboard_bits1: 0, zecheng_keyboard_bits2: 0, zecheng_keyboard_strobe: false,
            zecheng_keyboard_buttons: Arc::new(Mutex::new(0)), zecheng_keyboard_keys: Arc::new(Mutex::new(0)), zecheng_keyboard_dx: Arc::new(Mutex::new(0)), zecheng_keyboard_dy: Arc::new(Mutex::new(0)),
            quiz_king_buttons: Arc::new(Mutex::new([0; 6])), quiz_king_data_r: 0, quiz_king_funky_mode: false, quiz_king_strobe: false,
            top_rider_buttons: Arc::new(Mutex::new([0; 8])), top_rider_bs: 0, top_rider_bss: 0, top_rider_boop: 0,
            fami_net_sys_buttons: Arc::new(Mutex::new([0; 24])), fami_net_sys_data: 0, fami_net_sys_readbit: 0, fami_net_sys_prev_strobe: false,
            city_patrolman_input: Arc::new(Mutex::new([0; 4])), city_patrolman_strobe: 0, city_patrolman_time_out: 0, city_patrolman_shift_reg: 0,
            moguraa_buttons: Arc::new(Mutex::new([0; 12])), moguraa_bits: 0, moguraa_sel: 0,
            sharpc1_tape_state: 0, sharpc1_tape_data: Vec::new(), sharpc1_tape_bits: 0, sharpc1_tape_position: 0, sharpc1_tape_level: false, sharpc1_tape_file_format: 1, sharpc1_tape_path: None,
            golden_nugget_buttons: Arc::new(Mutex::new([0; 11])), golden_nugget_strobe: 0, golden_nugget_shift: 0,
            abl_pinball_buttons: Arc::new(Mutex::new([0; 6])), abl_pinball_wheel: Arc::new(Mutex::new(0)), abl_pinball_count: -1, abl_pinball_plunger: 1, abl_pinball_plunger_reset_count: 0,
            tv_pump_buttons: Arc::new(Mutex::new([0; 6])),
            triface_mahjong_buttons: Arc::new(Mutex::new([0; 22])), triface_mahjong_column: 0, triface_mahjong_row: 0, triface_mahjong_keys: [0; 10],
            mahjong_gekitou_buttons: Arc::new(Mutex::new([0; 22])), mahjong_gekitou_bits: 0, mahjong_gekitou_bit_ptr: 0, mahjong_gekitou_strobe: 0,
            master_cycle_counter: 0, barcode_battler_stream: [0; 200], barcode_battler_insert_cycle: 0, barcode_battler_active: false,
            famicom_mic: Arc::new(AtomicBool::new(false)),
            paddle_x: Arc::new(Mutex::new([0; 3])), paddle_button: Arc::new(Mutex::new([false; 3])), paddle_readbit: [0; 3],
            powerpad_state: Arc::new(Mutex::new([0; 2])), powerpad_shift_data: [0; 2], powerpad_shift_count: [0; 2],
            snes_state: Arc::new(Mutex::new([0; 2])), snes_readbit: [0; 2],
            snes_mouse_state: [0; 2], snes_mouse_readbit: [0; 2],
            snes_mouse_delta_x: Arc::new(Mutex::new([0.0; 2])), snes_mouse_delta_y: Arc::new(Mutex::new([0.0; 2])),
            snes_mouse_buttons: Arc::new(Mutex::new([0; 2])),
            subor_mouse_buttons: Arc::new(Mutex::new([0; 2])),
            subor_mouse_dx: Arc::new(Mutex::new([0; 2])),
            subor_mouse_dy: Arc::new(Mutex::new([0; 2])),
            subor_mouse_latch: [0; 2],
            hori_track_state: [0; 2], hori_track_dx: Arc::new(Mutex::new([0.0; 2])), hori_track_dy: Arc::new(Mutex::new([0.0; 2])), hori_track_readbit: [0; 2],
            yuxing_mouse_bits: std::array::from_fn(|_| VecDeque::new()),
            yuxing_mouse_port: [0; 2],
            yuxing_mouse_x_mov: [0; 2], yuxing_mouse_y_mov: [0; 2],
            yuxing_mouse_delta_x: Arc::new(Mutex::new([0.0; 2])), yuxing_mouse_delta_y: Arc::new(Mutex::new([0.0; 2])),
            yuxing_mouse_buttons: Arc::new(Mutex::new([0; 2])),
            belsonic_mouse_bits: [0; 2], belsonic_mouse_bitptr: [0; 2], belsonic_mouse_strobe: [0; 2], belsonic_mouse_byte_num: [0; 2],
            belsonic_mouse_x_mov: [0; 2], belsonic_mouse_y_mov: [0; 2],
            belsonic_mouse_delta_x: Arc::new(Mutex::new([0.0; 2])), belsonic_mouse_delta_y: Arc::new(Mutex::new([0.0; 2])),
            belsonic_mouse_buttons: Arc::new(Mutex::new([0; 2])),
            megabook_mouse_bits: [0; 2], megabook_mouse_bitptr: [0; 2], megabook_mouse_strobe: [0; 2], megabook_mouse_byte_num: [0; 2],
            megabook_mouse_x_mov: [0; 2], megabook_mouse_y_mov: [0; 2],
            megabook_mouse_delta_x: Arc::new(Mutex::new([0.0; 2])), megabook_mouse_delta_y: Arc::new(Mutex::new([0.0; 2])),
            megabook_mouse_buttons: Arc::new(Mutex::new([0; 2])),
            ps2_mouse_port: std::array::from_fn(|_| crate::ps2_device_port::Ps2DevicePort::new()),
            ps2_mouse_x_delta: [0; 2], ps2_mouse_y_delta: [0; 2],
            ps2_mouse_buttons: [0; 2],
            ps2_mouse_direction: [false; 2],
            ps2_mouse_delta_x: Arc::new(Mutex::new([0.0; 2])), ps2_mouse_delta_y: Arc::new(Mutex::new([0.0; 2])),
            ps2_mouse_acc_buttons: Arc::new(Mutex::new([0; 2])),
            controller_port3: Arc::new(AtomicU8::new(0)),
            controller_port4: Arc::new(AtomicU8::new(0)),
            fourscore_readbit: [0; 2],
            virtualboy_state: Arc::new(Mutex::new([0u16; 2])),
            virtualboy_state_buffer: [0u16; 2],
            virtualboy_readbit: [0; 2],
            controller1_type: config::ControllerType::None,
            controller2_type: config::ControllerType::None,
            expansion_type: config::ExpansionType::None,
            expansion_adapter_type: config::ExpansionAdapterType::None,
            expansion_adapter_ports: [Arc::new(AtomicU8::new(0)), Arc::new(AtomicU8::new(0)), Arc::new(AtomicU8::new(0)), Arc::new(AtomicU8::new(0))],
            expansion_adapter_shift_register: [0; 4],
            frame_advance_reached_vblank: false,
            screen: vec![0u32; 256 * 240],
            ppu_out: vec![0u16; 256 * 240],
            ppu_dot_count: 0,
            video_phase: 0,
            completed_frames: 0,
            lag_frames: 0,
            frame_had_nmi: false,
            last_frame_was_lag: false,
            region_preference: Region::Auto,
            resolved_region: Region::Ntsc,
            palette_mode: config::load_palette_mode(),
            custom_ntsc_palette: config::load_custom_palette_path("ntsc").and_then(|p| crate::ppu::load_palette_file(&p).ok()),
            custom_pal_palette: config::load_custom_palette_path("pal").and_then(|p| crate::ppu::load_palette_file(&p).ok()),
            custom_vs_palette: config::load_custom_palette_path("vs").and_then(|p| crate::ppu::load_palette_file(&p).ok()),
            is_um6578_cart: false,
            is_vt32_cart: false,
            is_vt369_ppu_cart: false,
            is_vt369_enhanced_ppu_cart: false,
            is_vs_system_cart: false,
            is_vs_dual_system_cart: false,
            is_vs_sub_system: false,
            vs_sub_system: None,
            vs_cross_irq_in: Arc::new(AtomicBool::new(false)),
            vs_cross_irq_out: Arc::new(AtomicBool::new(false)),
            vs_dual_screen_select: 0,
            vs_flags: 0,
            vs_protection_count: 0,
            vs_ppu_type: 0xFF,
            vs_ppu_is_2c05: false,
            vs_2c05_security: 0,
            vs_input_type: 0,
            vt03_4bpp_bg_cart: false,
            vt03_4bpp_sp_cart: false,
            is_onebus_cart: false,
            is_nsf_cart: false,
            mapper_handles_cpu_read: false,
            mapper_cpu_ram_override: false,
            mapper_handles_cpu_write: false,
            mapper_needs_ppu_clock: false,
            mapper_needs_cpu_clock: false,
            mapper_needs_cpu_clock_rise: false,
            mapper_unscrambles_opcode: false,
            mapper_unscramble_enabled: false,
            mapper_um6578_probe: false,
            mapper_onebus_vt03_probe: false,
            mapper_vt369_enhanced_probe: false,
            nrom_fast_path: false,
            prg_addr_mask: 0,
            chr_addr_mask: 0,
            chr_len: 0,
            using_chr_ram_cart: false,
            nt_horizontal: false,
            nt_alternative: false,
            onebus_chr_routing_cart: false,
            expansion_audio_type: crate::mapper::ExpansionAudioType::None,
            apu_last_mix_key: u32::MAX,
            apu_last_mix_value: 0.0,
            apu_out_scratch: Vec::with_capacity(1024),
            apu_extra_scratch: Vec::with_capacity(1024),
            pal_region: false,
            dendy_region: false,
            pal_or_dendy: false,
            total_sl: 262,
            pre_render_sl: 261,
            nmi_sl: 241,
            palette_lut: crate::ppu::NES_PALETTE,
            nsf_player: None,
            current_theme: config::load_theme(),
            cheats: crate::cheats::CheatManager::new(),
            rewind_states: VecDeque::new(),
            rewind_total_bytes: 0,
            movie: crate::movie::MovieEngine::new(),
            breakpoints: Vec::new(),
            step_over_target: None,
            step_out: false,
            breakpoint_hit: false,
        }
    }

    pub fn debug_peek_mem(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.ram[(addr & self.cpu_ram_mask) as usize],
            0x2000..=0x3FFF => 0,
            0x4000..=0x401F => 0,
            0x4020..=0xFFFF => {
                if let Some(cart) = self.cart.as_mut() {
                    if addr >= 0x8000 && cart.prg_bank_offsets_valid {
                        let slot = ((addr >> 12) & 7) as usize;
                        let offset = cart.prg_bank_offsets[slot] + (addr as usize & 0x0FFF);
                        if let Some(&byte) = cart.prg_rom.get(offset) {
                            return byte;
                        }
                    }
                    let result = cart.with_mapper(|mapper, cart| mapper.fetch_prg(cart, addr));
                    if result.driven {
                        result.data
                    } else {
                        0xFF
                    }
                } else {
                    0xFF
                }
            }
        }
    }

    pub fn debug_peek_ppu(&mut self, addr: u16) -> u8 {
        let addr = addr & 0x3FFF;
        if addr >= 0x3F00 {
            let mut pal_addr = (addr & 0x1F) as usize;
            if (pal_addr & 3) == 0 {
                pal_addr &= 0x0F;
            }
            self.palette_ram[pal_addr]
        } else if self.is_um6578_cart {
            self.um6578_read_ppu(addr)
        } else if let Some(cart) = self.cart.as_mut() {
            let (data, _) = cart.mapper_chip.fetch_ppu_with_ctx(
                &cart.prg_rom,
                &cart.chr_rom,
                &cart.prg_ram,
                &cart.chr_ram,
                &cart.prg_vram,
                cart.using_chr_ram,
                cart.nametable_horizontal_mirroring,
                cart.alternative_nametable_arrangement,
                addr,
                (addr & 0xFF) as u8,
                &self.vram,
                self.ppu_onebus_chr,
            );
            data
        } else {
            0
        }
    }

    pub fn debug_peek_chr_tables(&mut self, table0: &mut [u8; 4096], table1: &mut [u8; 4096]) {
        let saved_mapper_state = self.cart.as_ref().map(|c| c.mapper_chip.save_mapper_registers(c));
        for i in 0..4096 {
            table0[i] = self.debug_peek_ppu(i as u16);
        }
        for i in 0..4096 {
            table1[i] = self.debug_peek_ppu((0x1000 + i) as u16);
        }
        if let Some(state) = saved_mapper_state {
            if let Some(cart) = self.cart.as_mut() {
                cart.with_mapper(|mapper, cart| mapper.load_mapper_registers(cart, &state, 0));
            }
        }
    }

    pub fn debug_peek_palette_ram(&self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for i in 0..32 {
            let mut pal_addr = i & 0x1F;
            if (pal_addr & 3) == 0 {
                pal_addr &= 0x0F;
            }
            out[i] = self.palette_ram[pal_addr];
        }
        out
    }

    pub fn debug_peek_nametables(&mut self, nts: &mut [[u8; 1024]; 4]) {
        let saved_mapper_state = self.cart.as_ref().map(|c| c.mapper_chip.save_mapper_registers(c));
        for nt in 0..4 {
            let base = 0x2000 + (nt as u16 * 0x400);
            for i in 0..1024 {
                nts[nt][i] = self.debug_peek_ppu(base + i as u16);
            }
        }
        if let Some(state) = saved_mapper_state {
            if let Some(cart) = self.cart.as_mut() {
                cart.with_mapper(|mapper, cart| mapper.load_mapper_registers(cart, &state, 0));
            }
        }
    }

    pub fn debug_get_scroll(&self) -> (usize, usize) {
        let r = if self.ppu_v != 0 { self.ppu_v } else { self.ppu_t };
        let xpos = ((((r & 0x400) >> 2) | ((r & 0x1F) << 3)) as usize + self.ppu_fine_x_scroll as usize) % 512;
        let mut ypos = (((r & 0x3E0) >> 2) | ((r & 0x7000) >> 12)) as usize;
        if (r & 0x800) != 0 {
            ypos += 240;
        }
        ypos %= 480;
        (xpos, ypos)
    }

    pub fn debug_get_mirroring_desc(&self) -> &'static str {
        if let Some(cart) = self.cart.as_ref() {
            if cart.alternative_nametable_arrangement {
                "Four-Screen"
            } else if cart.nametable_horizontal_mirroring {
                "Horizontal"
            } else {
                "Vertical"
            }
        } else {
            "None"
        }
    }

    pub fn debug_get_rom_format(&self) -> &'static str {
        if let Some(cart) = self.cart.as_ref() {
            let name_lower = cart.name.to_lowercase();
            if cart.memory_mapper == 0x1000 || name_lower.ends_with(".nsf") || name_lower.ends_with(".nsfe") {
                "NSF"
            } else if !cart.fds_disks.is_empty() || name_lower.ends_with(".fds") {
                "FDS"
            } else if name_lower.ends_with(".unf") || name_lower.ends_with(".unif") {
                "UNIF"
            } else if name_lower.ends_with(".studybox") || name_lower.ends_with(".study") {
                "Study Box"
            } else if cart.is_nes20 {
                "NES 2.0"
            } else {
                "iNES 1.0"
            }
        } else {
            "None"
        }
    }

    pub fn debug_get_region_hz(&self) -> &'static str {
        if self.is_pal() {
            "PAL (50.01 Hz)"
        } else if self.is_dendy() {
            "Dendy (50.01 Hz)"
        } else {
            "NTSC (60.10 Hz)"
        }
    }

    pub fn load_cartridge(&mut self, mut cart: Cartridge) {
        self.rewind_states.clear();
        self.rewind_total_bytes = 0;
        self.lag_frames = 0;
        self.frame_had_nmi = false;
        self.last_frame_was_lag = false;
        self.resolved_region = self.compute_region(&cart.tv_system, &cart.name);
        self.refresh_region_timing();
        let cpu_clock = self.cpu_clock();
        self.is_um6578_cart = cart.mapper_chip.is_um6578();
        self.is_vt32_cart = cart.mapper_chip.is_vt32();
        self.is_vt369_ppu_cart = cart.mapper_chip.onebus_vt369_ppu();
        self.is_vt369_enhanced_ppu_cart = cart.mapper_chip.onebus_vt369_enhanced_ppu();
        self.is_vs_system_cart = cart.is_vs_system;
        self.is_vs_dual_system_cart = cart.is_vs_dual_system;
        self.is_vs_sub_system = cart.is_vs_sub_system;
        self.vs_dual_screen_select = 0;
        self.vs_flags = cart.vs_flags;
        self.vs_protection_count = 0;
        self.vs_ppu_type = cart.vs_ppu_type;
        self.vs_ppu_is_2c05 = cart.is_vs_system && (0x08..=0x0C).contains(&cart.vs_ppu_type);
        self.vs_2c05_security = if self.vs_ppu_is_2c05 {
            match cart.vs_ppu_type {
                0x08 => 0x1B,
                0x09 => 0x3D,
                0x0A => 0x1C,
                0x0B => 0x1B,
                _ => 0x00,
            }
        } else {
            0
        };
        self.vs_input_type = cart.vs_input_type;
        if cart.is_vs_system {
            let prg = cart.prg_rom_crc32;
            let prg_chr = cart.prg_chr_crc32;
            self.vs_ppu_variant = if cart.vs_ppu_type != 0xFF {
                match cart.vs_ppu_type {
                    0x02 => 0, // RP2C04-0001
                    0x03 => 1, // RP2C04-0002
                    0x04 => 2, // RP2C04-0003
                    0x05 => 3, // RP2C04-0004
                    _ => 4,    // 0x00, 0x01, 0x06..0x0C: 2C03 / 2C05 RGB
                }
            } else {
                match prg {
                    0xFF5135A3 | 0xD99A2087 | 0x17AE56BE | 0xE2C0A2BE | 0xCA85E56D | 0xEC461DB9 | 0x44691677 | 0x381E5E08 | 0xAE8063EF => 0,
                    0xFFBEF374 | 0x12B36F73 | 0x56E0D2C7 | 0x70901B25 | 0x0B65A917 | 0x3DFAC2A9 | 0x8FF4E65F | 0x99FB3B3B | 0xCC2C4B5D => 1,
                    0x9213A19E | 0xF39A0AC5 | 0x46914E3E | 0xD5D7EAC4 | 0x1E438D52 | 0xE4407DB3 | 0xCBE85490 | 0xB7C12F84 | 0x07ED1918 | 0x316DFE30 | 0x0ED24132 | 0x22137D2A => 2,
                    0xD50A8658 | 0x4A6AE244 | 0x9B15F92F => 3,
                    _ => match prg_chr {
                        0x2019FE65 => 0,
                        _ => 3,
                    },
                }
            };
            self.refresh_palette_lut();
        }
        self.vt03_4bpp_bg_cart = cart.mapper_chip.vt03_4bpp_bg();
        self.vt03_4bpp_sp_cart = cart.mapper_chip.vt03_4bpp_sp();
        self.is_onebus_cart = crate::mappers::one_bus::is_onebus_mapper(cart.memory_mapper);
        self.is_nsf_cart = cart.mapper_chip.is_nsf();
        self.mapper_handles_cpu_read = cart.mapper_chip.handles_cpu_read();
        self.mapper_cpu_ram_override = cart.mapper_chip.has_cpu_ram_override();
        self.mapper_handles_cpu_write = cart.mapper_chip.handles_cpu_write();
        self.mapper_needs_ppu_clock = cart.mapper_chip.needs_ppu_clock();
        self.mapper_needs_cpu_clock = cart.mapper_chip.needs_cpu_clock();
        self.mapper_needs_cpu_clock_rise = cart.mapper_chip.needs_cpu_clock_rise();
        self.mapper_unscrambles_opcode = matches!(cart.memory_mapper, 256 | 296);
        self.mapper_unscramble_enabled = self.mapper_unscrambles_opcode
            && cart.mapper_chip.unscramble_opcode(0xA9) != 0xA9;
        self.mapper_um6578_probe = cart.mapper_chip.is_um6578();
        self.mapper_onebus_vt03_probe = cart.mapper_chip.onebus_vt03_ppu();
        self.mapper_vt369_enhanced_probe = cart.mapper_chip.onebus_vt369_enhanced_ppu();
        self.using_chr_ram_cart = cart.using_chr_ram;
        self.nt_horizontal = cart.nametable_horizontal_mirroring;
        self.nt_alternative = cart.alternative_nametable_arrangement;
        self.onebus_chr_routing_cart = cart.mapper_chip.onebus_chr_routing_ppu();
        self.expansion_audio_type = cart.mapper_chip.expansion_audio_type();
        let chr = if cart.using_chr_ram { cart.chr_ram.len() } else { cart.chr_rom.len() };
        self.chr_len = chr;
        self.chr_addr_mask = if chr > 0 && chr.is_power_of_two() { chr - 1 } else { 0 };
        self.prg_addr_mask = cart.prg_rom.len().wrapping_sub(1);
        self.nrom_fast_path = cart.memory_mapper == 0
            && !cart.is_vs_system
            && !cart.prg_rom.is_empty()
            && cart.prg_rom.len().is_power_of_two()
            && (chr == 0 || chr.is_power_of_two());
        self.refresh_region_timing();
        self.refresh_palette_lut();
        if self.is_nsf_cart {
            if let Some(info) = cart.mapper_chip.nsf_info().cloned() {
                let mut player = crate::nsf_player::NsfPlayer::new(info);
                player.set_sample_rate(self.audio_host_sample_rate as u32);
                player.set_theme(&self.current_theme);
                self.nsf_player = Some(player);
            }
        } else {
            self.nsf_player = None;
        }
        self.cpu_ram_mask = if self.is_um6578_cart {
            0x1FFF
        } else if cart.mapper_chip.onebus_cpu_ram_4k() {
            0xFFF
        } else {
            0x7FF
        };
        if self.is_um6578_cart {
            self.apu_frame_counter_inhibit_irq = true;
            if cart.memory_mapper == 601 {
                self.um6578_dma_page = 0x20;
            }
        }
        if cart.is_vs_dual_system && !self.is_vs_sub_system {
            let irq_main_to_sub = Arc::new(AtomicBool::new(false));
            let irq_sub_to_main = Arc::new(AtomicBool::new(false));
            self.vs_cross_irq_out = irq_main_to_sub.clone();
            self.vs_cross_irq_in = irq_sub_to_main.clone();

            let mut sub = Box::new(Emulator::new());
            sub.is_vs_sub_system = true;
            sub.vs_cross_irq_in = irq_main_to_sub;
            sub.vs_cross_irq_out = irq_sub_to_main;
            sub.controller_port1 = self.controller_port3.clone();
            sub.controller_port2 = self.controller_port4.clone();
            let sub_cart = cart.clone_for_vs_sub();
            sub.load_cartridge(sub_cart);
            self.vs_sub_system = Some(sub);
        } else {
            self.vs_sub_system = None;
        }
        let old = self.cart.replace(cart);
        if let Some(c) = self.cart.as_mut() {
            c.refresh_bank_offsets();
        }
        if let Some(old_cart) = old {
            #[cfg(not(target_arch = "wasm32"))]
            std::thread::spawn(move || drop(old_cart));
            #[cfg(target_arch = "wasm32")]
            drop(old_cart);
        }
        if let Some(ref mut cart) = self.cart {
            cart.mapper_chip.set_cpu_clock(cpu_clock);
        }
        self.load_turbo_file();
        self.load_battle_box();
        if let Some(ref cart) = self.cart {
            self.cheats.load_for_rom(&cart.name);
        }
        let host_rate = self.audio_host_sample_rate as u32;
        if let Some(ref mut cart) = self.cart {
            cart.mapper_chip.set_audio_sample_rate(host_rate);
        }
        self.reset_audio();
        if self.is_nsf_cart {
            let start_song = self.nsf_player.as_ref().map(|p| p.current_track).unwrap_or(0);
            self.init_nsf_track(start_song);
        }
    }
    pub fn clear_cart(&mut self) {
        self.rewind_states.clear();
        self.rewind_total_bytes = 0;
        self.lag_frames = 0;
        self.frame_had_nmi = false;
        self.last_frame_was_lag = false;
        if let Some(old) = self.cart.take() {
            #[cfg(not(target_arch = "wasm32"))]
            std::thread::spawn(move || drop(old));
            #[cfg(target_arch = "wasm32")]
            drop(old);
        }
        self.is_um6578_cart = false;
        self.is_vt32_cart = false;
        self.is_vt369_ppu_cart = false;
        self.is_vt369_enhanced_ppu_cart = false;
        self.is_vs_system_cart = false;
        self.is_vs_dual_system_cart = false;
        self.is_vs_sub_system = false;
        self.vs_sub_system = None;
        self.vs_cross_irq_in = Arc::new(AtomicBool::new(false));
        self.vs_cross_irq_out = Arc::new(AtomicBool::new(false));
        self.vs_dual_screen_select = 0;
        self.vs_flags = 0;
        self.vs_protection_count = 0;
        self.vs_ppu_type = 0xFF;
        self.vs_ppu_is_2c05 = false;
        self.vs_2c05_security = 0;
        self.vs_input_type = 0;
        self.vs_ppu_variant = 3;
        self.refresh_palette_lut();
        self.vt03_4bpp_bg_cart = false;
        self.vt03_4bpp_sp_cart = false;
        self.is_onebus_cart = false;
        self.is_nsf_cart = false;
        self.mapper_handles_cpu_read = false;
        self.mapper_cpu_ram_override = false;
        self.mapper_handles_cpu_write = false;
        self.mapper_needs_ppu_clock = false;
        self.mapper_needs_cpu_clock = false;
        self.mapper_needs_cpu_clock_rise = false;
        self.mapper_unscrambles_opcode = false;
        self.mapper_unscramble_enabled = false;
        self.mapper_um6578_probe = false;
        self.mapper_onebus_vt03_probe = false;
        self.mapper_vt369_enhanced_probe = false;
        self.ppu_bus_decay_countdown = 0;
        self.nrom_fast_path = false;
        self.onebus_chr_routing_cart = false;
        self.expansion_audio_type = crate::mapper::ExpansionAudioType::None;
        self.nsf_player = None;
        self.reset_audio();
    }

    pub fn set_region_preference(&mut self, region: Region) {
        self.region_preference = region;
        if let Some(ref cart) = self.cart {
            self.resolved_region = self.compute_region(&cart.tv_system, &cart.name);
        }
        self.refresh_region_timing();
        let cpu_clock = self.cpu_clock();
        if let Some(ref mut cart) = self.cart {
            cart.mapper_chip.set_cpu_clock(cpu_clock);
        }
        self.refresh_palette_lut();
        self.reset();
    }

    fn compute_region(&self, tv_system: &TvSystem, filename: &str) -> Region {
        match self.region_preference {
            Region::Ntsc => Region::Ntsc,
            Region::Pal => Region::Pal,
            Region::Dendy => Region::Dendy,
            Region::Auto => {
                match tv_system {
                    TvSystem::Ntsc | TvSystem::Dual => Region::Ntsc,
                    TvSystem::Pal => Region::Pal,
                    TvSystem::Dendy => Region::Dendy,
                    TvSystem::Unknown => {
                        match TvSystem::from_filename(filename) {
                            TvSystem::Pal => Region::Pal,
                            TvSystem::Dendy => Region::Dendy,
                            _ => Region::Ntsc,
                        }
                    }
                }
            }
        }
    }

    pub fn is_pal(&self) -> bool {
        self.pal_region
    }

    pub fn is_dendy(&self) -> bool {
        self.dendy_region
    }

    pub fn cpu_clock(&self) -> f64 {
        if self.pal_region {
            1_662_607.0
        } else if self.dendy_region {
            1_773_448.0
        } else {
            1_789_773.0
        }
    }

    #[inline(always)]
    pub fn total_scanlines(&self) -> u16 {
        self.total_sl
    }

    #[inline(always)]
    pub fn pre_render_scanline(&self) -> u16 {
        self.pre_render_sl
    }

    #[inline(always)]
    pub fn nmi_scanline(&self) -> u16 {
        self.nmi_sl
    }

    #[inline(always)]
    pub fn mapper_scanline(&self) -> u16 {
        if self.pal_or_dendy && self.ppu_scanline == self.pre_render_sl {
            261
        } else {
            self.ppu_scanline
        }
    }

    pub fn refresh_region_timing(&mut self) {
        self.pal_region = self.resolved_region == Region::Pal;
        self.dendy_region = self.resolved_region == Region::Dendy;
        self.pal_or_dendy = self.pal_region || self.dendy_region;
        self.total_sl = if self.pal_or_dendy { 312 } else { 262 };
        self.pre_render_sl = self.total_sl - 1;
        self.nmi_sl = if self.dendy_region { 291 } else { 241 };
    }

    pub fn refresh_palette_lut(&mut self) {
        for i in 0..512 {
            self.palette_lut[i] = self.compute_palette_rgb(i);
        }
    }

    #[inline]
    fn compute_palette_rgb(&self, i: usize) -> u32 {
        self.palette_rgb(i)
    }

    pub fn power_cycle(&mut self, mode: config::InitialRam) {
        Self::init_ram(&mut self.ram, &mut self.vram, mode);
        self.oam2 = [0xFFu8; 32];
        self.reset();
        self.lag_frames = 0;
        self.frame_had_nmi = false;
        self.last_frame_was_lag = false;
        if let Some(ref mut cart) = self.cart {
            let saved_dip = cart.mapper_chip.get_dip_switches();
            cart.mapper_chip.reset_power_cycle();
            cart.mapper_chip.set_dip_switches(saved_dip);
        }
        if let Some(ref mut sub) = self.vs_sub_system {
            sub.power_cycle(mode);
        }
    }

    pub fn apply_apu_alignment(&mut self) {
        match self.apu_alignment & 3 {
            1 => { self.apu_channel_timer_dmc = 1022; self.apu_put_cycle = false; }
            2 => { self.apu_channel_timer_dmc = 1020; self.apu_put_cycle = true; }
            3 => { self.apu_channel_timer_dmc = 1020; self.apu_put_cycle = false; }
            _ => { self.apu_channel_timer_dmc = 1022; self.apu_put_cycle = true; }
        }
    }

    pub fn reset(&mut self) {
        self.vs_cross_irq_in.store(false, Ordering::Relaxed);
        self.vs_cross_irq_out.store(false, Ordering::Relaxed);
        if let Some(ref mut sub) = self.vs_sub_system {
            sub.reset();
        }
        self.vs_protection_count = 0;
        self.flag_interrupt = true;
        self.apu_dmc_output &= 1;

        self.apu_status_dmc_interrupt = false;
        self.apu_status_frame_interrupt = false;
        self.apu_status_delayed_dmc = false;
        self.apu_status_dmc = false;
        self.apu_dmc_lfsr = 0;
        self.apu_status_noise = false;
        self.apu_status_triangle = false;
        self.apu_status_pulse2 = false;
        self.apu_status_pulse1 = false;
        self.apu_dmc_bytes_remaining = 0;
        self.apu_length_counter_noise = 0;
        self.apu_length_counter_triangle = 0;
        self.apu_length_counter_pulse2 = 0;
        self.apu_length_counter_pulse1 = 0;
        self.apu_framecounter = 0;

        self.ppu_control_nmi_enabled = false;
        self.ppu_control_increment_mode_32 = false;
        self.ppu_sprite_x16 = false;
        self.ppu_pattern_select_sprites = false;
        self.ppu_pattern_select_background = false;
        self.ppu_t = 0;

        self.ppu_mask_greyscale = false;
        self.ppu_mask_emphasize_red = false;
        self.ppu_mask_emphasize_green = false;
        self.ppu_mask_emphasize_blue = false;
        self.ppu_mask_8px_show_background = false;
        self.ppu_mask_8px_show_sprites = false;
        self.ppu_mask_show_background = false;
        self.ppu_mask_show_sprites = false;

        self.ppu_update_2005_delay = 0;
        self.ppu_fine_x_scroll = 0;

        self.ppu_read_buffer = 0;
        self.ppu_odd_frame = false;

        self.ppu_dot = 0;
        self.ppu_scanline = 0;

        self.do_dmc_dma = false;
        self.do_oam_dma = false;
        self.operation_cycle = 0;
        self.zapper_bogo.store(0, Ordering::Relaxed);

        self.apply_apu_alignment();

        self.ppu_clock = 0;
        self.cpu_clock = 0;
        self.do_reset = true;
        self.ppu_reset = false;

        if let Some(ref mut cart) = self.cart {
            let trainer_data = if !cart.trainer.is_empty() {
                &cart.trainer[..]
            } else if !cart.misc_rom.is_empty() && cart.misc_rom.len() <= 512 {
                &cart.misc_rom[..]
            } else {
                &[]
            };
            if matches!(cart.memory_mapper, 6 | 8 | 12 | 17) && !trainer_data.is_empty() {
                crate::mappers::ffe::install_trainer(trainer_data, &mut cart.prg_ram);
            }
            let saved_dip = cart.mapper_chip.get_dip_switches();
            cart.reset_mapper();
            cart.mapper_chip.set_dip_switches(saved_dip);
            if matches!(cart.memory_mapper, 6 | 8 | 12 | 17) {
                self.store(0x40, 0x4017);
            }
        }
        self.reset_audio();
    }

    pub fn save_prg_ram(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(cart) = &self.cart {
            if !cart.has_battery {
                return;
            }
            let sav_path = crate::config::save_file_path(&cart.name);
            let data_opt = {
                let mapper = &cart.mapper_chip;
                if let Some(save) = mapper.battery_save_data(cart) {
                    Some(save)
                } else if !cart.prg_ram.is_empty() {
                    Some(cart.prg_ram.to_vec())
                } else {
                    None
                }
            };
            if let Some(data) = data_opt {
                std::thread::spawn(move || {
                    if let Some(parent) = sav_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    if let Err(e) = std::fs::write(&sav_path, &data) {
                        eprintln!("Failed to save SRAM to {:?}: {}", sav_path, e);
                    } else {
                        println!("Saved SRAM to {:?}", sav_path);
                    }
                });
            }
        }
    }

    pub fn get_battery_save_data(&self) -> Option<Vec<u8>> {
        if let Some(cart) = &self.cart {
            if !cart.has_battery {
                return None;
            }
            let mapper = &cart.mapper_chip;
            if let Some(save) = mapper.battery_save_data(cart) {
                Some(save)
            } else if !cart.prg_ram.is_empty() {
                Some(cart.prg_ram.to_vec())
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn load_battery_save_data(&mut self, data: &[u8]) {
        if let Some(ref mut cart) = self.cart {
            cart.with_mapper(|mapper, c| mapper.load_battery_save(c, data));
            let len = data.len().min(cart.prg_ram.len());
            if len > 0 {
                cart.prg_ram[..len].copy_from_slice(&data[..len]);
            }
        }
    }

    /// ascii turbo file: persist the 0x2000-byte SRAM to a per-rom .turbofile.sav
    pub fn save_turbo_file(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if !self.expansion_type.is_turbo_file() {
                return;
            }
            if let Some(cart) = &self.cart {
                let sav_path = crate::config::turbofile_save_path(&cart.name);
                let data = self.turbo_file_data.to_vec();
                std::thread::spawn(move || {
                    if let Some(parent) = sav_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    if let Err(e) = std::fs::write(&sav_path, &data) {
                        eprintln!("Failed to save Turbo File SRAM to {:?}: {}", sav_path, e);
                    } else {
                        println!("Saved Turbo File SRAM to {:?}", sav_path);
                    }
                });
            }
        }
    }

    /// ascii turbo file: load SRAM from the per-rom .turbofile.sav
    pub fn load_turbo_file(&mut self) {
        self.turbo_file_data = [0; 0x2000];
        self.turbo_file_position = 0;
        self.turbo_file_last_write = 0;
        if !self.expansion_type.is_turbo_file() {
            return;
        }
        if let Some(cart) = &self.cart {
            let sav_path = crate::config::turbofile_save_path(&cart.name);
            if let Ok(data) = std::fs::read(&sav_path) {
                if data.len() >= 0x2000 {
                    self.turbo_file_data[..0x2000].copy_from_slice(&data[..0x2000]);
                }
            }
        }
    }

    /// battle box: persist the 0x200-byte storage to a per-rom .battlebox.sav
    pub fn save_battle_box(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if !self.expansion_type.is_battle_box() {
                return;
            }
            if let Some(cart) = &self.cart {
                let sav_path = crate::config::battlebox_save_path(&cart.name);
                let data = self.battle_box_data.to_vec();
                std::thread::spawn(move || {
                    if let Some(parent) = sav_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    if let Err(e) = std::fs::write(&sav_path, &data) {
                        eprintln!("Failed to save Battle Box SRAM to {:?}: {}", sav_path, e);
                    } else {
                        println!("Saved Battle Box SRAM to {:?}", sav_path);
                    }
                });
            }
        }
    }

    /// battle box: load storage from the per-rom .battlebox.sav
    pub fn load_battle_box(&mut self) {
        self.battle_box_data = [0; 0x200];
        self.battle_box_last_write = 0;
        self.battle_box_address = 0;
        self.battle_box_chip_select = 0;
        self.battle_box_output = 0;
        self.battle_box_write_enabled = false;
        self.battle_box_input_bit_position = 0;
        self.battle_box_input_data = 0;
        self.battle_box_is_write = false;
        self.battle_box_is_read = false;
        if !self.expansion_type.is_battle_box() {
            return;
        }
        if let Some(cart) = &self.cart {
            let sav_path = crate::config::battlebox_save_path(&cart.name);
            if let Ok(data) = std::fs::read(&sav_path) {
                if data.len() >= 0x200 {
                    self.battle_box_data[..0x200].copy_from_slice(&data[..0x200]);
                }
            }
        }
    }

    #[inline(always)]
    pub fn expansion_tick(&mut self) {
        if matches!(self.expansion_type, config::ExpansionType::None)
            && self.controller1_type != config::ControllerType::PS2Mouse
            && self.controller2_type != config::ControllerType::PS2Mouse
        {
            return;
        }
        if self.expansion_type.is_city_patrolman() {
            self.city_patrolman_time_out = self.city_patrolman_time_out.wrapping_add(1);
        }
        if self.expansion_type.is_abl_pinball() {
            self.abl_pinball_plunger_reset_count += 1;
            if self.abl_pinball_plunger_reset_count >= 1789773 / 4 {
                self.abl_pinball_plunger_reset_count = 0;
                if self.abl_pinball_plunger > 0 {
                    self.abl_pinball_plunger -= 1;
                }
            }
        }
        if self.expansion_type.is_sharp_c1_cassette() {
            self.tape_cpu_cycle();
        }
        for idx in 0..2usize {
            let ctype = if idx == 0 { self.controller1_type } else { self.controller2_type };
            if ctype == config::ControllerType::PS2Mouse {
                self.ps2_mouse_port[idx].cpu_cycle();
                self.ps2_mouse_handle_cmd(idx);
            }
        }
    }

    pub(crate) fn ps2_mouse_handle_cmd(&mut self, idx: usize) {
        if let Some(&cmd) = self.ps2_mouse_port[idx].data_from_host.front() {
            match cmd {
                0xEB => {
                    self.ps2_mouse_port[idx].data_from_host.pop_front();
                    self.ps2_mouse_port[idx].data_to_host.clear();
                    let x = -self.ps2_mouse_y_delta[idx];
                    let y = self.ps2_mouse_x_delta[idx];
                    let b = self.ps2_mouse_buttons[idx];
                    let buttons = (b & 1) | ((b & 2) << 1) | ((b & 4) >> 1);
                    let byte1 = (buttons & 7) | 8 | if x < 0 { 0x10 } else { 0 } | if y < 0 { 0x20 } else { 0 };
                    self.ps2_mouse_port[idx].data_to_host.push_back(0xFA);
                    self.ps2_mouse_port[idx].data_to_host.push_back(byte1);
                    self.ps2_mouse_port[idx].data_to_host.push_back(x as u8);
                    self.ps2_mouse_port[idx].data_to_host.push_back(y as u8);
                }
                0xFF => {
                    self.ps2_mouse_port[idx].data_from_host.pop_front();
                    self.ps2_mouse_port[idx].data_to_host.clear();
                    self.ps2_mouse_port[idx].data_to_host.push_back(0xFA);
                    self.ps2_mouse_port[idx].data_to_host.push_back(0xAA);
                    self.ps2_mouse_port[idx].data_to_host.push_back(0x00);
                }
                0xF0 => {
                    self.ps2_mouse_port[idx].data_from_host.pop_front();
                    self.ps2_mouse_port[idx].data_to_host.clear();
                    self.ps2_mouse_port[idx].data_to_host.push_back(0xFA);
                }
                _ => {
                    self.ps2_mouse_port[idx].data_from_host.pop_front();
                    self.ps2_mouse_port[idx].data_to_host.clear();
                }
            }
        }
    }

    pub(crate) fn ps2_mouse_read(&mut self, idx: usize) -> u8 {
        self.ps2_mouse_port[idx].set_host_clock(true);
        let clock = self.ps2_mouse_port[idx].get_clock();
        let data = self.ps2_mouse_port[idx].get_data();
        let bit = if self.ps2_mouse_direction[idx] { !data } else { clock };
        bit as u8
    }

    pub(crate) fn ps2_mouse_write(&mut self, idx: usize, val: u8) {
        self.ps2_mouse_port[idx].set_host_clock(true);
        self.ps2_mouse_direction[idx] = val & 0x04 != 0;
        self.ps2_mouse_port[idx].set_host_data(val & 0x01 != 0);
    }

    pub(crate) fn yuxing_mouse_write(&mut self, idx: usize, val: u8) {
        let prev = self.yuxing_mouse_port[idx];
        self.yuxing_mouse_port[idx] = val;
        if val & 4 == 0 && prev & 1 == 0 && val & 1 != 0 {
            if self.yuxing_mouse_bits[idx].is_empty() {
                let amount_y = self.yuxing_mouse_y_mov[idx].clamp(-127, 127);
                let amount_x = self.yuxing_mouse_x_mov[idx].clamp(-127, 127);
                let b = self.yuxing_mouse_buttons.lock().unwrap();
                let hw = b[idx];
                drop(b);
                let byte0 = 0x40
                    | if hw & 1 != 0 { 0x20 } else { 0 }
                    | if hw & 2 != 0 { 0x10 } else { 0 }
                    | (amount_x as u8 >> 4 & 0x0C)
                    | (amount_y as u8 >> 6 & 0x03);
                let byte1 = amount_y as u8 & 0x3F;
                let byte2 = amount_x as u8 & 0x3F;
                Self::add_byte_to_yuxing_queue(&mut self.yuxing_mouse_bits[idx], byte0);
                Self::add_byte_to_yuxing_queue(&mut self.yuxing_mouse_bits[idx], byte1);
                Self::add_byte_to_yuxing_queue(&mut self.yuxing_mouse_bits[idx], byte2);
                self.yuxing_mouse_y_mov[idx] -= amount_y;
                self.yuxing_mouse_x_mov[idx] -= amount_x;
            } else {
                self.yuxing_mouse_bits[idx].pop_front();
            }
        }
    }

    fn add_byte_to_yuxing_queue(queue: &mut VecDeque<bool>, what: u8) {
        queue.push_back(false);
        let mut v = what;
        for _ in 0..7 {
            queue.push_back(v & 0x40 != 0);
            v <<= 1;
        }
        queue.push_back(true);
    }

    pub(crate) fn belsonic_mouse_write(&mut self, idx: usize, val: u8) {
        let strobe_active = val & 1 != 0 && val & 2 == 0 && val & 4 == 0;
        if self.belsonic_mouse_strobe[idx] != 0 && val & 1 == 0 {
            self.belsonic_mouse_bitptr[idx] = 0;
            let amount_y = self.belsonic_mouse_y_mov[idx].clamp(-31, 31);
            let amount_x = self.belsonic_mouse_x_mov[idx].clamp(-31, 31);
            let b = self.belsonic_mouse_buttons.lock().unwrap();
            let hw = b[idx];
            drop(b);
            let delta_moving = amount_x > 1 || amount_x < -1 || amount_y > 1 || amount_y < -1;
            let byte_num = self.belsonic_mouse_byte_num[idx];
            if delta_moving || byte_num != 0 {
                match byte_num {
                    0 => {
                        let byte = 1
                            | ((amount_y.abs() as u8) >> 2 & 0x04)
                            | if amount_y < 0 { 0x08 } else { 0 }
                            | (amount_x.abs() as u8) & 0x10
                            | if amount_x < 0 { 0x20 } else { 0 }
                            | (((hw & 1) as u8) << 7)
                            | (((hw & 2) as u8) << 6);
                        self.belsonic_mouse_bits[idx] = byte as u32;
                        self.belsonic_mouse_byte_num[idx] = 1;
                    }
                    1 => {
                        let byte = 2 | ((amount_x.abs() as u8) << 2 & 0x3C);
                        self.belsonic_mouse_bits[idx] = byte as u32;
                        self.belsonic_mouse_byte_num[idx] = 2;
                    }
                    _ => {
                        let byte = 3 | ((amount_y.abs() as u8) << 2 & 0x3C);
                        self.belsonic_mouse_bits[idx] = byte as u32;
                        self.belsonic_mouse_y_mov[idx] -= amount_y;
                        self.belsonic_mouse_x_mov[idx] -= amount_x;
                        self.belsonic_mouse_byte_num[idx] = 0;
                    }
                }
            } else {
                let byte = if amount_y < 0 { 0x0C } else { 0 }
                    | if amount_y > 0 { 0x08 } else { 0 }
                    | if amount_x < 0 { 0x30 } else { 0 }
                    | if amount_x > 0 { 0x20 } else { 0 }
                    | (((hw & 1) as u8) << 7)
                    | (((hw & 2) as u8) << 6);
                self.belsonic_mouse_bits[idx] = byte as u32;
                self.belsonic_mouse_y_mov[idx] -= amount_y;
                self.belsonic_mouse_x_mov[idx] -= amount_x;
                self.belsonic_mouse_byte_num[idx] = 0;
            }
        }
        self.belsonic_mouse_strobe[idx] = strobe_active as u8;
    }

    pub(crate) fn megabook_mouse_write(&mut self, idx: usize, val: u8) {
        let strobe_active = val & 1 != 0 && val & 2 == 0 && val & 4 == 0;
        if self.megabook_mouse_strobe[idx] != 0 && val & 1 == 0 {
            self.megabook_mouse_bitptr[idx] = 0;
            let amount_y = self.megabook_mouse_y_mov[idx].clamp(-31, 31);
            let amount_x = self.megabook_mouse_x_mov[idx].clamp(-31, 31);
            let b = self.megabook_mouse_buttons.lock().unwrap();
            let hw = b[idx];
            drop(b);
            let delta_moving = amount_x > 1 || amount_x < -1 || amount_y > 1 || amount_y < -1;
            let byte_num = self.megabook_mouse_byte_num[idx];
            if delta_moving || byte_num != 0 {
                match byte_num {
                    0 => {
                        let byte = (1 << 4)
                            | ((amount_y.abs() as u8) >> 4 & 0x01)
                            | if amount_y < 0 { 0x02 } else { 0 }
                            | ((amount_x.abs() as u8) >> 2 & 0x04)
                            | if amount_x < 0 { 0x08 } else { 0 }
                            | (((hw & 1) as u8) << 7)
                            | (((hw & 2) as u8) << 6);
                        self.megabook_mouse_bits[idx] = byte as u32;
                        self.megabook_mouse_byte_num[idx] = 1;
                    }
                    1 => {
                        let byte = (2 << 4) | ((amount_x.abs() as u8) & 0x0F);
                        self.megabook_mouse_bits[idx] = byte as u32;
                        self.megabook_mouse_byte_num[idx] = 2;
                    }
                    _ => {
                        let byte = (3 << 4) | ((amount_y.abs() as u8) & 0x0F);
                        self.megabook_mouse_bits[idx] = byte as u32;
                        self.megabook_mouse_y_mov[idx] -= amount_y;
                        self.megabook_mouse_x_mov[idx] -= amount_x;
                        self.megabook_mouse_byte_num[idx] = 0;
                    }
                }
            } else {
                let byte = if amount_y < 0 { 0x03 } else { 0 }
                    | if amount_y > 0 { 0x02 } else { 0 }
                    | if amount_x < 0 { 0x0C } else { 0 }
                    | if amount_x > 0 { 0x08 } else { 0 }
                    | (((hw & 1) as u8) << 7)
                    | (((hw & 2) as u8) << 6);
                self.megabook_mouse_bits[idx] = byte as u32;
                self.megabook_mouse_y_mov[idx] -= amount_y;
                self.megabook_mouse_x_mov[idx] -= amount_x;
                self.megabook_mouse_byte_num[idx] = 0;
            }
        }
        self.megabook_mouse_strobe[idx] = strobe_active as u8;
    }

    pub(crate) fn yuxing_mouse_read(&self, idx: usize) -> u8 {
        if self.yuxing_mouse_port[idx] & 4 != 0 {
            let b = self.yuxing_mouse_buttons.lock().unwrap();
            let hw = b[idx];
            drop(b);
            if hw != 0 || self.yuxing_mouse_y_mov[idx] != 0 || self.yuxing_mouse_x_mov[idx] != 0 {
                return 1;
            } else {
                return 0;
            }
        }
        if self.yuxing_mouse_port[idx] & 1 != 0 && !self.yuxing_mouse_bits[idx].is_empty() {
            let front = self.yuxing_mouse_bits[idx][0];
            return if front { 0 } else { 1 };
        }
        0
    }

    pub(crate) fn belsonic_mouse_read(&mut self, idx: usize) -> u8 {
        if self.belsonic_mouse_bitptr[idx] < 8 {
            let bit = (self.belsonic_mouse_bits[idx] << self.belsonic_mouse_bitptr[idx] >> 7 & 1) as u8;
            self.belsonic_mouse_bitptr[idx] += 1;
            bit
        } else {
            0
        }
    }

    pub(crate) fn megabook_mouse_read(&mut self, idx: usize) -> u8 {
        if self.megabook_mouse_bitptr[idx] < 8 {
            let bit = (self.megabook_mouse_bits[idx] << self.megabook_mouse_bitptr[idx] >> 7 & 1) as u8;
            self.megabook_mouse_bitptr[idx] += 1;
            bit
        } else {
            0
        }
    }

    pub(crate) fn fold_mouse_deltas(&mut self) {
        // ps2 mouse
        {
            let dx = &mut *self.ps2_mouse_delta_x.lock().unwrap();
            let dy = &mut *self.ps2_mouse_delta_y.lock().unwrap();
            let b = self.ps2_mouse_acc_buttons.lock().unwrap();
            for i in 0..2usize {
                let raw_x = dx[i].round() as i32;
                let raw_y = dy[i].round() as i32;
                self.ps2_mouse_x_delta[i] = (raw_x >> 1) | (raw_x & 1);
                self.ps2_mouse_y_delta[i] = (raw_y >> 1) | (raw_y & 1);
                self.ps2_mouse_buttons[i] = b[i];
                dx[i] = 0.0;
                dy[i] = 0.0;
            }
        }
        // yuxing mouse
        {
            let dx = &mut *self.yuxing_mouse_delta_x.lock().unwrap();
            let dy = &mut *self.yuxing_mouse_delta_y.lock().unwrap();
            for i in 0..2usize {
                let dxi = dx[i].round() as i32;
                let dyi = dy[i].round() as i32;
                self.yuxing_mouse_x_mov[i] = self.yuxing_mouse_x_mov[i].saturating_add(dxi);
                self.yuxing_mouse_y_mov[i] = self.yuxing_mouse_y_mov[i].saturating_add(dyi);
                dx[i] = 0.0;
                dy[i] = 0.0;
            }
        }
        // belsonic mouse
        {
            let dx = &mut *self.belsonic_mouse_delta_x.lock().unwrap();
            let dy = &mut *self.belsonic_mouse_delta_y.lock().unwrap();
            for i in 0..2usize {
                let dxi = dx[i].round() as i32;
                let dyi = dy[i].round() as i32;
                self.belsonic_mouse_x_mov[i] = self.belsonic_mouse_x_mov[i].saturating_add(dxi);
                self.belsonic_mouse_y_mov[i] = self.belsonic_mouse_y_mov[i].saturating_add(dyi);
                dx[i] = 0.0;
                dy[i] = 0.0;
            }
        }
        // megabook mouse
        {
            let dx = &mut *self.megabook_mouse_delta_x.lock().unwrap();
            let dy = &mut *self.megabook_mouse_delta_y.lock().unwrap();
            for i in 0..2usize {
                let dxi = dx[i].round() as i32;
                let dyi = dy[i].round() as i32;
                self.megabook_mouse_x_mov[i] = self.megabook_mouse_x_mov[i].saturating_add(dxi);
                self.megabook_mouse_y_mov[i] = self.megabook_mouse_y_mov[i].saturating_add(dyi);
                dx[i] = 0.0;
                dy[i] = 0.0;
            }
        }
    }

    pub(crate) fn save_ps2_port(&self, idx: usize, out: &mut Vec<u8>) {
        let p = &self.ps2_mouse_port[idx];
        out.push(if p.host_clock { 1 } else { 0 });
        out.push(if p.host_data { 1 } else { 0 });
        out.push(if p.device_clock { 1 } else { 0 });
        out.push(if p.device_data { 1 } else { 0 });
        out.extend_from_slice(&p.state.to_le_bytes());
        out.extend_from_slice(&p.cycles.to_le_bytes());
        out.push(p.latch);
        out.push(p.one_bits);
        let fh: Vec<u8> = p.data_from_host.iter().copied().collect();
        out.push(fh.len().min(255) as u8);
        for &b in fh.iter().take(255) { out.push(b); }
        let th: Vec<u8> = p.data_to_host.iter().copied().collect();
        out.push(th.len().min(255) as u8);
        for &b in th.iter().take(255) { out.push(b); }
    }

    pub(crate) fn load_ps2_port(&mut self, idx: usize, read_u8: &mut dyn FnMut() -> Result<u8, String>) -> Result<(), String> {
        self.ps2_mouse_port[idx].host_clock = read_u8()? != 0;
        self.ps2_mouse_port[idx].host_data = read_u8()? != 0;
        self.ps2_mouse_port[idx].device_clock = read_u8()? != 0;
        self.ps2_mouse_port[idx].device_data = read_u8()? != 0;
        self.ps2_mouse_port[idx].state = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ps2_mouse_port[idx].cycles = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.ps2_mouse_port[idx].latch = read_u8()?;
        self.ps2_mouse_port[idx].one_bits = read_u8()?;
        self.ps2_mouse_port[idx].data_from_host.clear();
        let mut len = read_u8()?;
        while len > 0 { self.ps2_mouse_port[idx].data_from_host.push_back(read_u8()?); len -= 1; }
        self.ps2_mouse_port[idx].data_to_host.clear();
        let mut len = read_u8()?;
        while len > 0 { self.ps2_mouse_port[idx].data_to_host.push_back(read_u8()?); len -= 1; }
        Ok(())
    }

    pub fn tape_play(&mut self, path: std::path::PathBuf, file_format: u8) {
        self.tape_stop();
        if let Ok(data) = std::fs::read(&path) {
            self.sharpc1_tape_data = data;
            self.sharpc1_tape_bits = (self.sharpc1_tape_data.len() as u32).wrapping_mul(8);
            self.sharpc1_tape_position = 0;
            self.sharpc1_tape_state = 1;
            self.sharpc1_tape_file_format = file_format;
            self.sharpc1_tape_path = Some(path);
        }
    }

    pub fn tape_record(&mut self, path: std::path::PathBuf, file_format: u8) {
        self.tape_stop();
        self.sharpc1_tape_data.clear();
        self.sharpc1_tape_state = 2;
        self.sharpc1_tape_file_format = file_format;
        self.sharpc1_tape_path = Some(path);
    }

    pub fn tape_stop(&mut self) {
        if self.sharpc1_tape_state == 2 {
            if let Some(path) = self.sharpc1_tape_path.clone() {
                let mut out: Vec<u8> = Vec::new();
                if self.sharpc1_tape_file_format == 2 {
                    let mut count: u32 = 0;
                    for &byte in self.sharpc1_tape_data.iter() {
                        for bit in 0..8 {
                            let level = if byte & (0x80 >> bit) != 0 { 0.50f32 } else { -0.50f32 };
                            count += 176;
                            if count >= 39375 {
                                count -= 39375;
                                let sample = ((level * 127.0) - 128.0) as i16 as u8;
                                out.push(sample);
                            }
                        }
                    }
                    let mut wav = Vec::with_capacity(44 + out.len());
                    wav.extend_from_slice(b"RIFF");
                    wav.extend_from_slice(&((36 + out.len() as u32).to_le_bytes()));
                    wav.extend_from_slice(b"WAVEfmt ");
                    wav.extend_from_slice(&20u32.to_le_bytes());
                    wav.extend_from_slice(&1u16.to_le_bytes());
                    wav.extend_from_slice(&1u16.to_le_bytes());
                    wav.extend_from_slice(&8000u32.to_le_bytes());
                    wav.extend_from_slice(&8000u32.to_le_bytes());
                    wav.extend_from_slice(&1u16.to_le_bytes());
                    wav.extend_from_slice(&8u16.to_le_bytes());
                    wav.extend_from_slice(b"data");
                    wav.extend_from_slice(&(out.len() as u32).to_le_bytes());
                    wav.extend_from_slice(&out);
                    let _ = std::fs::write(&path, &wav);
                } else {
                    out = self.sharpc1_tape_data.clone();
                    let _ = std::fs::write(&path, &out);
                }
            }
        }
        self.sharpc1_tape_data.clear();
        self.sharpc1_tape_bits = 0;
        self.sharpc1_tape_position = 0;
        self.sharpc1_tape_level = false;
        self.sharpc1_tape_state = 0;
        self.sharpc1_tape_path = None;
    }

    pub fn tape_cpu_cycle(&mut self) {
        match self.sharpc1_tape_state {
            2 => {
                if (self.sharpc1_tape_bits & 7) == 0 {
                    self.sharpc1_tape_data.push(0);
                }
                let byte_idx = (self.sharpc1_tape_position >> 3) as usize;
                let bit_mask = 0x80 >> (self.sharpc1_tape_position & 7);
                if byte_idx < self.sharpc1_tape_data.len() {
                    if self.sharpc1_tape_level {
                        self.sharpc1_tape_data[byte_idx] |= bit_mask;
                    } else {
                        self.sharpc1_tape_data[byte_idx] &= !bit_mask;
                    }
                }
                self.sharpc1_tape_position = self.sharpc1_tape_position.wrapping_add(1);
                self.sharpc1_tape_bits = self.sharpc1_tape_bits.wrapping_add(1);
            }
            1 => {
                if self.sharpc1_tape_position < self.sharpc1_tape_bits {
                    let byte_idx = (self.sharpc1_tape_position >> 3) as usize;
                    self.sharpc1_tape_level = if byte_idx < self.sharpc1_tape_data.len() {
                        (self.sharpc1_tape_data[byte_idx] & (0x80 >> (self.sharpc1_tape_position & 7))) != 0
                    } else {
                        false
                    };
                } else {
                    self.tape_stop();
                }
                self.sharpc1_tape_position = self.sharpc1_tape_position.wrapping_add(1);
            }
            _ => {}
        }
    }

    pub fn tape_output(&mut self, level: bool) {
        if self.sharpc1_tape_state == 2 {
            self.store_apu_registers(0x4011, if level { 1 } else { 0 });
        }
        self.sharpc1_tape_level = level;
    }

    pub fn tape_input(&mut self) -> bool {
        if self.sharpc1_tape_state == 1 {
            self.store_apu_registers(0x4011, if self.sharpc1_tape_level { 1 } else { 0 });
        }
        self.sharpc1_tape_level
    }

    pub fn set_audio_output(
        &mut self,
                buffer: std::sync::Arc<std::sync::Mutex<crate::audio::AudioRingBuffer>>,
        sample_rate: f64,
    ) {
        self.audio_buffer = Some(buffer);
        self.audio_host_sample_rate = sample_rate;

        let sr = sample_rate as f32;
        let dt = 1.0 / sr;
        
        let mut blip = crate::blip::BlipBuf::new(crate::blip::BlipBuf::MAX_FRAME);
        blip.set_rates(self.cpu_clock(), sample_rate);
        self.blip = Some(blip);

        self.filter_lp_alpha = dt / ((1.0 / (2.0 * std::f32::consts::PI * 14000.0)) + dt);

        self.filter_hp1_alpha = (1.0 / (2.0 * std::f32::consts::PI * 440.0)) / ((1.0 / (2.0 * std::f32::consts::PI * 440.0)) + dt);

                self.filter_hp2_alpha = (1.0 / (2.0 * std::f32::consts::PI * 90.0)) / ((1.0 / (2.0 * std::f32::consts::PI * 90.0)) + dt);

        self.audio_cycles_accumulator = 0.0;
        self.audio_sample_accumulator = 0.0;
        self.audio_sample_count = 0.0;
        self.audio_frame_cycle = 0;
        self.audio_previous_output = 0;
        if let Some(ref mut blip) = self.blip {
            blip.clear();
        }
        self.reset_audio();
    }

    pub fn reset_audio(&mut self) {
        if let Some(ref buffer) = self.audio_buffer {
            let prime =
                ((self.audio_host_sample_rate * 0.03) as usize).max(256);
            if let Ok(mut ring) = buffer.lock() {
                ring.clear_and_reset();
                ring.fill_silence(prime);
            }
        }
        self.audio_frame_cycle = 0;
        self.audio_previous_output = 0;
        self.filter_lp_prev_out = 0.0;
        self.filter_hp1_prev_in = 0.0;
        self.filter_hp1_prev_out = 0.0;
        self.filter_hp2_prev_in = 0.0;
        self.filter_hp2_prev_out = 0.0;
        let cpu_clock = self.cpu_clock();
        let host_rate = self.audio_host_sample_rate;
        if let Some(ref mut blip) = self.blip {
            blip.set_rates(cpu_clock, host_rate);
            blip.clear();
        }
    }

    pub fn change_disk(&mut self) {
        if let Some(ref mut cart) = self.cart {
            cart.mapper_chip.change_disk();
        }
    }

    pub fn disk_inserted(&self) -> bool {
        if let Some(ref cart) = self.cart {
            cart.mapper_chip.disk_inserted()
        } else {
            false
        }
    }

    pub fn eject_disk(&mut self) {
        if let Some(ref mut cart) = self.cart {
            cart.mapper_chip.eject_disk();
        }
    }

    pub fn insert_disk(&mut self) {
        if let Some(ref mut cart) = self.cart {
            cart.mapper_chip.insert_disk();
        }
    }

    pub fn insert_coin(&mut self, coin: u8) {
        if coin >= 2 {
            if let Some(ref mut sub) = self.vs_sub_system {
                sub.insert_coin(coin - 2);
                return;
            }
        }
        if let Some(ref mut cart) = self.cart {
            cart.mapper_chip.insert_coin(coin);
        }
    }

    pub fn service_button(&mut self) {
        if let Some(ref mut cart) = self.cart {
            cart.mapper_chip.service_button();
        }
    }

    pub fn service_button_sub(&mut self) {
        if let Some(ref mut sub) = self.vs_sub_system {
            sub.service_button();
        }
    }

    pub fn get_vs_dual_dip_switches(&self) -> u16 {
        let main = self.get_dip_switches() as u16;
        let sub = self.vs_sub_system.as_ref().map_or(0, |s| s.get_dip_switches()) as u16;
        main | (sub << 8)
    }

    pub fn set_vs_dual_dip_switches(&mut self, value: u16) {
        self.set_dip_switches((value & 0xFF) as u8);
        if let Some(ref mut sub) = self.vs_sub_system {
            sub.set_dip_switches(((value >> 8) & 0xFF) as u8);
        }
    }

    pub fn toggle_vs_dual_screen(&mut self) {
        if self.vs_sub_system.is_some() {
            self.vs_dual_screen_select = (self.vs_dual_screen_select + 1) % 3;
        }
    }

    pub fn get_dip_switches(&self) -> u8 {
        if let Some(ref cart) = self.cart {
            cart.mapper_chip.get_dip_switches()
        } else {
            0
        }
    }

    pub fn set_dip_switches(&mut self, value: u8) {
        if let Some(ref mut cart) = self.cart {
            cart.mapper_chip.set_dip_switches(value);
        }
    }

    pub fn set_barcode(&mut self, rcode: &[u8]) -> bool {
        if self.expansion_type.is_barcode_battler() {
            self.set_barcode_battler(rcode);
            return true;
        }
        if let Some(ref mut cart) = self.cart {
            cart.mapper_chip.set_barcode(rcode)
        } else {
            false
        }
    }

    pub fn set_barcode_battler(&mut self, rcode: &[u8]) {
        let barcode_text = std::str::from_utf8(rcode).unwrap_or("");
        let mut stream = [0u8; 200];
        let mut text = String::from(barcode_text);
        text += "EPOCH\r\n";
        text.insert_str(0, &(0..20usize.saturating_sub(text.len())).map(|_| ' ').collect::<String>());
        let mut pos = 0usize;
        for i in 0..20.min(text.len()) {
            let ch = text.as_bytes()[i];
            stream[pos] = 1;
            pos += 1;
            for j in 0..8u8 {
                stream[pos] = !(((ch >> j) & 0x01) as u8);
                pos += 1;
            }
            stream[pos] = 0;
            pos += 1;
        }
        self.barcode_battler_stream = stream;
        self.barcode_battler_insert_cycle = self.master_cycle_counter;
        self.barcode_battler_active = true;
    }

    #[allow(dead_code)]
    pub fn get_vs_ppu_variant(&self) -> u8 {
        self.vs_ppu_variant
    }

    pub fn set_vs_ppu_variant(&mut self, variant: u8) {
        if self.is_vs_system_cart && self.vs_ppu_type != 0xFF {
            let header_variant = match self.vs_ppu_type {
                0x02 => 0, // RP2C04-0001
                0x03 => 1, // RP2C04-0002
                0x04 => 2, // RP2C04-0003
                0x05 => 3, // RP2C04-0004
                _ => 4,    // 0x00, 0x01, 0x06..0x0C: 2C03 / 2C05 RGB
            };
            self.vs_ppu_variant = header_variant;
        } else {
            self.vs_ppu_variant = variant;
        }
        self.refresh_palette_lut();
        if let Some(ref mut sub) = self.vs_sub_system {
            sub.set_vs_ppu_variant(self.vs_ppu_variant);
        }
    }

    pub fn has_dip_switches(&self) -> bool {
        if let Some(ref cart) = self.cart {
            cart.is_vs_system
                || matches!(
                    cart.memory_mapper,
                    45 | 59 | 67 | 68 | 75 | 83 | 90 | 99 | 124 | 151 | 176 | 206 | 242 | 260 | 262 | 264
                        | 270 | 286 | 287 | 288 | 289 | 296 | 319 | 332 | 334 | 338 | 344 | 351 | 357
                        | 360 | 367 | 370 | 380 | 390 | 401 | 411 | 412 | 414 | 421 | 428 | 432 | 435
                        | 443 | 444 | 445 | 447 | 449 | 458 | 460 | 472 | 482 | 488 | 490 | 494 | 555
                        | 568 | 624
                )
        } else {
            false
        }
    }

    pub fn prg_rom_crc32(&self) -> u32 {
        if let Some(ref cart) = self.cart {
            cart.prg_rom_crc32
        } else {
            0
        }
    }

    pub fn memory_mapper(&self) -> u16 {
        if let Some(ref cart) = self.cart {
            cart.memory_mapper
        } else {
            0
        }
    }

    pub fn has_barcode_support(&self) -> bool {
        if self.expansion_type.is_barcode_battler() {
            return true;
        }
        if let Some(ref cart) = self.cart {
            cart.memory_mapper == 157
        } else {
            false
        }
    }


    // autofire gating
    pub fn controller_sampled(&self, raw: u8) -> u8 {
        if self.movie.is_providing_input() {
            return raw;
        }
        if self.autofire_enabled.load(Ordering::Relaxed) && !self.rapid_alternator {
            raw & !0x03
        } else {
            raw
        }
    }

    pub fn get_vs_controller_bytes(&self) -> (u8, u8) {
        let mut p1 = self.controller_port1.load(Ordering::Relaxed);
        let mut p2 = self.controller_port2.load(Ordering::Relaxed);

        if !self.is_vs_system_cart {
            return (p1, p2);
        }

        if self.vs_input_type != 7 && self.controller1_type != crate::config::ControllerType::Zapper {
            p1 = (p1 & !0x30) | ((p1 & 0x20) >> 1) | ((p1 & 0x10) << 1);
        }
        if self.controller2_type != crate::config::ControllerType::Zapper {
            p2 = (p2 & !0x30) | ((p2 & 0x20) >> 1) | ((p2 & 0x10) << 1);
        }

        if self.vs_input_type == 6 {
            let p1_orig = p1;
            p1 &= !0x40;
            p2 = (p2 & !0x80) | ((p1_orig & 0x40) << 1);
        } else if self.vs_input_type == 5 {
            let new_p1 = (p2 & 0xCF) | (p1 & 0x30);
            let new_p2 = (p1 & 0xCF) | (p2 & 0x30);
            p1 = new_p1;
            p2 = new_p2;
        }

        if self.vs_flags == 4 {
            p1 |= 0x10;
            p2 |= 0x10;
        }

        (p1, p2)
    }

    fn movie_capture_frame(&self) -> crate::movie::FrameInput {
        crate::movie::FrameInput {
            ports: vec![
                crate::movie::nes_pad_byte_to_vec(self.controller_port1.load(Ordering::Relaxed)),
                crate::movie::nes_pad_byte_to_vec(self.controller_port2.load(Ordering::Relaxed)),
                crate::movie::nes_pad_byte_to_vec(self.controller_port3.load(Ordering::Relaxed)),
                crate::movie::nes_pad_byte_to_vec(self.controller_port4.load(Ordering::Relaxed)),
            ],
        }
    }

    fn movie_inject_frame(&mut self, input: &crate::movie::FrameInput) {
        for (pi, d) in self.movie.file.devices.iter().enumerate() {
            if d.kind != "NES_PAD" {
                continue;
            }
            let buttons = match input.ports.get(pi) {
                Some(b) => b,
                None => continue,
            };
            let byte = crate::movie::nes_pad_vec_to_byte(buttons);
            match d.slot.as_str() {
                "port1" => self.controller_port1.store(byte, Ordering::Relaxed),
                "port2" => self.controller_port2.store(byte, Ordering::Relaxed),
                "port3" => self.controller_port3.store(byte, Ordering::Relaxed),
                "port4" => self.controller_port4.store(byte, Ordering::Relaxed),
                "adapter1" => self.expansion_adapter_ports[0].store(byte, Ordering::Relaxed),
                "adapter2" => self.expansion_adapter_ports[1].store(byte, Ordering::Relaxed),
                "adapter3" => self.expansion_adapter_ports[2].store(byte, Ordering::Relaxed),
                "adapter4" => self.expansion_adapter_ports[3].store(byte, Ordering::Relaxed),
                _ => {}
            }
        }
    }

    fn apply_movie_event(&mut self, ev: &crate::movie::AcmEvent) {
        println!("Frame {:5}: Event {:?}", ev.frame, ev.kind);
        match ev.kind {
            crate::movie::AcmEventKind::SoftReset | crate::movie::AcmEventKind::HardReset => self.reset(),
            crate::movie::AcmEventKind::Power => self.power_cycle(crate::config::load_initial_ram()),
            crate::movie::AcmEventKind::FdsInsert => self.insert_disk(),
            crate::movie::AcmEventKind::FdsEject => self.eject_disk(),
            crate::movie::AcmEventKind::FdsSwapSide => self.change_disk(),
            crate::movie::AcmEventKind::VsInsertCoin1 => self.insert_coin(0),
            crate::movie::AcmEventKind::VsInsertCoin2 => self.insert_coin(1),
            crate::movie::AcmEventKind::VsService => self.service_button(),
        }
    }

    fn snapshot_movie_rom_info(&mut self) {
        if let Some(cart) = &self.cart {
            self.movie.file.rom_title = cart.name.clone();
            self.movie.file.rom_hash = format!("crc32:{:08X}", cart.prg_rom_crc32);
        }
    }

    pub fn movie_start_recording(&mut self) {
        let power_on = self.movie.file.power_on;
        self.movie.start_new_recording();
        self.movie.file.power_on = power_on;
        if power_on {
            self.movie.record_event(crate::movie::AcmEventKind::Power);
            self.power_cycle(crate::config::load_initial_ram());
        }
        self.snapshot_movie_rom_info();
    }

    pub fn movie_rom_mismatch_warning(&self) -> Option<String> {
        let file = &self.movie.file;
        let cart = match self.cart.as_ref() {
            Some(c) => c,
            None => {
                if !file.rom_hash.is_empty() || !file.rom_title.is_empty() {
                    return Some("WARNING: This movie was recorded for a specific ROM, but no ROM is currently loaded.".to_string());
                }
                return None;
            }
        };

        let prg_crc = format!("crc32:{:08X}", cart.prg_rom_crc32);
        let prg_chr_crc = format!("crc32:{:08X}", cart.prg_chr_crc32);
        let overall_crc = format!("crc32:{:08X}", cart.overall_crc32);

        let prg_chr_md5 = if cart.chr_rom.is_empty() {
            crate::status_viewer::md5_hex(&cart.prg_rom)
        } else {
            let mut combined = Vec::with_capacity(cart.prg_rom.len() + cart.chr_rom.len());
            combined.extend_from_slice(&cart.prg_rom);
            combined.extend_from_slice(&cart.chr_rom);
            crate::status_viewer::md5_hex(&combined)
        };
        let md5_str = format!("md5:{}", prg_chr_md5);
        let prg_md5_str = format!("md5:{}", crate::status_viewer::md5_hex(&cart.prg_rom));

        let candidate_hashes = [
            prg_crc.as_str(),
            prg_chr_crc.as_str(),
            overall_crc.as_str(),
            md5_str.as_str(),
            prg_md5_str.as_str(),
        ];

        crate::movie::rom_mismatch_warning(
            &file.rom_title,
            &file.rom_hash,
            &cart.name,
            &candidate_hashes,
            &prg_crc,
        )
    }

    fn run_vs_dual_frame_body(&mut self) {
        let mut sub = match self.vs_sub_system.take() {
            Some(s) => s,
            None => return,
        };

        sub.frame_advance_reached_vblank = false;
        sub.frame_had_nmi = false;

        while !(self.cpu_clock == 12 && self.ppu_clock == 4) {
            self.emulator_core_ntsc();
            if self.breakpoint_hit || self.frame_advance_reached_vblank {
                break;
            }
        }
        while !(sub.cpu_clock == 12 && sub.ppu_clock == 4) {
            sub.emulator_core_ntsc();
            if sub.breakpoint_hit || sub.frame_advance_reached_vblank {
                break;
            }
        }

        while !self.frame_advance_reached_vblank {
            if self.total_cycles <= sub.total_cycles {
                self.step_cpu_cycle_ntsc();
                if self.breakpoint_hit {
                    break;
                }
            } else {
                sub.step_cpu_cycle_ntsc();
                if sub.breakpoint_hit {
                    break;
                }
            }
        }

        while self.ppu_scanline != self.pre_render_sl && self.ppu_scanline != 0 {
            if self.total_cycles <= sub.total_cycles {
                self.step_cpu_cycle_ntsc();
                if self.breakpoint_hit {
                    break;
                }
            } else {
                sub.step_cpu_cycle_ntsc();
                if sub.breakpoint_hit {
                    break;
                }
            }
        }

        while self.ppu_scanline != 0 {
            if self.breakpoint_hit {
                break;
            }
            if self.total_cycles <= sub.total_cycles {
                self.emulator_core_ntsc();
            } else {
                sub.emulator_core_ntsc();
            }
        }

        while sub.ppu_scanline != 0 && sub.total_cycles < self.total_cycles + 500 {
            sub.step_cpu_cycle_ntsc();
        }

        sub.completed_frames = sub.completed_frames.wrapping_add(1);
        self.vs_sub_system = Some(sub);
    }

    // run one frame!
    pub fn core_frame_advance(&mut self) {
        crate::movie::LIVE_INPUT_LOCK.store(
            self.movie.read_only && self.movie.is_providing_input(),
            std::sync::atomic::Ordering::Relaxed,
        );
        // movie capture/inject (frame-aligned, pre-sampled raw input)
        match self.movie.mode {
            crate::movie::MovieMode::Recording => {
                let input = self.movie_capture_frame();
                self.movie.file.frames.push(input);
                self.movie.cursor += 1;
                self.movie.dirty = true;
            }
            crate::movie::MovieMode::Playing => {
                for ev in self.movie.events_at(self.movie.cursor) {
                    self.apply_movie_event(&ev);
                }
                let input = self.movie.input_at(self.movie.cursor);
                self.movie_inject_frame(&input);
                self.movie.cursor = (self.movie.cursor + 1).min(self.movie.file.frames.len() as u64);
            }
            crate::movie::MovieMode::RecordingFromPlayback => {
                if self.movie.cursor < self.movie.file.frames.len() as u64 {
                    for ev in self.movie.events_at(self.movie.cursor) {
                        self.apply_movie_event(&ev);
                    }
                    let input = self.movie.input_at(self.movie.cursor);
                    self.movie_inject_frame(&input);
                } else {
                    let input = self.movie_capture_frame();
                    self.movie.file.frames.push(input);
                    self.movie.dirty = true;
                }
                self.movie.cursor += 1;
            }
            crate::movie::MovieMode::None => {}
        }
        let mut bogo = self.zapper_bogo.load(Ordering::Relaxed);
        while bogo > 0 {
            match self.zapper_bogo.compare_exchange_weak(bogo, bogo - 1, Ordering::Relaxed, Ordering::Relaxed) {
                Ok(_) => break,
                Err(v) => bogo = v,
            }
        }
        self.frame_advance_reached_vblank = false;
        self.frame_had_nmi = false;
        if !self.last_frame_was_lag {
            self.rapid_alternator = !self.rapid_alternator;
        }
        let nsf_paused = self.is_nsf_cart && self.nsf_player.as_ref().map_or(false, |p| p.is_paused);
        if !nsf_paused {
            if self.vs_sub_system.is_some() {
                self.run_vs_dual_frame_body();
            } else if self.is_pal() {
                while !self.frame_advance_reached_vblank {
                    self.step_cpu_cycle_pal();
                    if self.breakpoint_hit {
                        break;
                    }
                }
                while self.ppu_scanline != self.pre_render_sl && self.ppu_scanline != 0 {
                    self.step_cpu_cycle_pal();
                    if self.breakpoint_hit {
                        break;
                    }
                }
                while self.ppu_scanline == self.pre_render_sl && self.ppu_dot < 337 {
                    if self.breakpoint_hit {
                        break;
                    }
                    self.step_cpu_cycle_pal();
                }
                while self.ppu_scanline != 0 {
                    if self.breakpoint_hit {
                        break;
                    }
                    self.emulator_core_pal();
                }
            } else if self.is_dendy() {
                while !(self.cpu_clock == 15 && self.ppu_clock == 5) {
                    self.emulator_core_dendy();
                    if self.breakpoint_hit || self.frame_advance_reached_vblank {
                        break;
                    }
                }
                while !self.frame_advance_reached_vblank {
                    self.step_cpu_cycle_dendy();
                    if self.breakpoint_hit {
                        break;
                    }
                }
                while self.ppu_scanline != self.pre_render_sl && self.ppu_scanline != 0 {
                    self.step_cpu_cycle_dendy();
                    if self.breakpoint_hit {
                        break;
                    }
                }
                while self.ppu_scanline == self.pre_render_sl && self.ppu_dot < 338 {
                    if self.breakpoint_hit {
                        break;
                    }
                    self.step_cpu_cycle_dendy();
                }
                while self.ppu_scanline != 0 {
                    if self.breakpoint_hit {
                        break;
                    }
                    self.emulator_core_dendy();
                }
            } else {
                while !(self.cpu_clock == 12 && self.ppu_clock == 4) {
                    self.emulator_core_ntsc();
                    if self.breakpoint_hit || self.frame_advance_reached_vblank {
                        break;
                    }
                }
                while !self.frame_advance_reached_vblank {
                    self.step_cpu_cycle_ntsc();
                    if self.breakpoint_hit {
                        break;
                    }
                }
                while self.ppu_scanline != self.pre_render_sl && self.ppu_scanline != 0 {
                    self.step_cpu_cycle_ntsc();
                    if self.breakpoint_hit {
                        break;
                    }
                }
                while self.ppu_scanline == self.pre_render_sl && self.ppu_dot < 338 {
                    if self.breakpoint_hit {
                        break;
                    }
                    self.step_cpu_cycle_ntsc();
                }
                while self.ppu_scanline != 0 {
                    if self.breakpoint_hit {
                        break;
                    }
                    self.emulator_core_ntsc();
                }
            }
        }
        self.completed_frames = self.completed_frames.wrapping_add(1);
        self.last_frame_was_lag = !self.frame_had_nmi;
        if self.last_frame_was_lag {
            self.lag_frames = self.lag_frames.wrapping_add(1);
        }
        self.video_phase = if self.is_pal() || self.is_dendy() {
            (self.completed_frames & 1) as u32
        } else {
            (self.ppu_dot_count.wrapping_sub(82181) % 3) as u32
        };

        if self.is_nsf_cart {
            let fps = if self.is_pal() { 50.0 } else { 60.0988 };
            let auto_action = if let Some(ref mut player) = self.nsf_player {
                let action = player.update_frame(fps);
                player.draw_hud(&mut self.screen, fps);
                action
            } else {
                None
            };
            if let Some(action) = auto_action {
                self.nsf_action(action);
            }
        }
    }

    pub fn init_nsf_track(&mut self, track: u8) {
        if !self.is_nsf_cart {
            return;
        }
        if let Some(ref mut player) = self.nsf_player {
            player.select_track(track);
        }
        if let Some(ref mut cart) = self.cart {
            cart.mapper_chip.init_nsf_track(track);
        }

        self.a = track;
        self.x = if self.is_pal() { 1 } else { 0 };
        self.y = 0;
        self.stack_pointer = 0xFD;
        self.program_counter = 0x4100;

        self.flag_carry = false;
        self.flag_zero = false;
        self.flag_interrupt = true;
        self.flag_decimal = false;
        self.flag_overflow = false;
        self.flag_negative = false;

        self.cpu_read = true;
        self.do_brk = false;
        self.do_nmi = false;
        self.do_irq = false;
        self.do_reset = false;
        self.first_cycle_of_oam_dma = false;
        self.do_oam_dma = false;
        self.do_dmc_dma = false;
        self.operation_cycle = 0;

        self.ram.fill(0);

        for addr in 0x4000..=0x4013 {
            self.store(0, addr);
        }
        self.store(0, 0x4015);
        self.store(0x0F, 0x4015);
        self.store(0x40, 0x4017);

        self.store(0, 0x2000);
        self.store(0, 0x2001);
    }

    pub fn nsf_action(&mut self, action: crate::nsf_player::NsfPlayerAction) {
        if !self.is_nsf_cart {
            return;
        }
        let track_to_init = if let Some(ref mut player) = self.nsf_player {
            player.handle_action(action)
        } else {
            None
        };
        if let Some(track) = track_to_init {
            self.init_nsf_track(track);
        }
    }

    pub fn set_theme(&mut self, theme_name: &str) {
        self.current_theme = theme_name.to_string();
        if let Some(ref mut player) = self.nsf_player {
            player.set_theme(theme_name);
        }
    }

    #[inline(always)]
    fn tick_mapper_cpu_clock(&mut self) {
        if !(self.mapper_needs_cpu_clock || self.is_vs_system_cart) {
            return;
        }
        if let Some(cart) = self.cart.as_mut() {
            let irq = cart.mapper_chip.cpu_clock(1);
            if cart.mapper_chip.cpu_clock_irq_level() {
                self.irq_level_detector = irq;
            } else if irq {
                self.irq_level_detector = true;
            }
        }
    }

    #[inline(always)]
    fn tick_mapper_cpu_clock_rise(&mut self) {
        if !self.mapper_needs_cpu_clock_rise {
            return;
        }
        if let Some(cart) = self.cart.as_mut() {
            if cart.mapper_chip.cpu_clock_rise(self.ppu_address_bus) {
                self.irq_level_detector = true;
            }
        }
    }

    #[inline]
    pub fn step_cpu_cycle(&mut self) {
        if self.is_pal() {
            self.step_cpu_cycle_pal();
        } else if self.is_dendy() {
            self.step_cpu_cycle_dendy();
        } else {
            self.step_cpu_cycle_ntsc();
        }
    }

    #[inline]
    pub fn step_cpu_cycle_ntsc(&mut self) {
        if self.cpu_clock == 12 && self.ppu_clock == 4 {
            self.emulator_core_ntsc();
            if self.cpu_clock == 1 && self.ppu_clock == 1 {
                self.ppu_clock = 2;
                self.emulate_half_ppu();
                self.cpu_clock = 4;
                self.nmi_line |= self.ppu_control_nmi_enabled && self.ppu_status_vblank;
                if self.operation_cycle == 0 && !(self.ppu_control_nmi_enabled && self.ppu_status_vblank) {
                    self.nmi_line = false;
                }
                self.ppu_clock = 0;
                self.emulate_ppu();
                self.cpu_clock = 6;
                self.ppu_clock = 2;
                self.emulate_half_ppu();
                self.cpu_clock = 7;
                self.irq_line = self.irq_level_detector || self.vs_cross_irq_in.load(Ordering::Relaxed);
                if self.apu_status_frame_interrupt && !self.apu_frame_counter_inhibit_irq {
                    self.irq_level_detector = true;
                }
                self.tick_mapper_cpu_clock_rise();
                self.cpu_clock = 8;
                self.ppu_clock = 0;
                self.emulate_ppu();
                self.cpu_clock = 10;
                self.ppu_clock = 2;
                self.emulate_half_ppu();
                self.master_cycle_counter += 11;
                self.cpu_clock = 12;
                self.ppu_clock = 4;
                return;
            } else {
                while self.cpu_clock != 12 {
                    self.emulator_core_ntsc();
                }
                return;
            }
        }
        for _ in 0..12 {
            self.emulator_core_ntsc();
        }
    }

    #[inline]
    pub fn step_cpu_cycle_dendy(&mut self) {
        if self.cpu_clock == 15 && self.ppu_clock == 5 {
            self.emulator_core_dendy();
            if self.cpu_clock == 1 && self.ppu_clock == 1 {
                self.ppu_clock = 2;
                self.emulate_half_ppu();
                self.cpu_clock = 5;
                self.nmi_line |= self.ppu_control_nmi_enabled && self.ppu_status_vblank;
                if self.operation_cycle == 0 && !(self.ppu_control_nmi_enabled && self.ppu_status_vblank) {
                    self.nmi_line = false;
                }
                self.ppu_clock = 0;
                self.emulate_ppu();
                self.cpu_clock = 7;
                self.ppu_clock = 2;
                self.emulate_half_ppu();
                self.cpu_clock = 9;
                self.irq_line = self.irq_level_detector || self.vs_cross_irq_in.load(Ordering::Relaxed);
                if self.apu_status_frame_interrupt && !self.apu_frame_counter_inhibit_irq {
                    self.irq_level_detector = true;
                }
                if self.mapper_needs_cpu_clock_rise {
                    if let Some(cart) = self.cart.as_mut() {
                        if cart.mapper_chip.cpu_clock_rise(self.ppu_address_bus) {
                            self.irq_level_detector = true;
                        }
                    }
                }
                self.cpu_clock = 10;
                self.ppu_clock = 0;
                self.emulate_ppu();
                self.cpu_clock = 12;
                self.ppu_clock = 2;
                self.emulate_half_ppu();
                self.master_cycle_counter += 14;
                self.cpu_clock = 15;
                self.ppu_clock = 5;
                return;
            } else {
                while self.cpu_clock != 15 {
                    self.emulator_core_dendy();
                }
                return;
            }
        }
        for _ in 0..15 {
            self.emulator_core_dendy();
        }
    }

    #[inline(always)]
    fn update_nmi_line(&mut self) {
        self.nmi_line |= self.ppu_control_nmi_enabled && self.ppu_status_vblank;
        if self.operation_cycle == 0 && !(self.ppu_control_nmi_enabled && self.ppu_status_vblank) {
            self.nmi_line = false;
        }
    }

    #[inline(always)]
    fn update_irq_line(&mut self) {
        self.irq_line = self.irq_level_detector || self.vs_cross_irq_in.load(Ordering::Relaxed);
        if self.apu_status_frame_interrupt && !self.apu_frame_counter_inhibit_irq {
            self.irq_level_detector = true;
        }
        self.tick_mapper_cpu_clock_rise();
    }

    #[inline]
    pub fn step_cpu_cycle_pal(&mut self) {
        if self.cpu_clock == 16 && (1..=5).contains(&self.ppu_clock) {
            let p0 = self.ppu_clock;
            self.cpu_clock = 0;
            self.tick_mapper_cpu_clock();
            self.cpu_tick();
            self.total_cycles += 1;
            if p0 == 5 {
                self.ppu_clock = 0;
                self.emulate_ppu();
            } else if p0 == 2 {
                self.emulate_half_ppu();
            }
            self.emulate_apu();
            self.apu_put_cycle = !self.apu_put_cycle;

            match p0 {
                1 => {
                    self.cpu_clock = 1; self.ppu_clock = 2; self.emulate_half_ppu();
                    self.cpu_clock = 4; self.ppu_clock = 0; self.emulate_ppu();
                    self.cpu_clock = 5; self.update_nmi_line();
                    self.cpu_clock = 6; self.ppu_clock = 2; self.emulate_half_ppu();
                    self.cpu_clock = 9; self.update_irq_line(); self.ppu_clock = 0; self.emulate_ppu();
                    self.cpu_clock = 11; self.ppu_clock = 2; self.emulate_half_ppu();
                    self.cpu_clock = 14; self.ppu_clock = 0; self.emulate_ppu();
                    self.ppu_clock = 2;
                }
                2 => {
                    self.cpu_clock = 3; self.ppu_clock = 0; self.emulate_ppu();
                    self.cpu_clock = 5; self.update_nmi_line(); self.ppu_clock = 2; self.emulate_half_ppu();
                    self.cpu_clock = 8; self.ppu_clock = 0; self.emulate_ppu();
                    self.cpu_clock = 9; self.update_irq_line();
                    self.cpu_clock = 10; self.ppu_clock = 2; self.emulate_half_ppu();
                    self.cpu_clock = 13; self.ppu_clock = 0; self.emulate_ppu();
                    self.cpu_clock = 15; self.ppu_clock = 2; self.emulate_half_ppu();
                    self.ppu_clock = 3;
                }
                3 => {
                    self.cpu_clock = 2; self.ppu_clock = 0; self.emulate_ppu();
                    self.cpu_clock = 4; self.ppu_clock = 2; self.emulate_half_ppu();
                    self.cpu_clock = 5; self.update_nmi_line();
                    self.cpu_clock = 7; self.ppu_clock = 0; self.emulate_ppu();
                    self.cpu_clock = 9; self.update_irq_line(); self.ppu_clock = 2; self.emulate_half_ppu();
                    self.cpu_clock = 12; self.ppu_clock = 0; self.emulate_ppu();
                    self.cpu_clock = 14; self.ppu_clock = 2; self.emulate_half_ppu();
                    self.ppu_clock = 4;
                }
                4 => {
                    self.cpu_clock = 1; self.ppu_clock = 0; self.emulate_ppu();
                    self.cpu_clock = 3; self.ppu_clock = 2; self.emulate_half_ppu();
                    self.cpu_clock = 5; self.update_nmi_line();
                    self.cpu_clock = 6; self.ppu_clock = 0; self.emulate_ppu();
                    self.cpu_clock = 8; self.ppu_clock = 2; self.emulate_half_ppu();
                    self.cpu_clock = 9; self.update_irq_line();
                    self.cpu_clock = 11; self.ppu_clock = 0; self.emulate_ppu();
                    self.cpu_clock = 13; self.ppu_clock = 2; self.emulate_half_ppu();
                    self.ppu_clock = 5;
                }
                _ => {
                    self.cpu_clock = 2; self.ppu_clock = 2; self.emulate_half_ppu();
                    self.cpu_clock = 5; self.update_nmi_line(); self.ppu_clock = 0; self.emulate_ppu();
                    self.cpu_clock = 7; self.ppu_clock = 2; self.emulate_half_ppu();
                    self.cpu_clock = 9; self.update_irq_line();
                    self.cpu_clock = 10; self.ppu_clock = 0; self.emulate_ppu();
                    self.cpu_clock = 12; self.ppu_clock = 2; self.emulate_half_ppu();
                    self.cpu_clock = 15; self.ppu_clock = 0; self.emulate_ppu();
                    self.ppu_clock = 1;
                }
            }
            self.master_cycle_counter += 16;
            self.cpu_clock = 16;
            return;
        }
        for _ in 0..16 {
            self.emulator_core_pal();
        }
    }

    #[inline]
    pub fn emulator_core(&mut self) {
        if self.is_pal() {
            self.emulator_core_pal();
        } else if self.is_dendy() {
            self.emulator_core_dendy();
        } else {
            self.emulator_core_ntsc();
        }
    }

    // ntsc core logic
    #[inline]
    pub fn emulator_core_ntsc(&mut self) {
        self.master_cycle_counter += 1;
        if self.cpu_clock == 12 {
            self.cpu_clock = 0;
            self.tick_mapper_cpu_clock();
            self.cpu_tick();
            self.total_cycles += 1;
        }

        if self.cpu_clock == 4 {
            self.nmi_line |= self.ppu_control_nmi_enabled && self.ppu_status_vblank;
            if self.operation_cycle == 0 && !(self.ppu_control_nmi_enabled && self.ppu_status_vblank) {
                self.nmi_line = false;
            }
        }

        if self.cpu_clock == 7 {
            self.irq_line = self.irq_level_detector || self.vs_cross_irq_in.load(Ordering::Relaxed);
            if self.apu_status_frame_interrupt && !self.apu_frame_counter_inhibit_irq {
                self.irq_level_detector = true;
            }
            self.tick_mapper_cpu_clock_rise();
        }

        if self.ppu_clock == 4 {
            self.ppu_clock = 0;
            self.emulate_ppu();
        }

        if self.ppu_clock == 2 {
            self.emulate_half_ppu();
        }

        if self.cpu_clock == 0 {
            self.emulate_apu();
            self.apu_put_cycle = !self.apu_put_cycle;
        }

        self.ppu_clock += 1;
        self.cpu_clock += 1;
    }

    // pal core logic
    #[inline]
    pub fn emulator_core_pal(&mut self) {
        self.master_cycle_counter += 1;
        if self.cpu_clock == 16 {
            self.cpu_clock = 0;
            self.tick_mapper_cpu_clock();
            self.cpu_tick();
            self.total_cycles += 1;
        }

        if self.cpu_clock == 5 {
            self.nmi_line |= self.ppu_control_nmi_enabled && self.ppu_status_vblank;
            if self.operation_cycle == 0 && !(self.ppu_control_nmi_enabled && self.ppu_status_vblank) {
                self.nmi_line = false;
            }
        }

        if self.cpu_clock == 9 {
            self.irq_line = self.irq_level_detector || self.vs_cross_irq_in.load(Ordering::Relaxed);
            if self.apu_status_frame_interrupt && !self.apu_frame_counter_inhibit_irq {
                self.irq_level_detector = true;
            }
            self.tick_mapper_cpu_clock_rise();
        }

        if self.ppu_clock == 5 {
            self.ppu_clock = 0;
            self.emulate_ppu();
        }

        if self.ppu_clock == 2 {
            self.emulate_half_ppu();
        }

        if self.cpu_clock == 0 {
            self.emulate_apu();
            self.apu_put_cycle = !self.apu_put_cycle;
        }

        self.ppu_clock += 1;
        self.cpu_clock += 1;
    }

    // dendy core logic
    #[inline]
    pub fn emulator_core_dendy(&mut self) {
        self.master_cycle_counter += 1;
        if self.cpu_clock == 15 {
            self.cpu_clock = 0;
            self.tick_mapper_cpu_clock();
            self.cpu_tick();
            self.total_cycles += 1;
        }

        if self.cpu_clock == 5 {
            self.nmi_line |= self.ppu_control_nmi_enabled && self.ppu_status_vblank;
            if self.operation_cycle == 0 && !(self.ppu_control_nmi_enabled && self.ppu_status_vblank) {
                self.nmi_line = false;
            }
        }

        if self.cpu_clock == 9 {
            self.irq_line = self.irq_level_detector || self.vs_cross_irq_in.load(Ordering::Relaxed);
            if self.apu_status_frame_interrupt && !self.apu_frame_counter_inhibit_irq {
                self.irq_level_detector = true;
            }
            if self.mapper_needs_cpu_clock_rise {
                if let Some(cart) = self.cart.as_mut() {
                    if cart.mapper_chip.cpu_clock_rise(self.ppu_address_bus) {
                        self.irq_level_detector = true;
                    }
                }
            }
        }

        if self.ppu_clock == 5 {
            self.ppu_clock = 0;
            self.emulate_ppu();
        }

        if self.ppu_clock == 2 {
            self.emulate_half_ppu();
        }

        if self.cpu_clock == 0 {
            self.emulate_apu();
            self.apu_put_cycle = !self.apu_put_cycle;
        }

        self.ppu_clock += 1;
        self.cpu_clock += 1;
    }

    // zapper light hit detection
    pub fn zapper_check_hit(&self) -> bool {
        if self.zapper_bogo.load(Ordering::Relaxed) > 0 {
            return false;
        }
        let zx = *self.zapper_x.lock().unwrap();
        let zy = *self.zapper_y.lock().unwrap();
        if zx < 0.0 || zx > 1.0 || zy < 0.0 || zy > 1.0 {
            return false;
        }
        let sx = (zx * 255.0).round() as usize;
        let sy = (zy * 239.0).round() as usize;
        let sx = sx.min(255);
        let sy = sy.min(239);
        let pixel = self.screen[sy * 256 + sx];
        let r = (pixel >> 16) & 0xFF;
        let g = (pixel >> 8) & 0xFF;
        let b = pixel & 0xFF;
        (r as u32 + g as u32 + b as u32) >= 300
    }

    pub const STATE_MOVIE_MAGIC: &[u8; 4] = b"ACM!";
    pub const STATE_LEGACY_TRAILER_LEN: usize = Self::STATE_MOVIE_MAGIC.len() + 1 + 8 + 4 + 4;
    pub const STATE_MOVIE_TRAILER_LEN: usize = Self::STATE_LEGACY_TRAILER_LEN + 16;

    pub fn save_state_to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(32768);
        self.save_state_into(&mut out);
        out
    }

    pub fn save_state_into(&self, out: &mut Vec<u8>) {
        out.clear();
        out.push(self.ppu_clock);
        out.push(self.cpu_clock);
        out.extend_from_slice(&self.program_counter.to_le_bytes());
        out.push(self.stack_pointer);
        out.push(self.a);
        out.push(self.x);
        out.push(self.y);
        out.push(self.h);
        out.push(if self.ignore_h { 1 } else { 0 });
        out.push(self.data_bus);
        out.push(self.internal_bus);
        out.extend_from_slice(&self.address_bus.to_le_bytes());
        out.push(self.special_bus);
        out.push(self.dl);
        out.push(self.op_code);
        out.push(self.operation_cycle);
        out.extend_from_slice(&self.temporary_address.to_le_bytes());
        out.extend_from_slice(&self.total_cycles.to_le_bytes());
        out.push(if self.flag_carry { 1 } else { 0 });
        out.push(if self.flag_zero { 1 } else { 0 });
        out.push(if self.flag_interrupt { 1 } else { 0 });
        out.push(if self.flag_decimal { 1 } else { 0 });
        out.push(if self.flag_overflow { 1 } else { 0 });
        out.push(if self.flag_negative { 1 } else { 0 });
        out.push(if self.cpu_read { 1 } else { 0 });
        out.push(if self.do_brk { 1 } else { 0 });
        out.push(if self.do_nmi { 1 } else { 0 });
        out.push(if self.do_irq { 1 } else { 0 });
        out.push(if self.do_reset { 1 } else { 0 });
        out.push(if self.fix_high_byte { 1 } else { 0 });
        out.push(if self.do_oam_dma { 1 } else { 0 });
        out.push(if self.first_cycle_of_oam_dma { 1 } else { 0 });
        out.push(if self.do_dmc_dma { 1 } else { 0 });
        out.push(self.dmc_dma_delay);
        out.push(self.cannot_run_dmc_dma_right_now);
        out.push(self.dma_page);
        out.push(self.dma_address);
        out.push(if self.oam_dma_aligned { 1 } else { 0 });
        out.push(if self.oam_dma_halt { 1 } else { 0 });
        out.push(if self.dmc_dma_halt { 1 } else { 0 });
        out.push(self.oam_internal_bus);
        out.push(if self.nmi_pins_signal { 1 } else { 0 });
        out.push(if self.nmi_previous_pins_signal { 1 } else { 0 });
        out.push(if self.irq_level_detector { 1 } else { 0 });
        out.push(if self.nmi_line { 1 } else { 0 });
        out.push(if self.irq_line { 1 } else { 0 });
        out.extend_from_slice(&self.cpu_ram_mask.to_le_bytes());
        out.extend_from_slice(&self.ram);
        out.extend_from_slice(&self.vram);
        out.extend_from_slice(&self.oam);
        out.extend_from_slice(&self.oam2);
        out.extend_from_slice(&self.palette_ram);
        out.push(self.ppu_bus);
        for v in &self.ppu_bus_decay { out.extend_from_slice(&v.to_le_bytes()); }
        out.push(self.ppu_oam_address);
        out.push(if self.ppu_status_vblank { 1 } else { 0 });
        out.push(if self.ppu_status_sprite_zero_hit { 1 } else { 0 });
        out.push(if self.ppu_status_sprite_zero_hit_delayed { 1 } else { 0 });
        out.push(if self.ppu_status_sprite_overflow { 1 } else { 0 });
        out.push(if self.ppu_status_sprite_overflow_delayed { 1 } else { 0 });
        out.push(if self.ppu_status_pending_sprite_zero_hit { 1 } else { 0 });
        out.push(if self.ppu_status_pending_sprite_zero_hit2 { 1 } else { 0 });
        out.push(if self.ppu_pending_vblank { 1 } else { 0 });
        out.push(if self.ppu_vset { 1 } else { 0 });
        out.push(if self.ppu_vset_latch1 { 1 } else { 0 });
        out.push(if self.ppu_vset_latch2 { 1 } else { 0 });
        out.push(if self.ppu_read_2002 { 1 } else { 0 });
        out.extend_from_slice(&self.ppu_v.to_le_bytes());
        out.extend_from_slice(&self.ppu_t.to_le_bytes());
        out.push(self.ppu_fine_x_scroll);
        out.push(if self.ppu_addr_latch { 1 } else { 0 });
        out.push(if self.ppu_control_increment_mode_32 { 1 } else { 0 });
        out.push(if self.ppu_control_nmi_enabled { 1 } else { 0 });
        out.push(if self.ppu_sprite_x16 { 1 } else { 0 });
        out.push(if self.ppu_pattern_select_sprites { 1 } else { 0 });
        out.push(if self.ppu_pattern_select_background { 1 } else { 0 });
        out.extend_from_slice(&self.ppu_scanline.to_le_bytes());
        out.extend_from_slice(&self.ppu_dot.to_le_bytes());
        out.push(if self.ppu_odd_frame { 1 } else { 0 });
        out.extend_from_slice(&self.ppu_address_bus.to_le_bytes());
        out.push(if self.ppu_ale { 1 } else { 0 });
        out.push(self.ppu_octal_latch);
        out.push(self.ppu_read_buffer);
        out.push(if self.ppu_reset { 1 } else { 0 });
        out.push(if self.ppu_mask_greyscale { 1 } else { 0 });
        out.push(if self.ppu_mask_8px_show_background { 1 } else { 0 });
        out.push(if self.ppu_mask_8px_show_sprites { 1 } else { 0 });
        out.push(if self.ppu_mask_show_background { 1 } else { 0 });
        out.push(if self.ppu_mask_show_sprites { 1 } else { 0 });
        out.push(if self.ppu_mask_emphasize_red { 1 } else { 0 });
        out.push(if self.ppu_mask_emphasize_green { 1 } else { 0 });
        out.push(if self.ppu_mask_emphasize_blue { 1 } else { 0 });
        out.push(if self.ppu_mask_show_background_instant { 1 } else { 0 });
        out.push(if self.ppu_mask_show_sprites_instant { 1 } else { 0 });
        out.push(if self.ppu_mask_show_background_delayed { 1 } else { 0 });
        out.push(if self.ppu_mask_show_sprites_delayed { 1 } else { 0 });
        out.extend_from_slice(&self.ppu_bg_pattern_sr_l.to_le_bytes());
        out.extend_from_slice(&self.ppu_bg_pattern_sr_h.to_le_bytes());
        out.extend_from_slice(&self.ppu_bg_pattern_sr_l2.to_le_bytes());
        out.extend_from_slice(&self.ppu_bg_pattern_sr_h2.to_le_bytes());
        out.extend_from_slice(&self.ppu_bg_attr_sr_l.to_le_bytes());
        out.extend_from_slice(&self.ppu_bg_attr_sr_h.to_le_bytes());
        out.push(self.ppu_attr_latch_register);
        out.push(self.ppu_low_bit_plane);
        out.push(self.ppu_high_bit_plane);
        out.push(self.ppu_low_bit_plane_hi);
        out.push(self.ppu_high_bit_plane_hi);
        out.push(self.ppu_attribute);
        out.extend_from_slice(&self.ppu_sprite_sr_l);
        out.extend_from_slice(&self.ppu_sprite_sr_h);
        out.extend_from_slice(&self.ppu_sprite_sr_l2);
        out.extend_from_slice(&self.ppu_sprite_sr_h2);
        out.extend_from_slice(&self.ppu_sprite_attribute);
        out.extend_from_slice(&self.ppu_sprite_pattern);
        out.extend_from_slice(&self.ppu_sprite_x_position);
        out.extend_from_slice(&self.ppu_sprite_y_position);
        out.extend_from_slice(&self.ppu_sprite_shifter_counter);
        out.push(self.ppu_sprite_pattern_l);
        out.push(self.ppu_sprite_pattern_h);
        out.push(self.ppu_sprite_pattern_l2);
        out.push(self.ppu_sprite_pattern_h2);
        out.push(if self.ppu_next_scanline_contains_sprite_zero { 1 } else { 0 });
        out.push(if self.ppu_current_scanline_contains_sprite_zero { 1 } else { 0 });
        out.push(if self.ppu_can_detect_sprite_zero_hit { 1 } else { 0 });
        out.push(self.oam2_address);
        out.push(if self.secondary_oam_full { 1 } else { 0 });
        out.push(self.sprite_evaluation_tick);
        out.push(if self.oam_address_overflowed_during_sprite_evaluation { 1 } else { 0 });
        out.push(self.ppu_oam_latch);
        out.push(self.ppu_oam_buffer);
        out.push(self.ppu_render_temp);
        out.extend_from_slice(&self.in_range_check.to_le_bytes());
        out.push(if self.nine_objects_on_this_scanline { 1 } else { 0 });
        out.push(if self.ppu_oam_corruption_rendering_disabled_out_of_vblank { 1 } else { 0 });
        out.push(if self.ppu_oam_corruption_rendering_disabled_out_of_vblank_instant { 1 } else { 0 });
        out.push(if self.ppu_v_register_changed_out_of_vblank { 1 } else { 0 });
        out.push(if self.ppu_pending_oam_corruption { 1 } else { 0 });
        out.push(self.ppu_oam_corruption_index);
        out.push(if self.ppu_oam_corruption_rendering_enabled_out_of_vblank { 1 } else { 0 });
        out.push(if self.ppu_oam_evaluation_corruption_odd_cycle { 1 } else { 0 });
        out.push(if self.ppu_oam_evaluation_object_in_range { 1 } else { 0 });
        out.push(if self.ppu_oam_evaluation_object_in_x_range { 1 } else { 0 });
        out.push(if self.ppu_palette_corruption_rendering_disabled_out_of_vblank { 1 } else { 0 });
        out.push(if self.oam_corrupted_on_odd_cycle { 1 } else { 0 });
        out.push(self.ppu_update_2006_delay);
        out.push(self.ppu_update_2005_delay);
        out.push(self.ppu_update_2001_delay);
        out.push(self.ppu_update_2001_oam_corruption_delay);
        out.push(self.ppu_update_2001_emphasis_bits_delay);
        out.push(self.ppu_update_2005_value);
        out.push(self.ppu_update_2001_value);
        out.extend_from_slice(&self.ppu_update_2006_value.to_le_bytes());
        out.extend_from_slice(&self.ppu_update_2006_value_temp.to_le_bytes());
        out.push(if self.ppu_was_rendering_before_2001_write { 1 } else { 0 });
        out.push(if self.ppu_2007_read { 1 } else { 0 });
        out.push(if self.ppu_2007_read_sr { 1 } else { 0 });
        for v in &self.ppu_2007_read_latches { out.push(if *v { 1 } else { 0 }); }
        out.push(if self.ppu_2007_pd_rb { 1 } else { 0 });
        out.push(if self.ppu_2007_read_ale { 1 } else { 0 });
        out.push(if self.ppu_2007_read_h0_latch { 1 } else { 0 });
        out.push(if self.ppu_2007_read_xrb { 1 } else { 0 });
        out.push(if self.ppu_read { 1 } else { 0 });
        out.push(if self.ppu_2007_write { 1 } else { 0 });
        out.push(if self.ppu_2007_write_sr { 1 } else { 0 });
        for v in &self.ppu_2007_write_latches { out.push(if *v { 1 } else { 0 }); }
        out.push(if self.ppu_2007_db_par { 1 } else { 0 });
        out.push(if self.ppu_2007_write_ale { 1 } else { 0 });
        out.push(if self.ppu_2007_tstep_latch { 1 } else { 0 });
        out.push(if self.ppu_2007_tstep { 1 } else { 0 });
        out.push(if self.ppu_2007_blnk_latch { 1 } else { 0 });
        out.push(if self.ppu_2007_palette_ram_enable { 1 } else { 0 });
        out.push(self.ppu_2007_write_data);
        out.push(if self.ppu_write { 1 } else { 0 });
        out.extend_from_slice(&self.ppu_pattern_address_register_nt.to_le_bytes());
        out.extend_from_slice(&self.ppu_pattern_address_register_at.to_le_bytes());
        out.extend_from_slice(&self.ppu_pattern_address_register_chr.to_le_bytes());
        out.push(if self.ppu_commit_nametable_fetch { 1 } else { 0 });
        out.push(if self.ppu_commit_attribute_fetch { 1 } else { 0 });
        out.push(if self.ppu_commit_pattern_low_fetch { 1 } else { 0 });
        out.push(if self.ppu_commit_pattern_high_fetch { 1 } else { 0 });
        out.push(if self.ppu_a12_prev { 1 } else { 0 });
        out.push(if self.copy_v { 1 } else { 0 });
        out.push(if self.skipped_pre_render_dot_341 { 1 } else { 0 });
        out.push(self.dot_color);
        out.push(self.prev_dot_color);
        out.push(self.prev_prev_dot_color);
        out.push(self.prev_prev_prev_dot_color);
        out.push(self.palette_ram_address);
        out.push(if self.this_dot_read_from_palette_ram { 1 } else { 0 });
        out.push(if self.apu_put_cycle { 1 } else { 0 });
        out.push(self.apu_alignment);
        out.push(if self.apu_status_dmc_interrupt { 1 } else { 0 });
        out.push(if self.apu_status_frame_interrupt { 1 } else { 0 });
        out.push(if self.apu_status_dmc { 1 } else { 0 });
        out.push(if self.apu_status_delayed_dmc { 1 } else { 0 });
        out.push(if self.apu_status_noise { 1 } else { 0 });
        out.push(if self.apu_status_triangle { 1 } else { 0 });
        out.push(if self.apu_status_pulse2 { 1 } else { 0 });
        out.push(if self.apu_status_pulse1 { 1 } else { 0 });
        out.push(if self.clearing_apu_frame_interrupt { 1 } else { 0 });
        out.push(self.apu_delayed_dmc_4015);
        out.push(if self.apu_implicit_abort_dmc_4015 { 1 } else { 0 });
        out.push(if self.apu_set_implicit_abort_dmc_4015 { 1 } else { 0 });
        out.extend_from_slice(&self.apu_register);
        out.push(if self.apu_frame_counter_mode { 1 } else { 0 });
        out.push(if self.apu_frame_counter_inhibit_irq { 1 } else { 0 });
        out.push(self.apu_frame_counter_reset);
        out.extend_from_slice(&self.apu_framecounter.to_le_bytes());
        out.push(if self.apu_quarter_frame_clock { 1 } else { 0 });
        out.push(if self.apu_half_frame_clock { 1 } else { 0 });
        out.push(if self.apu_envelope_start_flag { 1 } else { 0 });
        out.push(if self.apu_envelope_divider_clock { 1 } else { 0 });
        out.push(self.apu_envelope_decay_level);
        out.push(self.apu_length_counter_pulse1);
        out.push(self.apu_length_counter_pulse2);
        out.push(self.apu_length_counter_triangle);
        out.push(self.apu_length_counter_noise);
        out.push(if self.apu_length_counter_halt_pulse1 { 1 } else { 0 });
        out.push(if self.apu_length_counter_halt_pulse2 { 1 } else { 0 });
        out.push(if self.apu_length_counter_halt_triangle { 1 } else { 0 });
        out.push(if self.apu_length_counter_halt_noise { 1 } else { 0 });
        out.push(if self.apu_length_counter_reload_pulse1 { 1 } else { 0 });
        out.push(if self.apu_length_counter_reload_pulse2 { 1 } else { 0 });
        out.push(if self.apu_length_counter_reload_triangle { 1 } else { 0 });
        out.push(if self.apu_length_counter_reload_noise { 1 } else { 0 });
        out.push(self.apu_length_counter_reload_value_pulse1);
        out.push(self.apu_length_counter_reload_value_pulse2);
        out.push(self.apu_length_counter_reload_value_triangle);
        out.push(self.apu_length_counter_reload_value_noise);
        out.extend_from_slice(&self.apu_channel_timer_pulse1.to_le_bytes());
        out.extend_from_slice(&self.apu_channel_timer_pulse2.to_le_bytes());
        out.extend_from_slice(&self.apu_channel_timer_triangle.to_le_bytes());
        out.extend_from_slice(&self.apu_channel_timer_noise.to_le_bytes());
        out.extend_from_slice(&self.apu_channel_timer_dmc.to_le_bytes());
        out.push(if self.apu_dmc_enable_irq { 1 } else { 0 });
        out.push(if self.apu_dmc_loop { 1 } else { 0 });
        out.extend_from_slice(&self.apu_dmc_rate.to_le_bytes());
        out.push(self.apu_dmc_output);
        out.extend_from_slice(&self.apu_dmc_sample_address.to_le_bytes());
        out.extend_from_slice(&self.apu_dmc_sample_length.to_le_bytes());
        out.extend_from_slice(&self.apu_dmc_bytes_remaining.to_le_bytes());
        out.push(self.apu_dmc_buffer);
        out.extend_from_slice(&self.apu_dmc_address_counter.to_le_bytes());
        out.push(self.apu_dmc_shifter);
        out.push(self.apu_dmc_shifter_bits_remaining);
        out.push(if self.dpcm_up { 1 } else { 0 });
        out.push(if self.apu_silent { 1 } else { 0 });
        out.extend_from_slice(&self.audio_cycles_accumulator.to_le_bytes());
        out.extend_from_slice(&self.audio_sample_accumulator.to_le_bytes());
        out.extend_from_slice(&self.audio_sample_count.to_le_bytes());
        out.extend_from_slice(&self.audio_host_sample_rate.to_le_bytes());
        out.extend_from_slice(&self.audio_frame_cycle.to_le_bytes());
        out.extend_from_slice(&self.audio_previous_output.to_le_bytes());
        out.extend_from_slice(&self.filter_lp_alpha.to_le_bytes());
        out.extend_from_slice(&self.filter_lp_prev_out.to_le_bytes());
        out.extend_from_slice(&self.filter_hp1_alpha.to_le_bytes());
        out.extend_from_slice(&self.filter_hp1_prev_in.to_le_bytes());
        out.extend_from_slice(&self.filter_hp1_prev_out.to_le_bytes());
        out.extend_from_slice(&self.filter_hp2_alpha.to_le_bytes());
        out.extend_from_slice(&self.filter_hp2_prev_in.to_le_bytes());
        out.extend_from_slice(&self.filter_hp2_prev_out.to_le_bytes());
        out.extend_from_slice(&self.pulse1_timer.to_le_bytes());
        out.push(self.pulse1_sequencer_step);
        out.push(self.pulse1_envelope_divider);
        out.push(self.pulse1_envelope_decay_level);
        out.push(if self.pulse1_envelope_start_flag { 1 } else { 0 });
        out.push(self.pulse1_sweep_divider);
        out.push(if self.pulse1_sweep_reload { 1 } else { 0 });
        out.extend_from_slice(&self.pulse2_timer.to_le_bytes());
        out.push(self.pulse2_sequencer_step);
        out.push(self.pulse2_envelope_divider);
        out.push(self.pulse2_envelope_decay_level);
        out.push(if self.pulse2_envelope_start_flag { 1 } else { 0 });
        out.push(self.pulse2_sweep_divider);
        out.push(if self.pulse2_sweep_reload { 1 } else { 0 });
        out.extend_from_slice(&self.triangle_timer.to_le_bytes());
        out.push(self.triangle_sequencer_step);
        out.push(self.triangle_linear_counter);
        out.push(if self.triangle_linear_counter_reload_flag { 1 } else { 0 });
        out.extend_from_slice(&self.noise_timer.to_le_bytes());
        out.extend_from_slice(&self.noise_shift_register.to_le_bytes());
        out.push(self.noise_envelope_divider);
        out.push(self.noise_envelope_decay_level);
        out.push(if self.noise_envelope_start_flag { 1 } else { 0 });
        out.push(if self.apu_controller_ports_strobing { 1 } else { 0 });
        out.push(if self.apu_controller_ports_strobed { 1 } else { 0 });
        out.push(self.controller_port1.load(Ordering::Relaxed));
        out.push(self.controller_port2.load(Ordering::Relaxed));
        out.push(self.controller_shift_register1);
        out.push(self.controller_shift_register2);
        out.push(self.controller1_shift_counter);
        out.push(self.controller2_shift_counter);
        out.extend_from_slice(&self.powerpad_shift_data[0].to_le_bytes());
        out.extend_from_slice(&self.powerpad_shift_data[1].to_le_bytes());
        out.push(self.powerpad_shift_count[0]);
        out.push(self.powerpad_shift_count[1]);
        out.push(self.paddle_readbit[0]);
        out.push(self.paddle_readbit[1]);
        out.push(self.paddle_readbit[2]);
        out.push(self.snes_readbit[0]);
        out.push(self.snes_readbit[1]);
        out.push(self.snes_mouse_readbit[0]);
        out.push(self.snes_mouse_readbit[1]);
        out.push(self.subor_mouse_latch[0]);
        out.push(self.subor_mouse_latch[1]);
        out.extend_from_slice(&self.hori_track_state[0].to_le_bytes());
        out.extend_from_slice(&self.hori_track_state[1].to_le_bytes());
        out.push(self.hori_track_readbit[0]);
        out.push(self.hori_track_readbit[1]);
        for p in 0..2usize {
            let q = &self.yuxing_mouse_bits[p];
            out.push(q.len().min(255) as u8);
            for b in q.iter().take(255) {
                out.push(if *b { 1 } else { 0 });
            }
        }
        out.push(self.yuxing_mouse_port[0]);
        out.push(self.yuxing_mouse_port[1]);
        out.extend_from_slice(&self.yuxing_mouse_x_mov[0].to_le_bytes());
        out.extend_from_slice(&self.yuxing_mouse_x_mov[1].to_le_bytes());
        out.extend_from_slice(&self.yuxing_mouse_y_mov[0].to_le_bytes());
        out.extend_from_slice(&self.yuxing_mouse_y_mov[1].to_le_bytes());
        out.extend_from_slice(&self.belsonic_mouse_bits[0].to_le_bytes());
        out.extend_from_slice(&self.belsonic_mouse_bits[1].to_le_bytes());
        out.push(self.belsonic_mouse_bitptr[0]);
        out.push(self.belsonic_mouse_bitptr[1]);
        out.push(self.belsonic_mouse_strobe[0]);
        out.push(self.belsonic_mouse_strobe[1]);
        out.push(self.belsonic_mouse_byte_num[0]);
        out.push(self.belsonic_mouse_byte_num[1]);
        out.extend_from_slice(&self.belsonic_mouse_x_mov[0].to_le_bytes());
        out.extend_from_slice(&self.belsonic_mouse_x_mov[1].to_le_bytes());
        out.extend_from_slice(&self.belsonic_mouse_y_mov[0].to_le_bytes());
        out.extend_from_slice(&self.belsonic_mouse_y_mov[1].to_le_bytes());
        out.extend_from_slice(&self.megabook_mouse_bits[0].to_le_bytes());
        out.extend_from_slice(&self.megabook_mouse_bits[1].to_le_bytes());
        out.push(self.megabook_mouse_bitptr[0]);
        out.push(self.megabook_mouse_bitptr[1]);
        out.push(self.megabook_mouse_strobe[0]);
        out.push(self.megabook_mouse_strobe[1]);
        out.push(self.megabook_mouse_byte_num[0]);
        out.push(self.megabook_mouse_byte_num[1]);
        out.extend_from_slice(&self.megabook_mouse_x_mov[0].to_le_bytes());
        out.extend_from_slice(&self.megabook_mouse_x_mov[1].to_le_bytes());
        out.extend_from_slice(&self.megabook_mouse_y_mov[0].to_le_bytes());
        out.extend_from_slice(&self.megabook_mouse_y_mov[1].to_le_bytes());
        out.push(self.ps2_mouse_direction[0] as u8);
        out.push(self.ps2_mouse_direction[1] as u8);
        for p in 0..2usize {
            self.save_ps2_port(p, out);
        }
        out.push(self.fourscore_readbit[0]);
        out.push(self.fourscore_readbit[1]);
        out.push(self.expansion_adapter_ports[0].load(Ordering::Relaxed));
        out.push(self.expansion_adapter_ports[1].load(Ordering::Relaxed));
        out.push(self.expansion_adapter_ports[2].load(Ordering::Relaxed));
        out.push(self.expansion_adapter_ports[3].load(Ordering::Relaxed));
        out.push(self.expansion_adapter_shift_register[0]);
        out.push(self.expansion_adapter_shift_register[1]);
        out.push(self.expansion_adapter_shift_register[2]);
        out.push(self.expansion_adapter_shift_register[3]);
        out.push(if self.oeka_strobe { 1 } else { 0 });
        out.push(if self.oeka_shift { 1 } else { 0 });
        out.extend_from_slice(&self.oeka_state_buffer.to_le_bytes());
        out.push(self.family_trainer_ignore_rows);
        out.extend_from_slice(&self.family_trainer_state.lock().unwrap()[..]);
        out.extend_from_slice(&self.hyper_shot_state.lock().unwrap()[..]);
        out.push(if self.hyper_shot_enable_p1 { 1 } else { 0 });
        out.push(if self.hyper_shot_enable_p2 { 1 } else { 0 });
        out.extend_from_slice(&self.bandai_hyper_state[0].to_le_bytes());
        out.extend_from_slice(&self.bandai_hyper_state[1].to_le_bytes());
        out.push(self.bandai_hyper_readbit[0]);
        out.push(self.bandai_hyper_readbit[1]);
        out.extend_from_slice(&self.turbo_file_data);
        out.extend_from_slice(&self.turbo_file_position.to_le_bytes());
        out.push(self.turbo_file_last_write);
        out.extend_from_slice(&self.battle_box_data);
        out.push(self.battle_box_last_write);
        out.push(self.battle_box_address);
        out.push(self.battle_box_chip_select);
        out.push(self.battle_box_output);
        out.push(if self.battle_box_write_enabled { 1 } else { 0 });
        out.push(self.battle_box_input_bit_position);
        out.extend_from_slice(&self.battle_box_input_data.to_le_bytes());
        out.push(if self.battle_box_is_write { 1 } else { 0 });
        out.push(if self.battle_box_is_read { 1 } else { 0 });
        out.extend_from_slice(&self.family_basic_state.lock().unwrap()[..]);
        out.push(self.family_basic_row);
        out.push(self.family_basic_column);
        out.push(if self.family_basic_enabled { 1 } else { 0 });
        out.extend_from_slice(&self.party_tap_state.lock().unwrap()[..]);
        out.push(self.party_tap_buffer);
        out.push(self.party_tap_read_count);
        out.push(if self.party_tap_strobe { 1 } else { 0 });
        out.extend_from_slice(&self.pachinko_state.lock().unwrap()[..]);
        out.push(self.pachinko_analog);
        out.extend_from_slice(&self.pachinko_buffer.to_le_bytes());
        out.push(if self.pachinko_strobe { 1 } else { 0 });
        out.extend_from_slice(&self.punching_bag_state.lock().unwrap()[..]);
        out.push(self.punching_bag_selected_sensors);
        out.extend_from_slice(&self.jissen_mahjong_state.lock().unwrap()[..]);
        out.push(self.jissen_mahjong_row);
        out.extend_from_slice(&self.jissen_mahjong_state_buffer.to_le_bytes());
        out.push(if self.jissen_mahjong_strobe { 1 } else { 0 });
        out.extend_from_slice(&self.subor_keyboard_state.lock().unwrap()[..]);
        out.push(self.subor_keyboard_row);
        out.push(self.subor_keyboard_column);
        out.push(if self.subor_keyboard_enabled { 1 } else { 0 });
        out.extend_from_slice(&self.master_cycle_counter.to_le_bytes());
        out.extend_from_slice(&self.barcode_battler_stream);
        out.extend_from_slice(&self.barcode_battler_insert_cycle.to_le_bytes());
        out.push(if self.barcode_battler_active { 1 } else { 0 });
        out.push(self.virtualboy_readbit[0]);
        out.push(self.virtualboy_readbit[1]);
        out.extend_from_slice(&self.virtualboy_state_buffer[0].to_le_bytes());
        out.extend_from_slice(&self.virtualboy_state_buffer[1].to_le_bytes());
        out.push(if self.data_pins_are_not_floating { 1 } else { 0 });
        out.push(if self.frame_advance_reached_vblank { 1 } else { 0 });
        if let Some(cart) = &self.cart {
            let mapper_state = cart.mapper_chip.save_mapper_registers(cart);
            out.extend_from_slice(&(mapper_state.len() as u32).to_le_bytes());
            out.extend_from_slice(&mapper_state);
        } else {
            out.extend_from_slice(&0u32.to_le_bytes());
        }
        out.extend_from_slice(&self.um6578_extra_ram);
        for bank in &self.um6578_vram { out.extend_from_slice(bank); }
        out.push(self.um6578_reg2008);
        out.push(self.um6578_color_mask);
        out.push(self.um6578_dma_control);
        out.push(self.um6578_dma_page);
        out.extend_from_slice(&self.um6578_dma_source.to_le_bytes());
        out.extend_from_slice(&self.um6578_dma_target.to_le_bytes());
        out.extend_from_slice(&self.um6578_dma_length.to_le_bytes());
        out.extend_from_slice(&self.um6578_dma_busy.to_le_bytes());
        out.push(self.um6578_nt_tile_byte);
        out.push(self.um6578_nt_attr_byte);
        out.push(self.um6578_bg_palette);
        out.push(self.um6578_bg_palette_lo);
        out.extend_from_slice(&self.um6578_chr_ram);
        out.extend_from_slice(&self.pec586_keyboard_state.lock().unwrap()[..]);
        out.push(self.pec586_kspos);
        out.push(self.pec586_ksindex);
        out.push(self.pec586_kstrobe);
        out.extend_from_slice(&self.bit79_keyboard_state.lock().unwrap()[..]);
        out.push(self.bit79_keyboard_row);
        out.push(self.bit79_keyboard_column);
        out.push(self.bit79_keyboard_strobe);
        out.extend_from_slice(&self.keda_keyboard_state.lock().unwrap()[..]);
        out.push(self.keda_keyboard_row);
        out.push(self.keda_keyboard_column);
        out.push(self.keda_keyboard_strobe);
        out.extend_from_slice(&self.kingwon_keyboard_state.lock().unwrap()[..]);
        out.push(self.kingwon_keyboard_row);
        out.push(self.kingwon_keyboard_column);
        out.push(self.kingwon_keyboard_bits);
        out.push(self.zecheng_keyboard_bits1);
        out.push(self.zecheng_keyboard_bits2);
        out.push(self.zecheng_keyboard_strobe as u8);
        out.push(*self.zecheng_keyboard_buttons.lock().unwrap());
        out.push(*self.zecheng_keyboard_keys.lock().unwrap());
        out.extend_from_slice(&self.quiz_king_buttons.lock().unwrap()[..]);
        out.push(self.quiz_king_data_r);
        out.push(if self.quiz_king_funky_mode { 1 } else { 0 });
        out.push(if self.quiz_king_strobe { 1 } else { 0 });
        out.extend_from_slice(&self.top_rider_buttons.lock().unwrap()[..]);
        out.extend_from_slice(&self.top_rider_bs.to_le_bytes());
        out.extend_from_slice(&self.top_rider_bss.to_le_bytes());
        out.extend_from_slice(&self.top_rider_boop.to_le_bytes());
        out.extend_from_slice(&self.fami_net_sys_buttons.lock().unwrap()[..]);
        out.extend_from_slice(&self.fami_net_sys_data.to_le_bytes());
        out.push(self.fami_net_sys_readbit);
        out.push(if self.fami_net_sys_prev_strobe { 1 } else { 0 });
        out.extend_from_slice(&self.city_patrolman_input.lock().unwrap()[..]);
        out.push(self.city_patrolman_strobe);
        out.extend_from_slice(&self.city_patrolman_time_out.to_le_bytes());
        out.extend_from_slice(&self.city_patrolman_shift_reg.to_le_bytes());
        out.extend_from_slice(&self.moguraa_buttons.lock().unwrap()[..]);
        out.extend_from_slice(&self.moguraa_bits.to_le_bytes());
        out.push(self.moguraa_sel);
        out.extend_from_slice(&self.golden_nugget_buttons.lock().unwrap()[..]);
        out.push(self.golden_nugget_strobe);
        out.push(self.golden_nugget_shift);
        out.extend_from_slice(&self.abl_pinball_buttons.lock().unwrap()[..]);
        out.extend_from_slice(&self.abl_pinball_count.to_le_bytes());
        out.extend_from_slice(&self.abl_pinball_plunger.to_le_bytes());
        out.extend_from_slice(&self.abl_pinball_plunger_reset_count.to_le_bytes());
        out.extend_from_slice(&self.tv_pump_buttons.lock().unwrap()[..]);
        out.extend_from_slice(&self.triface_mahjong_buttons.lock().unwrap()[..]);
        out.push(self.triface_mahjong_column);
        out.push(self.triface_mahjong_row);
        out.extend_from_slice(&self.triface_mahjong_keys);
        out.extend_from_slice(&self.mahjong_gekitou_buttons.lock().unwrap()[..]);
        out.push(self.mahjong_gekitou_bits);
        out.push(self.mahjong_gekitou_bit_ptr);
        out.push(self.mahjong_gekitou_strobe);
        out.push(self.ppu_oam_read_latch);
        out.push(self.oam2_reset_signal);
        let ra_progress = crate::ra::serialize_progress();
        out.extend_from_slice(&(ra_progress.len() as u32).to_le_bytes());
        out.extend_from_slice(&ra_progress);
        out.extend_from_slice(&self.apu_dmc_lfsr.to_le_bytes());
        out.push(self.apu_dmc_rate4);
        out.extend_from_slice(Self::STATE_MOVIE_MAGIC);
        out.push(if self.movie.active() { 1 } else { 0 });
        out.extend_from_slice(&self.movie.cursor.to_le_bytes());
        out.extend_from_slice(&(self.movie.file.frames.len() as u32).to_le_bytes());
        out.extend_from_slice(&(self.movie.file.events.len() as u32).to_le_bytes());
        let guid_bytes = crate::movie::guid_to_bytes(&self.movie.file.guid);
        out.extend_from_slice(&guid_bytes);
    }

    pub fn capture_rewind_state(&mut self) {
        if crate::ra::hardcore_active() {
            return;
        }
        if self.cart.is_none() {
            return;
        }
        let mut state = if self.rewind_states.len() >= REWIND_MAX_STATES || self.rewind_total_bytes >= REWIND_MAX_BYTES {
            if let Some(old) = self.rewind_states.pop_front() {
                self.rewind_total_bytes = self.rewind_total_bytes.saturating_sub(old.len());
                old
            } else {
                Vec::with_capacity(32768)
            }
        } else {
            Vec::with_capacity(32768)
        };
        self.save_state_into(&mut state);
        self.rewind_total_bytes += state.len();
        self.rewind_states.push_back(state);
        while self.rewind_states.len() > REWIND_MAX_STATES || self.rewind_total_bytes > REWIND_MAX_BYTES {
            if let Some(old) = self.rewind_states.pop_front() {
                self.rewind_total_bytes = self.rewind_total_bytes.saturating_sub(old.len());
            } else {
                break;
            }
        }
    }

    pub fn rewind_one_frame(&mut self) -> bool {
        if crate::ra::hardcore_active() {
            return false;
        }
        let Some(state) = self.rewind_states.pop_back() else {
            return false;
        };
        self.rewind_total_bytes = self.rewind_total_bytes.saturating_sub(state.len());
        match self.load_state_from_bytes(&state) {
            Ok(()) => true,
            Err(e) => {
                eprintln!("Rewind failed: {}", e);
                false
            }
        }
    }

    pub fn load_state_from_bytes(&mut self, data: &[u8]) -> Result<(), String> {
        if crate::ra::hardcore_active() {
            return Err("Save state loading is disabled in RetroAchievements Hardcore mode".to_string());
        }
        let mut p = 0;
        let mut read_u8 = || -> Result<u8, String> { if p < data.len() { let v = data[p]; p+=1; Ok(v) } else { Err("EOF".to_string()) } };
        self.ppu_clock = read_u8()?;
        self.cpu_clock = read_u8()?;
        self.program_counter = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.stack_pointer = read_u8()?;
        self.a = read_u8()?;
        self.x = read_u8()?;
        self.y = read_u8()?;
        self.h = read_u8()?;
        self.ignore_h = read_u8()? != 0;
        self.data_bus = read_u8()?;
        self.internal_bus = read_u8()?;
        self.address_bus = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.special_bus = read_u8()?;
        self.dl = read_u8()?;
        self.op_code = read_u8()?;
        self.operation_cycle = read_u8()?;
        self.temporary_address = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.total_cycles = u64::from_le_bytes([
            read_u8()?, read_u8()?, read_u8()?, read_u8()?,
            read_u8()?, read_u8()?, read_u8()?, read_u8()?,
        ]);
        self.flag_carry = read_u8()? != 0;
        self.flag_zero = read_u8()? != 0;
        self.flag_interrupt = read_u8()? != 0;
        self.flag_decimal = read_u8()? != 0;
        self.flag_overflow = read_u8()? != 0;
        self.flag_negative = read_u8()? != 0;
        self.cpu_read = read_u8()? != 0;
        self.do_brk = read_u8()? != 0;
        self.do_nmi = read_u8()? != 0;
        self.do_irq = read_u8()? != 0;
        self.do_reset = read_u8()? != 0;
        self.fix_high_byte = read_u8()? != 0;
        self.do_oam_dma = read_u8()? != 0;
        self.first_cycle_of_oam_dma = read_u8()? != 0;
        self.do_dmc_dma = read_u8()? != 0;
        self.dmc_dma_delay = read_u8()?;
        self.cannot_run_dmc_dma_right_now = read_u8()?;
        self.dma_page = read_u8()?;
        self.dma_address = read_u8()?;
        self.oam_dma_aligned = read_u8()? != 0;
        self.oam_dma_halt = read_u8()? != 0;
        self.dmc_dma_halt = read_u8()? != 0;
        self.oam_internal_bus = read_u8()?;
        self.nmi_pins_signal = read_u8()? != 0;
        self.nmi_previous_pins_signal = read_u8()? != 0;
        self.irq_level_detector = read_u8()? != 0;
        self.nmi_line = read_u8()? != 0;
        self.irq_line = read_u8()? != 0;
        self.cpu_ram_mask = u16::from_le_bytes([read_u8()?, read_u8()?]);
        let is_new_save = data.len() > 5000;
        if is_new_save {
            for i in 0..self.ram.len() { self.ram[i] = read_u8()?; }
        } else {
            for i in 0..0x1000 { self.ram[i] = read_u8()?; }
            for i in 0x1000..self.ram.len() { self.ram[i] = 0; }
        }
        for i in 0..self.vram.len() { self.vram[i] = read_u8()?; }
        for i in 0..self.oam.len() { self.oam[i] = read_u8()?; }
        for i in 0..self.oam2.len() { self.oam2[i] = read_u8()?; }
        for i in 0..self.palette_ram.len() { self.palette_ram[i] = read_u8()?; }
        self.ppu_bus = read_u8()?;
        for i in 0..self.ppu_bus_decay.len() { self.ppu_bus_decay[i] = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]); }
        self.ppu_bus_decay_countdown = self.ppu_bus_decay.iter().copied().max().unwrap_or(0);
        self.ppu_oam_address = read_u8()?;
        self.ppu_status_vblank = read_u8()? != 0;
        self.ppu_status_sprite_zero_hit = read_u8()? != 0;
        self.ppu_status_sprite_zero_hit_delayed = read_u8()? != 0;
        self.ppu_status_sprite_overflow = read_u8()? != 0;
        self.ppu_status_sprite_overflow_delayed = read_u8()? != 0;
        self.ppu_status_pending_sprite_zero_hit = read_u8()? != 0;
        self.ppu_status_pending_sprite_zero_hit2 = read_u8()? != 0;
        self.ppu_pending_vblank = read_u8()? != 0;
        self.ppu_vset = read_u8()? != 0;
        self.ppu_vset_latch1 = read_u8()? != 0;
        self.ppu_vset_latch2 = read_u8()? != 0;
        self.ppu_read_2002 = read_u8()? != 0;
        self.ppu_v = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_t = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_fine_x_scroll = read_u8()?;
        self.ppu_addr_latch = read_u8()? != 0;
        self.ppu_control_increment_mode_32 = read_u8()? != 0;
        self.ppu_control_nmi_enabled = read_u8()? != 0;
        self.ppu_sprite_x16 = read_u8()? != 0;
        self.ppu_pattern_select_sprites = read_u8()? != 0;
        self.ppu_pattern_select_background = read_u8()? != 0;
        self.ppu_scanline = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_dot = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_odd_frame = read_u8()? != 0;
        self.ppu_address_bus = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_ale = read_u8()? != 0;
        self.ppu_octal_latch = read_u8()?;
        self.ppu_read_buffer = read_u8()?;
        self.ppu_reset = read_u8()? != 0;
        self.ppu_mask_greyscale = read_u8()? != 0;
        self.ppu_mask_8px_show_background = read_u8()? != 0;
        self.ppu_mask_8px_show_sprites = read_u8()? != 0;
        self.ppu_mask_show_background = read_u8()? != 0;
        self.ppu_mask_show_sprites = read_u8()? != 0;
        self.ppu_mask_emphasize_red = read_u8()? != 0;
        self.ppu_mask_emphasize_green = read_u8()? != 0;
        self.ppu_mask_emphasize_blue = read_u8()? != 0;
        self.ppu_mask_show_background_instant = read_u8()? != 0;
        self.ppu_mask_show_sprites_instant = read_u8()? != 0;
        self.ppu_mask_show_background_delayed = read_u8()? != 0;
        self.ppu_mask_show_sprites_delayed = read_u8()? != 0;
        self.ppu_bg_pattern_sr_l = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_bg_pattern_sr_h = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_bg_pattern_sr_l2 = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_bg_pattern_sr_h2 = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_bg_attr_sr_l = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_bg_attr_sr_h = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_attr_latch_register = read_u8()?;
        self.ppu_low_bit_plane = read_u8()?;
        self.ppu_high_bit_plane = read_u8()?;
        self.ppu_low_bit_plane_hi = read_u8()?;
        self.ppu_high_bit_plane_hi = read_u8()?;
        self.ppu_attribute = read_u8()?;
        for i in 0..self.ppu_sprite_sr_l.len() { self.ppu_sprite_sr_l[i] = read_u8()?; }
        for i in 0..self.ppu_sprite_sr_h.len() { self.ppu_sprite_sr_h[i] = read_u8()?; }
        for i in 0..self.ppu_sprite_sr_l2.len() { self.ppu_sprite_sr_l2[i] = read_u8()?; }
        for i in 0..self.ppu_sprite_sr_h2.len() { self.ppu_sprite_sr_h2[i] = read_u8()?; }
        for i in 0..self.ppu_sprite_attribute.len() { self.ppu_sprite_attribute[i] = read_u8()?; }
        for i in 0..self.ppu_sprite_pattern.len() { self.ppu_sprite_pattern[i] = read_u8()?; }
        for i in 0..self.ppu_sprite_x_position.len() { self.ppu_sprite_x_position[i] = read_u8()?; }
        for i in 0..self.ppu_sprite_y_position.len() { self.ppu_sprite_y_position[i] = read_u8()?; }
        for i in 0..self.ppu_sprite_shifter_counter.len() { self.ppu_sprite_shifter_counter[i] = read_u8()?; }
        self.ppu_sprite_pattern_l = read_u8()?;
        self.ppu_sprite_pattern_h = read_u8()?;
        self.ppu_sprite_pattern_l2 = read_u8()?;
        self.ppu_sprite_pattern_h2 = read_u8()?;
        self.ppu_next_scanline_contains_sprite_zero = read_u8()? != 0;
        self.ppu_current_scanline_contains_sprite_zero = read_u8()? != 0;
        self.ppu_can_detect_sprite_zero_hit = read_u8()? != 0;
        self.oam2_address = read_u8()?;
        self.secondary_oam_full = read_u8()? != 0;
        self.sprite_evaluation_tick = read_u8()?;
        self.oam_address_overflowed_during_sprite_evaluation = read_u8()? != 0;
        self.ppu_oam_latch = read_u8()?;
        self.ppu_oam_buffer = read_u8()?;
        self.ppu_render_temp = read_u8()?;
        self.in_range_check = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.nine_objects_on_this_scanline = read_u8()? != 0;
        self.ppu_oam_corruption_rendering_disabled_out_of_vblank = read_u8()? != 0;
        self.ppu_oam_corruption_rendering_disabled_out_of_vblank_instant = read_u8()? != 0;
        self.ppu_v_register_changed_out_of_vblank = read_u8()? != 0;
        self.ppu_pending_oam_corruption = read_u8()? != 0;
        self.ppu_oam_corruption_index = read_u8()?;
        self.ppu_oam_corruption_rendering_enabled_out_of_vblank = read_u8()? != 0;
        self.ppu_oam_evaluation_corruption_odd_cycle = read_u8()? != 0;
        self.ppu_oam_evaluation_object_in_range = read_u8()? != 0;
        self.ppu_oam_evaluation_object_in_x_range = read_u8()? != 0;
        self.ppu_palette_corruption_rendering_disabled_out_of_vblank = read_u8()? != 0;
        self.oam_corrupted_on_odd_cycle = read_u8()? != 0;
        self.ppu_update_2006_delay = read_u8()?;
        self.ppu_update_2005_delay = read_u8()?;
        self.ppu_update_2001_delay = read_u8()?;
        self.ppu_update_2001_oam_corruption_delay = read_u8()?;
        self.ppu_update_2001_emphasis_bits_delay = read_u8()?;
        self.ppu_update_2005_value = read_u8()?;
        self.ppu_update_2001_value = read_u8()?;
        self.ppu_update_2006_value = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_update_2006_value_temp = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_was_rendering_before_2001_write = read_u8()? != 0;
        self.ppu_2007_read = read_u8()? != 0;
        self.ppu_2007_read_sr = read_u8()? != 0;
        for i in 0..self.ppu_2007_read_latches.len() { self.ppu_2007_read_latches[i] = read_u8()? != 0; }
        self.ppu_2007_pd_rb = read_u8()? != 0;
        self.ppu_2007_read_ale = read_u8()? != 0;
        self.ppu_2007_read_h0_latch = read_u8()? != 0;
        self.ppu_2007_read_xrb = read_u8()? != 0;
        self.ppu_read = read_u8()? != 0;
        self.ppu_2007_write = read_u8()? != 0;
        self.ppu_2007_write_sr = read_u8()? != 0;
        for i in 0..self.ppu_2007_write_latches.len() { self.ppu_2007_write_latches[i] = read_u8()? != 0; }
        self.ppu_2007_db_par = read_u8()? != 0;
        self.ppu_2007_write_ale = read_u8()? != 0;
        self.ppu_2007_tstep_latch = read_u8()? != 0;
        self.ppu_2007_tstep = read_u8()? != 0;
        self.ppu_2007_blnk_latch = read_u8()? != 0;
        self.ppu_2007_palette_ram_enable = read_u8()? != 0;
        self.ppu_2007_write_data = read_u8()?;
        self.ppu_write = read_u8()? != 0;
        self.ppu_pattern_address_register_nt = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_pattern_address_register_at = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_pattern_address_register_chr = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.ppu_commit_nametable_fetch = read_u8()? != 0;
        self.ppu_commit_attribute_fetch = read_u8()? != 0;
        self.ppu_commit_pattern_low_fetch = read_u8()? != 0;
        self.ppu_commit_pattern_high_fetch = read_u8()? != 0;
        self.ppu_a12_prev = read_u8()? != 0;
        self.copy_v = read_u8()? != 0;
        self.skipped_pre_render_dot_341 = read_u8()? != 0;
        self.dot_color = read_u8()?;
        self.prev_dot_color = read_u8()?;
        self.prev_prev_dot_color = read_u8()?;
        self.prev_prev_prev_dot_color = read_u8()?;
        self.palette_ram_address = read_u8()?;
        self.this_dot_read_from_palette_ram = read_u8()? != 0;
        self.apu_put_cycle = read_u8()? != 0;
        self.apu_alignment = read_u8()?;
        self.apu_status_dmc_interrupt = read_u8()? != 0;
        self.apu_status_frame_interrupt = read_u8()? != 0;
        self.apu_status_dmc = read_u8()? != 0;
        self.apu_status_delayed_dmc = read_u8()? != 0;
        self.apu_status_noise = read_u8()? != 0;
        self.apu_status_triangle = read_u8()? != 0;
        self.apu_status_pulse2 = read_u8()? != 0;
        self.apu_status_pulse1 = read_u8()? != 0;
        self.clearing_apu_frame_interrupt = read_u8()? != 0;
        self.apu_delayed_dmc_4015 = read_u8()?;
        self.apu_implicit_abort_dmc_4015 = read_u8()? != 0;
        self.apu_set_implicit_abort_dmc_4015 = read_u8()? != 0;
        for i in 0..self.apu_register.len() { self.apu_register[i] = read_u8()?; }
        self.apu_frame_counter_mode = read_u8()? != 0;
        self.apu_frame_counter_inhibit_irq = read_u8()? != 0;
        self.apu_frame_counter_reset = read_u8()?;
        self.apu_framecounter = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.apu_quarter_frame_clock = read_u8()? != 0;
        self.apu_half_frame_clock = read_u8()? != 0;
        self.apu_envelope_start_flag = read_u8()? != 0;
        self.apu_envelope_divider_clock = read_u8()? != 0;
        self.apu_envelope_decay_level = read_u8()?;
        self.apu_length_counter_pulse1 = read_u8()?;
        self.apu_length_counter_pulse2 = read_u8()?;
        self.apu_length_counter_triangle = read_u8()?;
        self.apu_length_counter_noise = read_u8()?;
        self.apu_length_counter_halt_pulse1 = read_u8()? != 0;
        self.apu_length_counter_halt_pulse2 = read_u8()? != 0;
        self.apu_length_counter_halt_triangle = read_u8()? != 0;
        self.apu_length_counter_halt_noise = read_u8()? != 0;
        self.apu_length_counter_reload_pulse1 = read_u8()? != 0;
        self.apu_length_counter_reload_pulse2 = read_u8()? != 0;
        self.apu_length_counter_reload_triangle = read_u8()? != 0;
        self.apu_length_counter_reload_noise = read_u8()? != 0;
        self.apu_length_counter_reload_value_pulse1 = read_u8()?;
        self.apu_length_counter_reload_value_pulse2 = read_u8()?;
        self.apu_length_counter_reload_value_triangle = read_u8()?;
        self.apu_length_counter_reload_value_noise = read_u8()?;
        self.apu_channel_timer_pulse1 = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.apu_channel_timer_pulse2 = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.apu_channel_timer_triangle = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.apu_channel_timer_noise = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.apu_channel_timer_dmc = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.apu_dmc_enable_irq = read_u8()? != 0;
        self.apu_dmc_loop = read_u8()? != 0;
        self.apu_dmc_rate = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.apu_dmc_output = read_u8()?;
        self.apu_dmc_sample_address = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.apu_dmc_sample_length = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.apu_dmc_bytes_remaining = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.apu_dmc_buffer = read_u8()?;
        self.apu_dmc_address_counter = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.apu_dmc_shifter = read_u8()?;
        self.apu_dmc_shifter_bits_remaining = read_u8()?;
        self.dpcm_up = read_u8()? != 0;
        self.apu_silent = read_u8()? != 0;
        self.audio_cycles_accumulator = f64::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?, read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.audio_sample_accumulator = f32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.audio_sample_count = f32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.audio_host_sample_rate = f64::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?, read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.audio_frame_cycle = u32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.audio_previous_output = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        let mut blip = crate::blip::BlipBuf::new(crate::blip::BlipBuf::MAX_FRAME);
        blip.set_rates(self.cpu_clock(), self.audio_host_sample_rate);
        self.blip = Some(blip);
        self.filter_lp_alpha = f32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.filter_lp_prev_out = f32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.filter_hp1_alpha = f32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.filter_hp1_prev_in = f32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.filter_hp1_prev_out = f32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.filter_hp2_alpha = f32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.filter_hp2_prev_in = f32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.filter_hp2_prev_out = f32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.pulse1_timer = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.pulse1_sequencer_step = read_u8()?;
        self.pulse1_envelope_divider = read_u8()?;
        self.pulse1_envelope_decay_level = read_u8()?;
        self.pulse1_envelope_start_flag = read_u8()? != 0;
        self.pulse1_sweep_divider = read_u8()?;
        self.pulse1_sweep_reload = read_u8()? != 0;
        self.pulse2_timer = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.pulse2_sequencer_step = read_u8()?;
        self.pulse2_envelope_divider = read_u8()?;
        self.pulse2_envelope_decay_level = read_u8()?;
        self.pulse2_envelope_start_flag = read_u8()? != 0;
        self.pulse2_sweep_divider = read_u8()?;
        self.pulse2_sweep_reload = read_u8()? != 0;
        self.triangle_timer = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.triangle_sequencer_step = read_u8()?;
        self.triangle_linear_counter = read_u8()?;
        self.triangle_linear_counter_reload_flag = read_u8()? != 0;
        self.noise_timer = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.noise_shift_register = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.noise_envelope_divider = read_u8()?;
        self.noise_envelope_decay_level = read_u8()?;
        self.noise_envelope_start_flag = read_u8()? != 0;
        self.apu_controller_ports_strobing = read_u8()? != 0;
        self.apu_controller_ports_strobed = read_u8()? != 0;
        self.controller_port1.store(read_u8()?, Ordering::Relaxed);
        self.controller_port2.store(read_u8()?, Ordering::Relaxed);
        self.controller_shift_register1 = read_u8()?;
        self.controller_shift_register2 = read_u8()?;
        self.controller1_shift_counter = read_u8()?;
        self.controller2_shift_counter = read_u8()?;
        self.powerpad_shift_data[0] = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.powerpad_shift_data[1] = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.powerpad_shift_count[0] = read_u8()?;
        self.powerpad_shift_count[1] = read_u8()?;
        self.paddle_readbit[0] = read_u8()?;
        self.paddle_readbit[1] = read_u8()?;
        self.paddle_readbit[2] = read_u8()?;
        self.snes_readbit[0] = read_u8()?;
        self.snes_readbit[1] = read_u8()?;
        self.snes_mouse_readbit[0] = read_u8()?;
        self.snes_mouse_readbit[1] = read_u8()?;
        self.subor_mouse_latch[0] = read_u8()?;
        self.subor_mouse_latch[1] = read_u8()?;
        let mut ht0 = [0u8; 4]; for b in ht0.iter_mut() { *b = read_u8()?; }
        let mut ht1 = [0u8; 4]; for b in ht1.iter_mut() { *b = read_u8()?; }
        self.hori_track_state[0] = u32::from_le_bytes(ht0);
        self.hori_track_state[1] = u32::from_le_bytes(ht1);
        self.hori_track_readbit[0] = read_u8()?;
        self.hori_track_readbit[1] = read_u8()?;
        for p in 0..2usize {
            self.yuxing_mouse_bits[p].clear();
            let len = read_u8()?;
            for _ in 0..len {
                self.yuxing_mouse_bits[p].push_back(read_u8()? != 0);
            }
        }
        self.yuxing_mouse_port[0] = read_u8()?;
        self.yuxing_mouse_port[1] = read_u8()?;
        self.yuxing_mouse_x_mov[0] = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.yuxing_mouse_x_mov[1] = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.yuxing_mouse_y_mov[0] = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.yuxing_mouse_y_mov[1] = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        let mut bm0 = [0u8; 4]; for b in bm0.iter_mut() { *b = read_u8()?; }
        let mut bm1 = [0u8; 4]; for b in bm1.iter_mut() { *b = read_u8()?; }
        self.belsonic_mouse_bits[0] = u32::from_le_bytes(bm0);
        self.belsonic_mouse_bits[1] = u32::from_le_bytes(bm1);
        self.belsonic_mouse_bitptr[0] = read_u8()?;
        self.belsonic_mouse_bitptr[1] = read_u8()?;
        self.belsonic_mouse_strobe[0] = read_u8()?;
        self.belsonic_mouse_strobe[1] = read_u8()?;
        self.belsonic_mouse_byte_num[0] = read_u8()?;
        self.belsonic_mouse_byte_num[1] = read_u8()?;
        self.belsonic_mouse_x_mov[0] = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.belsonic_mouse_x_mov[1] = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.belsonic_mouse_y_mov[0] = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.belsonic_mouse_y_mov[1] = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        let mut mm0 = [0u8; 4]; for b in mm0.iter_mut() { *b = read_u8()?; }
        let mut mm1 = [0u8; 4]; for b in mm1.iter_mut() { *b = read_u8()?; }
        self.megabook_mouse_bits[0] = u32::from_le_bytes(mm0);
        self.megabook_mouse_bits[1] = u32::from_le_bytes(mm1);
        self.megabook_mouse_bitptr[0] = read_u8()?;
        self.megabook_mouse_bitptr[1] = read_u8()?;
        self.megabook_mouse_strobe[0] = read_u8()?;
        self.megabook_mouse_strobe[1] = read_u8()?;
        self.megabook_mouse_byte_num[0] = read_u8()?;
        self.megabook_mouse_byte_num[1] = read_u8()?;
        self.megabook_mouse_x_mov[0] = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.megabook_mouse_x_mov[1] = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.megabook_mouse_y_mov[0] = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.megabook_mouse_y_mov[1] = i32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.ps2_mouse_direction[0] = read_u8()? != 0;
        self.ps2_mouse_direction[1] = read_u8()? != 0;
        for p in 0..2usize {
            self.load_ps2_port(p, &mut || read_u8())?;
        }
        self.fourscore_readbit[0] = read_u8()?;
        self.fourscore_readbit[1] = read_u8()?;
        self.expansion_adapter_ports[0].store(read_u8()?, Ordering::Relaxed);
        self.expansion_adapter_ports[1].store(read_u8()?, Ordering::Relaxed);
        self.expansion_adapter_ports[2].store(read_u8()?, Ordering::Relaxed);
        self.expansion_adapter_ports[3].store(read_u8()?, Ordering::Relaxed);
        self.expansion_adapter_shift_register[0] = read_u8()?;
        self.expansion_adapter_shift_register[1] = read_u8()?;
        self.expansion_adapter_shift_register[2] = read_u8()?;
        self.expansion_adapter_shift_register[3] = read_u8()?;
        self.oeka_strobe = read_u8()? != 0;
        self.oeka_shift = read_u8()? != 0;
        self.oeka_state_buffer = u32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.family_trainer_ignore_rows = read_u8()?;
        let mut ft_state = self.family_trainer_state.lock().unwrap();
        for slot in ft_state.iter_mut() {
            *slot = read_u8()?;
        }
        drop(ft_state);
        let mut hs_state = self.hyper_shot_state.lock().unwrap();
        for slot in hs_state.iter_mut() {
            *slot = read_u8()?;
        }
        drop(hs_state);
        self.hyper_shot_enable_p1 = read_u8()? != 0;
        self.hyper_shot_enable_p2 = read_u8()? != 0;
        let mut bh0 = [0u8; 4]; for b in bh0.iter_mut() { *b = read_u8()?; }
        let mut bh1 = [0u8; 4]; for b in bh1.iter_mut() { *b = read_u8()?; }
        self.bandai_hyper_state[0] = u32::from_le_bytes(bh0);
        self.bandai_hyper_state[1] = u32::from_le_bytes(bh1);
        self.bandai_hyper_readbit[0] = read_u8()?;
        self.bandai_hyper_readbit[1] = read_u8()?;
        for slot in self.turbo_file_data.iter_mut() {
            *slot = read_u8()?;
        }
        self.turbo_file_position = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.turbo_file_last_write = read_u8()?;
        for slot in self.battle_box_data.iter_mut() {
            *slot = read_u8()?;
        }
        self.battle_box_last_write = read_u8()?;
        self.battle_box_address = read_u8()?;
        self.battle_box_chip_select = read_u8()?;
        self.battle_box_output = read_u8()?;
        self.battle_box_write_enabled = read_u8()? != 0;
        self.battle_box_input_bit_position = read_u8()?;
        self.battle_box_input_data = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.battle_box_is_write = read_u8()? != 0;
        self.battle_box_is_read = read_u8()? != 0;
        let mut fb_state = self.family_basic_state.lock().unwrap();
        for slot in fb_state.iter_mut() {
            *slot = read_u8()?;
        }
        drop(fb_state);
        self.family_basic_row = read_u8()?;
        self.family_basic_column = read_u8()?;
        self.family_basic_enabled = read_u8()? != 0;
        let mut pt_state = self.party_tap_state.lock().unwrap();
        for slot in pt_state.iter_mut() {
            *slot = read_u8()?;
        }
        drop(pt_state);
        self.party_tap_buffer = read_u8()?;
        self.party_tap_read_count = read_u8()?;
        self.party_tap_strobe = read_u8()? != 0;
        let mut pc_state = self.pachinko_state.lock().unwrap();
        for slot in pc_state.iter_mut() {
            *slot = read_u8()?;
        }
        drop(pc_state);
        self.pachinko_analog = read_u8()?;
        self.pachinko_buffer = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.pachinko_strobe = read_u8()? != 0;
        let mut pb_state = self.punching_bag_state.lock().unwrap();
        for slot in pb_state.iter_mut() {
            *slot = read_u8()?;
        }
        drop(pb_state);
        self.punching_bag_selected_sensors = read_u8()?;
        let mut jm_state = self.jissen_mahjong_state.lock().unwrap();
        for slot in jm_state.iter_mut() {
            *slot = read_u8()?;
        }
        drop(jm_state);
        self.jissen_mahjong_row = read_u8()?;
        self.jissen_mahjong_state_buffer = u32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]);
        self.jissen_mahjong_strobe = read_u8()? != 0;
        let mut sk_state = self.subor_keyboard_state.lock().unwrap();
        for slot in sk_state.iter_mut() {
            *slot = read_u8()?;
        }
        drop(sk_state);
        self.subor_keyboard_row = read_u8()?;
        self.subor_keyboard_column = read_u8()?;
        self.subor_keyboard_enabled = read_u8()? != 0;
        let mut mcc_bytes = [0u8; 8];
        for b in mcc_bytes.iter_mut() { *b = read_u8()?; }
        self.master_cycle_counter = u64::from_le_bytes(mcc_bytes);
        for slot in self.barcode_battler_stream.iter_mut() { *slot = read_u8()?; }
        let mut bbc_bytes = [0u8; 8];
        for b in bbc_bytes.iter_mut() { *b = read_u8()?; }
        self.barcode_battler_insert_cycle = u64::from_le_bytes(bbc_bytes);
        self.barcode_battler_active = read_u8()? != 0;
        self.virtualboy_readbit[0] = read_u8()?;
        self.virtualboy_readbit[1] = read_u8()?;
        self.virtualboy_state_buffer[0] = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.virtualboy_state_buffer[1] = u16::from_le_bytes([read_u8()?, read_u8()?]);
        self.data_pins_are_not_floating = read_u8()? != 0;
        self.frame_advance_reached_vblank = read_u8()? != 0;
        let mapper_len = u32::from_le_bytes([read_u8()?, read_u8()?, read_u8()?, read_u8()?]) as usize;
        if mapper_len > 0 {
            let mut mapper_state = vec![0u8; mapper_len];
            for i in 0..mapper_len {
                mapper_state[i] = read_u8()?;
            }
        if let Some(cart) = &mut self.cart {
            cart.with_mapper(|mapper, cart| {
                mapper.load_mapper_registers(cart, &mapper_state, 0);
            });
            cart.refresh_bank_offsets();
            self.onebus_chr_routing_cart = cart.mapper_chip.onebus_chr_routing_ppu();
            self.expansion_audio_type = cart.mapper_chip.expansion_audio_type();
        }
        }
        if p < data.len() {
            for i in 0..self.um6578_extra_ram.len() {
                if p < data.len() { self.um6578_extra_ram[i] = data[p]; p+=1; }
            }
            for bank in &mut self.um6578_vram {
                for i in 0..bank.len() { if p < data.len() { bank[i] = data[p]; p+=1; } }
            }
            if p < data.len() { self.um6578_reg2008 = data[p]; p+=1; }
            if p < data.len() { self.um6578_color_mask = data[p]; p+=1; }
            if p < data.len() { self.um6578_dma_control = data[p]; p+=1; }
            if p < data.len() { self.um6578_dma_page = data[p]; p+=1; }
            if p + 1 < data.len() { self.um6578_dma_source = u16::from_le_bytes([data[p], data[p+1]]); p+=2; }
            if p + 1 < data.len() { self.um6578_dma_target = u16::from_le_bytes([data[p], data[p+1]]); p+=2; }
            if p + 1 < data.len() { self.um6578_dma_length = u16::from_le_bytes([data[p], data[p+1]]); p+=2; }
            if p + 3 < data.len() { self.um6578_dma_busy = u32::from_le_bytes([data[p], data[p+1], data[p+2], data[p+3]]); p+=4; }
        if p < data.len() { self.um6578_nt_tile_byte = data[p]; p+=1; }
        if p < data.len() { self.um6578_nt_attr_byte = data[p]; p+=1; }
        if p < data.len() { self.um6578_bg_palette = data[p]; p+=1; }
        if p < data.len() { self.um6578_bg_palette_lo = data[p]; p+=1; }
            for i in 0..self.um6578_chr_ram.len() {
                if p < data.len() { self.um6578_chr_ram[i] = data[p]; p+=1; }
            }
        }
        {
            let mut pk_state = self.pec586_keyboard_state.lock().unwrap();
            for slot in pk_state.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        if p < data.len() { self.pec586_kspos = data[p]; p+=1; }
        if p < data.len() { self.pec586_ksindex = data[p]; p+=1; }
        if p < data.len() { self.pec586_kstrobe = data[p]; p+=1; }
        {
            let mut b79_state = self.bit79_keyboard_state.lock().unwrap();
            for slot in b79_state.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        if p < data.len() { self.bit79_keyboard_row = data[p]; p+=1; }
        if p < data.len() { self.bit79_keyboard_column = data[p]; p+=1; }
        if p < data.len() { self.bit79_keyboard_strobe = data[p]; p+=1; }
        {
            let mut kd_state = self.keda_keyboard_state.lock().unwrap();
            for slot in kd_state.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        if p < data.len() { self.keda_keyboard_row = data[p]; p+=1; }
        if p < data.len() { self.keda_keyboard_column = data[p]; p+=1; }
        if p < data.len() { self.keda_keyboard_strobe = data[p]; p+=1; }
        {
            let mut kw_state = self.kingwon_keyboard_state.lock().unwrap();
            for slot in kw_state.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        if p < data.len() { self.kingwon_keyboard_row = data[p]; p+=1; }
        if p < data.len() { self.kingwon_keyboard_column = data[p]; p+=1; }
        if p < data.len() { self.kingwon_keyboard_bits = data[p]; p+=1; }
        if p < data.len() { self.zecheng_keyboard_bits1 = data[p]; p+=1; }
        if p < data.len() { self.zecheng_keyboard_bits2 = data[p]; p+=1; }
        if p < data.len() { self.zecheng_keyboard_strobe = data[p] != 0; p+=1; }
        if p < data.len() {
            *self.zecheng_keyboard_buttons.lock().unwrap() = data[p];
            p+=1;
        }
        if p < data.len() {
            *self.zecheng_keyboard_keys.lock().unwrap() = data[p];
            p+=1;
        }
        {
            let mut qk_buttons = self.quiz_king_buttons.lock().unwrap();
            for slot in qk_buttons.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        if p < data.len() { self.quiz_king_data_r = data[p]; p+=1; }
        if p < data.len() { self.quiz_king_funky_mode = data[p] != 0; p+=1; }
        if p < data.len() { self.quiz_king_strobe = data[p] != 0; p+=1; }
        {
            let mut tr_buttons = self.top_rider_buttons.lock().unwrap();
            for slot in tr_buttons.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        let mut read_u32 = || -> Result<u32, String> {
            if p + 3 < data.len() {
                let v = u32::from_le_bytes([data[p], data[p+1], data[p+2], data[p+3]]);
                p += 4;
                Ok(v)
            } else {
                Ok(0)
            }
        };
        self.top_rider_bs = read_u32()?;
        self.top_rider_bss = read_u32()?;
        self.top_rider_boop = read_u32()?;
        {
            let mut fns_buttons = self.fami_net_sys_buttons.lock().unwrap();
            for slot in fns_buttons.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        let mut fns_data_bytes = [0u8; 4];
        for b in fns_data_bytes.iter_mut() {
            if p < data.len() { *b = data[p]; p+=1; }
        }
        self.fami_net_sys_data = u32::from_le_bytes(fns_data_bytes);
        if p < data.len() { self.fami_net_sys_readbit = data[p]; p+=1; }
        if p < data.len() { self.fami_net_sys_prev_strobe = data[p] != 0; }
        {
            let mut cp_input = self.city_patrolman_input.lock().unwrap();
            for slot in cp_input.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        if p < data.len() { self.city_patrolman_strobe = data[p]; p+=1; }
        if p + 3 < data.len() {
            self.city_patrolman_time_out = u32::from_le_bytes([data[p], data[p+1], data[p+2], data[p+3]]);
            p += 4;
            self.city_patrolman_shift_reg = u32::from_le_bytes([data[p], data[p+1], data[p+2], data[p+3]]);
            p += 4;
        }
        {
            let mut mog_buttons = self.moguraa_buttons.lock().unwrap();
            for slot in mog_buttons.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        if p + 1 < data.len() {
            self.moguraa_bits = u16::from_le_bytes([data[p], data[p+1]]);
            p += 2;
        }
        if p < data.len() { self.moguraa_sel = data[p]; p+=1; }
        {
            let mut gnc_buttons = self.golden_nugget_buttons.lock().unwrap();
            for slot in gnc_buttons.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        if p < data.len() { self.golden_nugget_strobe = data[p]; p+=1; }
        if p < data.len() { self.golden_nugget_shift = data[p]; p+=1; }
        {
            let mut abl_buttons = self.abl_pinball_buttons.lock().unwrap();
            for slot in abl_buttons.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        if p + 1 < data.len() {
            self.abl_pinball_count = i16::from_le_bytes([data[p], data[p+1]]);
            p += 2;
        }
        if p + 1 < data.len() {
            self.abl_pinball_plunger = i16::from_le_bytes([data[p], data[p+1]]);
            p += 2;
        }
        if p + 3 < data.len() {
            self.abl_pinball_plunger_reset_count = i32::from_le_bytes([data[p], data[p+1], data[p+2], data[p+3]]);
            p += 4;
        }
        {
            let mut tv_buttons = self.tv_pump_buttons.lock().unwrap();
            for slot in tv_buttons.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        {
            let mut tr_buttons = self.triface_mahjong_buttons.lock().unwrap();
            for slot in tr_buttons.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        if p < data.len() { self.triface_mahjong_column = data[p]; p+=1; }
        if p < data.len() { self.triface_mahjong_row = data[p]; p+=1; }
        for slot in self.triface_mahjong_keys.iter_mut() {
            if p >= data.len() { break; }
            *slot = data[p]; p+=1;
        }
        {
            let mut mg_buttons = self.mahjong_gekitou_buttons.lock().unwrap();
            for slot in mg_buttons.iter_mut() {
                if p >= data.len() { break; }
                *slot = data[p]; p+=1;
            }
        }
        if p < data.len() { self.mahjong_gekitou_bits = data[p]; p+=1; }
        if p < data.len() { self.mahjong_gekitou_bit_ptr = data[p]; p+=1; }
        if p < data.len() { self.mahjong_gekitou_strobe = data[p]; }
        if p < data.len() { self.ppu_oam_read_latch = data[p]; p+=1; }
        if p < data.len() { self.oam2_reset_signal = data[p]; p+=1; }
        if p + 4 <= data.len() {
            let ra_len = u32::from_le_bytes([data[p], data[p+1], data[p+2], data[p+3]]) as usize;
            p += 4;
            if p + ra_len <= data.len() {
                crate::ra::deserialize_progress(&data[p..p + ra_len]);
                p += ra_len;
            }
        }
        if p + 3 <= data.len() && (p + 4 > data.len() || &data[p..p + 4] != Self::STATE_MOVIE_MAGIC) {
            self.apu_dmc_lfsr = u16::from_le_bytes([data[p], data[p + 1]]);
            self.apu_dmc_rate4 = data[p + 2] & 0x0F;
        }
        self.movie_validate_savestate_trailer(data)?;
        Ok(())
    }

    fn movie_validate_savestate_trailer(&mut self, data: &[u8]) -> Result<(), String> {
        let len = data.len();
        let (magic, trailer_guid) = if len >= Self::STATE_MOVIE_TRAILER_LEN
            && &data[len - Self::STATE_MOVIE_TRAILER_LEN..len - Self::STATE_MOVIE_TRAILER_LEN + 4] == Self::STATE_MOVIE_MAGIC
        {
            let m = len - Self::STATE_MOVIE_TRAILER_LEN;
            let mut g = [0u8; 16];
            g.copy_from_slice(&data[len - 16..len]);
            (Some(m), Some(g))
        } else if len >= Self::STATE_LEGACY_TRAILER_LEN
            && &data[len - Self::STATE_LEGACY_TRAILER_LEN..len - Self::STATE_LEGACY_TRAILER_LEN + 4] == Self::STATE_MOVIE_MAGIC
        {
            let m = len - Self::STATE_LEGACY_TRAILER_LEN;
            (Some(m), None)
        } else {
            (None, None)
        };

        let Some(magic) = magic else {
            if self.movie.is_providing_input() {
                return Err("Cannot load this save state while a movie is playing — it was created without movie context and would desynchronize the movie.".to_string());
            }
            return Ok(());
        };
        let mut ofs = magic + Self::STATE_MOVIE_MAGIC.len();
        let active = data[ofs] != 0;
        ofs += 1;
        let cursor = u64::from_le_bytes(data[ofs..ofs + 8].try_into().unwrap());
        ofs += 8;
        let frames = u32::from_le_bytes(data[ofs..ofs + 4].try_into().unwrap());
        ofs += 4;
        let events = u32::from_le_bytes(data[ofs..ofs + 4].try_into().unwrap());
        if !active {
            if self.movie.is_providing_input() {
                return Err("Cannot load this save state while a movie is playing — it was created without movie context and would desynchronize the movie.".to_string());
            }
            return Ok(());
        }
        let mv = &mut self.movie;
        if !mv.has_movie() {
            return Err("Cannot load this save state — it contains movie data, but no movie is loaded. Load the matching movie first.".to_string());
        }

        if let Some(state_guid) = trailer_guid {
            let current_guid = crate::movie::guid_to_bytes(&mv.file.guid);
            if state_guid != current_guid {
                return Err("Cannot load this save state — it belongs to a different movie file and would desynchronize playback.".to_string());
            }
        } else if mv.is_providing_input() && (mv.file.frames.len() as u32 != frames || mv.file.events.len() as u32 != events) {
            return Err("Cannot load this save state — it belongs to a different movie file and would desynchronize playback.".to_string());
        }

        if mv.is_providing_input() {
            if cursor as usize > mv.file.frames.len() {
                return Err("Cannot load this save state — cursor position exceeds movie length.".to_string());
            }
            if mv.mode == crate::movie::MovieMode::RecordingFromPlayback && !mv.read_only {
                let f = (cursor as usize).min(mv.file.frames.len());
                mv.file.frames.truncate(f);
                mv.file.events.retain(|ev| ev.frame < f as u64);
                mv.cursor = f as u64;
                mv.mode = crate::movie::MovieMode::Recording;
                mv.file.rerecords += 1;
                mv.dirty = true;
            } else {
                mv.cursor = cursor.min(mv.file.frames.len() as u64);
            }
        } else if mv.mode == crate::movie::MovieMode::Recording && mv.has_movie() {
            if mv.read_only {
                mv.mode = crate::movie::MovieMode::Playing;
                mv.cursor = cursor.min(mv.file.frames.len() as u64);
            } else {
                let f = (cursor as usize).min(mv.file.frames.len());
                mv.file.frames.truncate(f);
                mv.file.events.retain(|ev| ev.frame < f as u64);
                mv.cursor = f as u64;
                mv.file.rerecords += 1;
                mv.dirty = true;
            }
        } else if mv.has_movie() {
            mv.cursor = cursor.min(mv.file.frames.len() as u64);
        } else {
            return Err("Cannot load this save state — it contains movie data, but no movie is loaded. Load the matching movie first.".to_string());
        }
        Ok(())
    }
}
