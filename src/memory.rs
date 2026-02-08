#![allow(unused)]
const fn kb_to_b(kb: usize) -> usize {
    return kb * 1024;
}
const fn mb_to_b(mb: usize) -> usize {
    return mb * 1024 * 1024;
}
fn split_address(address: u32) -> (usize, usize) {
    let u_address = address as usize;
    ((u_address >> 24) & 0xF, u_address & 0xFFFFFF)
}

fn combine_lil_endian_u32(a: u8, b: u8, c: u8, d: u8) -> u32 {
    let (w, x, y, z) = (a as u32, b as u32, c as u32, d as u32);
    w | (x << 8) | (y << 16) | (z << 24)
}
fn combine_lil_endian_u16(a: u8, b: u8) -> u16 {
    let (x, y) = (a as u16, b as u16);
    x | (y << 8)
}

pub struct Memory {
    inst_tcm: [u8; kb_to_b(32)],
    data_tcm: [u8; kb_to_b(16)],
    main_mem: [u8; mb_to_b(4)],
    wram: [u8; kb_to_b(32)], // allocate max, limit use
    io_ports: [u8; kb_to_b(20)], // TODO: check this value
    palettes: [u8; kb_to_b(2)],
    vram_bg_a: [u8; kb_to_b(512)],
    vram_bg_b: [u8; kb_to_b(128)],
    vram_obj_a: [u8; kb_to_b(256)],
    vram_obj_b: [u8; kb_to_b(128)],
    vram: [u8; kb_to_b(656)],
    oam: [u8; kb_to_b(2)],
    gba_rom: [u8; mb_to_b(32)],
    gba_ram: [u8; kb_to_b(64)],
    bios: [u8; kb_to_b(32)],
}
impl Memory {
    pub fn new() -> Self {
        Self {
            inst_tcm: [0; kb_to_b(32)],
            data_tcm: [0; kb_to_b(16)],
            main_mem: [0; mb_to_b(4)],
            wram: [0; kb_to_b(32)], // allocate max, limit use
            io_ports: [0; kb_to_b(20)], // TODO: check this value
            palettes: [0; kb_to_b(2)],
            vram_bg_a: [0; kb_to_b(512)],
            vram_bg_b: [0; kb_to_b(128)],
            vram_obj_a: [0; kb_to_b(256)],
            vram_obj_b: [0; kb_to_b(128)],
            vram: [0; kb_to_b(656)],
            oam: [0; kb_to_b(2)],
            gba_rom: [0; mb_to_b(32)],
            gba_ram: [0; kb_to_b(64)],
            bios: [0; kb_to_b(32)],
        }
    }

    pub fn read_u8(&self, address: u32) -> u8 {
        let (hi, lo) = split_address(address);

        match hi {
            0x0 => self.inst_tcm[lo],
            0x2 => self.main_mem[lo],
            0x3 => self.wram[lo],
            0x4 => self.io_ports[lo],
            0x5 => self.palettes[lo],
            0x6 => {
                let diff = lo >> 24;
                let r_lo = lo & !diff;
                match diff {
                    0x0 => self.vram_bg_a[r_lo],
                    0x2 => self.vram_bg_b[r_lo],
                    0x4 => self.vram_obj_a[r_lo],
                    0x6 => self.vram_obj_b[r_lo],
                    0x8 => self.vram[r_lo],
                    _ => unreachable!(),
                }
            }
            0x7 => self.oam[lo],
            0x8 => self.gba_rom[lo],
            0xa => self.gba_ram[lo],
            0xFF => self.bios[lo],
            _ => unreachable!(),
        }
    }

    pub fn read_u16(&self, address: u32) -> u16 {
        return combine_lil_endian_u16(
            self.read_u8(address + 0), 
            self.read_u8(address + 1),
        );
    }

    pub fn read_u32(&self, address: u32) -> u32 {
        return combine_lil_endian_u32(
            self.read_u8(address + 0), 
            self.read_u8(address + 1), 
            self.read_u8(address + 2), 
            self.read_u8(address + 3),
        );
    }

    pub fn write_u8(&mut self, address: u32, data: u8) {
        todo!();
    }
    pub fn write_u16(&mut self, address: u32, data: u16) {
        todo!();
    }
    pub fn write_u32(&mut self, address: u32, data: u32) {
        todo!();
    }
}
