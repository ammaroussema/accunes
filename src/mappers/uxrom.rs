use crate::cartridge::Cartridge;
use crate::mapper::{FetchResult, Mapper};
const VS_FRAME_CYCLES: u64 = 29780;

#[derive(Clone, Debug)]
pub struct UxromConfig {
    pub prg_ram_size: usize,
    pub chr_ram_size: usize,
    pub bus_conflict: bool,
}

impl UxromConfig {
    pub fn for_ines(header: &[u8], sub_mapper: u8, chr_size: u8) -> Self {
        let nes2 = is_nes20(header);
        let prg_ram_size = if nes2 {
            let volatile_kb = nes20_ram_kb(header[10] & 0x0F);
            let battery_kb = nes20_ram_kb((header[10] >> 4) & 0x0F);
            (volatile_kb + battery_kb) * 1024
        } else {
            0
        };
        let chr_ram_size = if chr_size > 0 {
            0
        } else if nes2 {
            let volatile_kb = nes20_ram_kb(header[11] & 0x0F);
            let battery_kb = nes20_ram_kb((header[11] >> 4) & 0x0F);
            (volatile_kb + battery_kb) * 1024
        } else {
            0x2000
        };
        let bus_conflict = nes2 && sub_mapper == 2;
        Self {
            prg_ram_size,
            chr_ram_size,
            bus_conflict,
        }
    }
}

fn is_nes20(header: &[u8]) -> bool {
    header.len() >= 16 && (header[7] & 0x0C) == 0x08
}

fn nes20_ram_kb(shift: u8) -> usize {
    if shift == 0 {
        0
    } else {
        (64usize << shift) / 1024
    }
}

fn prg_banks(cart: &Cartridge) -> usize {
    cart.prg_rom.len() / 0x4000
}

fn prg16_bank_index(cart: &Cartridge, bank: u8) -> usize {
    let banks = prg_banks(cart);
    if banks == 0 {
        0
    } else {
        (bank as usize) % banks
    }
}

fn fixed_bank_index(cart: &Cartridge) -> usize {
    let banks = prg_banks(cart);
    if banks == 0 {
        0
    } else {
        (cart.prg_size_minus_1 as usize) % banks
    }
}
pub(crate) fn uxrom_prg_bank_offsets(cart: &Cartridge, bank_select: u8) -> Option<[usize; 8]> {
    let len = cart.prg_rom.len();
    if len == 0 {
        return None;
    }
    let bank0 = prg16_bank_index(cart, bank_select);
    let bank1 = fixed_bank_index(cart);
    let mut offsets = [0; 8];
    for i in 0..4 {
        offsets[i] = (bank0 * 0x4000 + i * 0x1000) % len;
        offsets[4 + i] = (bank1 * 0x4000 + i * 0x1000) % len;
    }
    Some(offsets)
}

pub(crate) fn read_prg_rom(cart: &Cartridge, bank_select: u8, address: u16) -> u8 {
    let len = cart.prg_rom.len();
    if len == 0 {
        return 0;
    }
    if address >= 0xC000 {
        let bank = fixed_bank_index(cart);
        let offset = bank * 0x4000 + (address as usize & 0x3FFF);
        cart.prg_rom[offset % len]
    } else if address >= 0x8000 {
        let bank = prg16_bank_index(cart, bank_select);
        let offset = bank * 0x4000 + (address as usize & 0x3FFF);
        cart.prg_rom[offset % len]
    } else {
        0
    }
}
pub(crate) fn mirror_address(
    alternative_nametable: bool,
    horizontal_mirroring: bool,
    address: u16,
) -> u16 {
    if alternative_nametable {
        address
    } else if horizontal_mirroring {
        (address & 0x33FF) | ((address & 0x0800) >> 1)
    } else {
        address & 0x37FF
    }
}

fn prg_ram_index(config: &UxromConfig, address: u16) -> Option<usize> {
    if config.prg_ram_size == 0 || address < 0x6000 || address >= 0x8000 {
        return None;
    }
    let off = (address - 0x6000) as usize;
    if off >= config.prg_ram_size {
        return None;
    }
    Some(off)
}

