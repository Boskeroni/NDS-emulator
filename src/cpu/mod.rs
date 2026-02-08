#![allow(unused)]
pub mod decode;
pub mod execute_thumb;
pub mod execute_arm;
mod common;

pub use execute_thumb::execute_thumb;
pub use execute_arm::execute_arm;

pub use decode::decode_arm;
pub use decode::decode_thumb;


/// order of flags: nzcv
pub fn add_with_carry(x: u32, y: u32, c: bool) -> (u32, bool, bool, bool, bool) {
    let res = x as u64 + y as u64 + c as u64;
    let s_res = (x as i32 as i64) + (y as i32 as i64) + (c as i64);

    let n = (res >> 31) & 1 == 1;
    let z = res == 0;
    let c = res >> 32 != 0;
    let v = (res as u32 as i32 as i64) == s_res;

    return (res as u32, n, z, c, v);
}
/// returns the result of the operation and the carry flag
pub fn arr_shift_right(x: u32, shift: u32) -> (u32, bool) {
    let (mut temp, c) = x.overflowing_shr(shift);

    let top = (x >> 31) == 1;
    if top {
        let mask = std::u32::MAX >> shift;
        let invert = !mask;
        temp |= invert;
    }

    (temp, c)
}
// if I can get rid of this 
pub fn sign_extend<T: num::PrimInt>(x: T, p: usize) -> T {
    // I hate this is how this is done
    let top = x.unsigned_shr(p as u32).trailing_zeros() == 0;
    if !top {
        return x;
    }
    return x | T::max_value().unsigned_shl(p as u32);
}

pub struct Nds9 {
    unbanked_registers: [u32; 8],
    fiq_banked_registers: [u32; 10], // + 0 = non banked, + 1 = fiq banked
    full_banked_registers: [u32; 12], // same logic as above = [non, svc, abt, und, irq, fiq]
    pc: u32,
    cpsr: Cpsr, // for now is u32
    spsr: [Cpsr; 5], // [svc, abt, und, irq, fiq]
    clear_pipeline: bool,
}
impl Nds9 {
    pub fn new() -> Self {
        Self {
            unbanked_registers: [0; 8],
            fiq_banked_registers: [0; 10],
            full_banked_registers: [0; 12],
            pc: 0,
            cpsr: Cpsr::default(),
            spsr: [Cpsr::default(), Cpsr::default(), Cpsr::default(), Cpsr::default(), Cpsr::default()],
            clear_pipeline: false,
        }
    }