pub struct MapperUxROM {
    config: UxromConfig,
    bank_select: u8,
    vsdip: u8,
    coinon: u8,
    coinon2: u8,
    service: u8,
    cycle_accum: u64,
}

impl MapperUxROM {
    pub fn new(config: UxromConfig) -> Self {
        Self {
            config,
            bank_select: 0,
            vsdip: 0,
            coinon: 0,
            coinon2: 0,
            service: 0,
            cycle_accum: 0,
        }
    }
}

impl Mapper for MapperUxROM {
    fn fetch_prg(&mut self, cart: &Cartridge, address: u16) -> FetchResult {
        if address >= 0x8000 {
            FetchResult {
                data: read_prg_rom(cart, self.bank_select, address),
                driven: true,
            }
        } else if address >= 0x6000 && address < 0x8000 && !cart.prg_ram.is_empty() {
            let idx = if cart.is_vs_system {
                (address as usize & 0x7FF) % cart.prg_ram.len()
            } else if let Some(i) = prg_ram_index(&self.config, address) {
                if i < cart.prg_ram.len() { i } else { return FetchResult { data: 0, driven: false }; }
            } else {
                return FetchResult { data: 0, driven: false };
            };
            FetchResult {
                data: cart.prg_ram[idx],
                driven: true,
            }
        } else {
            FetchResult {
                data: 0,
                driven: false,
            }
        }
    }

    fn store_prg(&mut self, cart: &mut Cartridge, address: u16, data: u8) {
        if address >= 0x6000 && address < 0x8000 && !cart.prg_ram.is_empty() {
            let idx = if cart.is_vs_system {
                (address as usize & 0x7FF) % cart.prg_ram.len()
            } else if let Some(i) = prg_ram_index(&self.config, address) {
                if i < cart.prg_ram.len() { i } else { return; }
            } else {
                return;
            };
            cart.prg_ram[idx] = data;
        } else if address >= 0x8000 {
            self.bank_select = if self.config.bus_conflict {
                data & read_prg_rom(cart, self.bank_select, address)
            } else {
                data
            };
        }
    }

    fn prg_bank_offsets(&self, cart: &Cartridge) -> Option<[usize; 8]> {
        uxrom_prg_bank_offsets(cart, self.bank_select)
    }

    fn chr_bank_offsets(&self, cart: &Cartridge) -> Option<[usize; 8]> {
        crate::mapper::fixed_chr_bank_offsets(cart, 0)
    }

    fn nt_bank_offsets(&self, cart: &Cartridge) -> Option<[usize; 4]> {
        if cart.alternative_nametable_arrangement {
            None
        } else {
            Some(crate::mapper::standard_nt_bank_offsets(cart.nametable_horizontal_mirroring))
        }
    }

    fn mirror_nametable(&self, cart: &Cartridge, address: u16) -> u16 {
        mirror_address(
            cart.alternative_nametable_arrangement,
            cart.nametable_horizontal_mirroring,
            address,
        )
    }

    fn fetch_ppu(
        &mut self,
        _prg_rom: &[u8],
        chr_rom: &[u8],
        _prg_ram: &[u8],
        chr_ram: &[u8],
        prg_vram: &[u8],
        using_chr_ram: bool,
        nametable_horizontal_mirroring: bool,
        alternative_nametable_arrangement: bool,
        ppu_address_bus: u16,
        ppu_octal_latch: u8,
        vram: &[u8],
    ) -> (u8, u16) {
        let address = (ppu_address_bus & 0x3F00) | ppu_octal_latch as u16;
        let ciram = address >= 0x2000;
        let mut new_addr_bus = ppu_address_bus & 0xFF00;
        if !ciram {
            if using_chr_ram && !chr_ram.is_empty() {
                let mask = chr_ram.len() - 1;
                new_addr_bus |= chr_ram[(address as usize) & mask] as u16;
            } else if !chr_rom.is_empty() {
                new_addr_bus |= chr_rom[address as usize % chr_rom.len()] as u16;
            }
        } else {
            let mirrored = mirror_address(
                alternative_nametable_arrangement,
                nametable_horizontal_mirroring,
                address,
            );
            let byte = if alternative_nametable_arrangement && (mirrored & 0x0800) != 0 {
                let idx = (mirrored & 0x7FF) as usize;
                if idx < prg_vram.len() {
                    prg_vram[idx]
                } else {
                    0
                }
            } else {
                vram[(mirrored & 0x7FF) as usize]
            };
            new_addr_bus |= byte as u16;
        }
        (new_addr_bus as u8, new_addr_bus)
    }

    fn store_ppu(&mut self, cart: &mut Cartridge, address: u16, data: u8, vram: &mut [u8]) {
        if address < 0x2000 {
            if cart.using_chr_ram && !cart.chr_ram.is_empty() {
                let mask = cart.chr_ram.len() - 1;
                cart.chr_ram[(address as usize) & mask] = data;
            }
        } else if address >= 0x2000 && address < 0x3F00 {
            let mirrored = self.mirror_nametable(cart, address);
            if cart.alternative_nametable_arrangement && (mirrored & 0x0800) != 0 {
                let idx = (mirrored & 0x7FF) as usize;
                if idx < cart.prg_vram.len() {
                    cart.prg_vram[idx] = data;
                }
            } else {
                vram[(mirrored & 0x7FF) as usize] = data;
            }
        }
    }

    fn save_mapper_registers(&self, cart: &Cartridge) -> Vec<u8> {
        let mut state = Vec::new();
        state.extend_from_slice(&cart.prg_ram);
        state.extend_from_slice(&cart.chr_ram);
        state.push(self.bank_select);
        state.push(self.vsdip);
        state.push(self.coinon);
        state.push(self.coinon2);
        state.push(self.service);
        state
    }

    fn load_mapper_registers(&mut self, cart: &mut Cartridge, state: &[u8], start: usize) -> usize {
        let mut p = start;
        for i in 0..cart.prg_ram.len() {
            cart.prg_ram[i] = state[p];
            p += 1;
        }
        for i in 0..cart.chr_ram.len() {
            cart.chr_ram[i] = state[p];
            p += 1;
        }
        self.bank_select = state[p]; p += 1;
        self.vsdip = state.get(p).copied().unwrap_or(0); p += 1;
        self.coinon = state.get(p).copied().unwrap_or(0); p += 1;
        self.coinon2 = state.get(p).copied().unwrap_or(0); p += 1;
        self.service = state.get(p).copied().unwrap_or(0); p += 1;
        p
    }

    fn adjust_controller_read(&self, address: u16, value: u8) -> u8 {
        if address & 0x1F == 0x16 {
            let mut vs = value & 0x01;
            if self.service > 0 { vs |= 0x04; }
            vs |= (self.vsdip & 0x03) << 3;
            if self.coinon > 0 { vs |= 0x20; }
            if self.coinon2 > 0 { vs |= 0x40; }
            vs
        } else if address & 0x1F == 0x17 {
            (value & 0x01) | (self.vsdip & 0xFC)
        } else {
            value
        }
    }

    fn insert_coin(&mut self, coin: u8) {
        match coin {
            0 => self.coinon = 6,
            1 => self.coinon2 = 6,
            _ => {}
        }
    }

    fn service_button(&mut self) {
        self.service = 6;
    }

    fn get_dip_switches(&self) -> u8 {
        self.vsdip
    }

    fn set_dip_switches(&mut self, value: u8) {
        self.vsdip = value;
    }

    fn needs_cpu_clock(&self) -> bool { true }

    fn cpu_clock(&mut self, _cycles: u8) -> bool {
        self.cycle_accum += _cycles as u64;
        if self.cycle_accum >= VS_FRAME_CYCLES {
            self.cycle_accum = 0;
            if self.coinon > 0 { self.coinon -= 1; }
            if self.coinon2 > 0 { self.coinon2 -= 1; }
            if self.service > 0 { self.service -= 1; }
        }
        false
    }

    fn reset(&mut self) {
        self.bank_select = 0;
        self.vsdip = 0;
        self.coinon = 0;
        self.coinon2 = 0;
        self.service = 0;
        self.cycle_accum = 0;
    }
}