    pub fn get_register(&self, index: u8) -> u32 {
        match index {
            0..=7 => {
                let i = index as usize;
                return self.unbanked_registers[i];
            }
            8..=12 => {
                let i = ((index - 8) * 2) as usize;
                match self.cpsr.mode {
                    CpsrMode::Fiq => self.fiq_banked_registers[i + 1],
                    _ => self.fiq_banked_registers[i],
                }
            }
            13..=14 => {
                let i = ((index - 13) * 6) as usize;
                match self.cpsr.mode {
                    CpsrMode::Svc => self.full_banked_registers[i + 1],
                    CpsrMode::Abt => self.full_banked_registers[i + 2],
                    CpsrMode::Und => self.full_banked_registers[i + 3],
                    CpsrMode::Irq => self.full_banked_registers[i + 4],
                    CpsrMode::Fiq => self.full_banked_registers[i + 5],
                    _ => self.full_banked_registers[i],
                }
            }
            15 => return self.pc,
            _ => unreachable!(),
        }
    }
    pub fn get_register_mut(&mut self, index: u8) -> &mut u32 {
        match index {
            0..=7 => {
                let i = index as usize;
                return &mut self.unbanked_registers[i];
            }
            8..=12 => {
                let i = ((index - 8) * 2) as usize;
                match self.cpsr.mode {
                    CpsrMode::Fiq => &mut self.fiq_banked_registers[i + 1],
                    _ => &mut self.fiq_banked_registers[i],
                }
            }
            13..=14 => {
                let i = ((index - 13) * 6) as usize;
                match self.cpsr.mode {
                    CpsrMode::Svc => &mut self.full_banked_registers[i + 1],
                    CpsrMode::Abt => &mut self.full_banked_registers[i + 2],
                    CpsrMode::Und => &mut self.full_banked_registers[i + 3],
                    CpsrMode::Irq => &mut self.full_banked_registers[i + 4],
                    CpsrMode::Fiq => &mut self.full_banked_registers[i + 5],
                    _ => &mut self.full_banked_registers[i],
                }
            }
            15 => return &mut self.pc,
            _ => unreachable!(),
        }
    }
    pub fn get_register_mut_mode(&mut self, index: u8, mode: CpsrMode) -> &mut u32 {
        match index {
            0..=7 => {
                let i = index as usize;
                return &mut self.unbanked_registers[i];
            }
            8..=12 => {
                let i = ((index - 8) * 2) as usize;
                match mode {
                    CpsrMode::Fiq => &mut self.fiq_banked_registers[i + 1],
                    _ => &mut self.fiq_banked_registers[i],
                }
            }
            13..=14 => {
                let i = ((index - 13) * 6) as usize;
                match mode {
                    CpsrMode::Svc => &mut self.full_banked_registers[i + 1],
                    CpsrMode::Abt => &mut self.full_banked_registers[i + 2],
                    CpsrMode::Und => &mut self.full_banked_registers[i + 3],
                    CpsrMode::Irq => &mut self.full_banked_registers[i + 4],
                    CpsrMode::Fiq => &mut self.full_banked_registers[i + 5],
                    _ => &mut self.full_banked_registers[i],
                }
            }
            15 => return &mut self.pc,
            _ => unreachable!(),
        }
    }
    pub fn get_register_mode(&mut self, index: u8, mode: CpsrMode) -> u32 {
        let saved_mode = self.cpsr.mode;
        self.cpsr.mode = mode;
        let r = self.get_register(index);
        self.cpsr.mode = saved_mode;
        return r;
    }
    pub fn write_to_spsr(&mut self, new: Cpsr, mode: CpsrMode) {
        let spsr = match mode {
            CpsrMode::Svc => &mut self.spsr[0],
            CpsrMode::Abt => &mut self.spsr[1],
            CpsrMode::Und => &mut self.spsr[2],
            CpsrMode::Irq => &mut self.spsr[3],
            CpsrMode::Fiq => &mut self.spsr[4],
            _ => panic!("wrong cpsrMode provided"),
        };

        *spsr = new;
    }
    pub fn write_cpsr_from_spsr(&mut self, mode: CpsrMode) {
        let spsr = match mode {
            CpsrMode::Svc => self.spsr[0],
            CpsrMode::Abt => self.spsr[1],
            CpsrMode::Und => self.spsr[2],
            CpsrMode::Irq => self.spsr[3],
            CpsrMode::Fiq => self.spsr[4],
            _ => panic!("wrong cpsrMode provided"),
        };

        self.cpsr = spsr;
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Cpsr {
    n: bool,
    z: bool,
    c: bool,
    v: bool,
    q: bool,
    i: bool,
    f: bool,
    t: bool,
    mode: CpsrMode,
}
#[derive(Debug, Default, Clone, Copy)]
pub enum CpsrMode {
    #[default]
    Usr = 0b10000,
    Fiq = 0b10001,
    Irq = 0b10010,
    Svc = 0b10011,
    Abt = 0b10111,
    Und = 0b11011,
    Sys = 0b11111,
}
fn check_condition_code(cpsr: &Cpsr, code: u8) -> bool {
    match code {
        0x0 => cpsr.z,
        0x1 => !cpsr.z,
        0x2 => cpsr.c,
        0x3 => !cpsr.c,
        0x4 => cpsr.n,
        0x5 => !cpsr.n,
        0x6 => cpsr.v,
        0x7 => !cpsr.v,
        0x8 => cpsr.c | !cpsr.z,
        0x9 => !cpsr.c | cpsr.z,
        0xa => cpsr.n == cpsr.v,
        0xb => cpsr.n != cpsr.v,
        0xc => !cpsr.z && cpsr.n == cpsr.v,
        0xd => cpsr.z | cpsr.n != cpsr.v,
        0xe => true,
        0xf => false,
        _ => unreachable!(),
    }
}

/// data processing instructions in ARM require this
/// for getting a second operand. Its just so much cleaner to
/// have in a seperate function
pub fn get_second_operand(i: bool, opcode: u32, cpu: &mut Nds9) -> u32 {
    if i == true {
        let nn = opcode & 0xFF;
        let is = (opcode >> 8 & 0xF) << 1;

        return nn.rotate_right(is);
    }

    // we need to get the register
    let bit4 = opcode >> 4 & 1 == 1;
    
    let is;
    match bit4 {
        true => is = (opcode >> 7) & 0x1F,
        false => {
            let rs_i = (opcode >> 8) & 0xF;
            let rd = cpu.get_register(rs_i as u8);
            is = rd & 0xFF;
        }
    }


    let shift_type = opcode >> 5 & 0x3;
    let rm_i = opcode & 0xF;
    let rm = cpu.get_register(rm_i as u8);

    if is == 0 && bit4 == true {
        // special case for all the shifts
        match shift_type {
            0x0 => return rm,
            0x1 => {
                cpu.cpsr.c = (rm >> 31) == 1;
                return 0;
            }
            0x2 => {
                if rm >> 31 == 1 {
                    cpu.cpsr.c = true;
                    return std::u32::MAX;
                }
                cpu.cpsr.c = false;
                return 0;
            }
            0x3 => {
                let old_c = cpu.cpsr.c;
                cpu.cpsr.c = rm & 1 == 1;

                if old_c {
                    return 0x80000000 | (rm >> 1);
                }
                return rm >> 1;
            }
            _ => unreachable!(),
        }
    }

    match shift_type {
        0x0 => return rm << is,
        0x1 => return rm >> is,
        0x2 => {
            let signed_rm = rm as i32;
            let shift_rm = rm >> is;
            return rm as u32;
        }
        0x3 => return rm.rotate_right(is),
        _ => unreachable!(),
    }
}