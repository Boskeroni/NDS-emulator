// just contains a lot of the common instructions
// found in both arm and thumb
use crate::{cpu::{CpsrMode, Nds9}, memory::Memory};

pub fn stm_inst(
    cpu: &mut Nds9, mem: &mut Memory,    
    mut rlist: u16, rd_i: u8, p: bool, u: bool, s: bool, mut w: bool,
) {
    if rlist == 0 {
        let rd = cpu.get_register_mut(rd_i);
        *rd = *rd + 0x40;
        return;
    }

    // disable writeback if rd in rlist
    // TODO: this only works for thumb opcodes?
    if rlist >> rd_i & 1 == 1 {
        w = false;
    }

    let rd = cpu.get_register(rd_i);
    let mut increment = 0;
    let mode = match s {
        true => CpsrMode::Usr,
        false => cpu.cpsr.mode,
    };

    let starting_address = match u {
        true => rd,
        false => rd - (rlist.count_ones() * 4),
    };

    while rlist != 0 {
        if p == u {
            increment += 4;
        }
        
        let next_r = rlist.trailing_zeros();
        let r = cpu.get_register_mode(next_r as u8, mode);
        mem.write_u32(starting_address + increment, r);

        if p != u {
            increment += 4;
        }
        rlist &= !(1<<next_r);
    }

    if w {
        let final_address = match u {
            true => starting_address + increment,
            false => starting_address,
        };

        let rd = cpu.get_register_mut(rd_i);
        *rd = final_address;
    }
}
pub fn ldm_inst(
    cpu: &mut Nds9, mem: &mut Memory, 
    mut rlist: u16, rd_i: u8, p: bool, u: bool, s: bool, w: bool,
) {
    // this will be the easiest point to check for r15
    if rlist >> 15 & 1 == 1 {
        cpu.clear_pipeline = true;
    }

    let rd = cpu.get_register(rd_i);
    let mut increment = 0;
    let mode = match s {
        true => CpsrMode::Usr,
        false => cpu.cpsr.mode,
    };

    let starting_address = match u {
        true => rd,
        false => rd - (rlist.count_ones() * 4),
    };

    while rlist != 0 {
        if p == u {
            increment += 4;
        }

        let next_r = rlist.trailing_zeros();
        let r = cpu.get_register_mut_mode(next_r as u8, mode);
        let data = mem.read_u32(starting_address + increment);
        *r = data;

        if p != u {
            increment += 4;
        }
        rlist &= !(1<<next_r);
    }

    if w {
        let final_address = match u {
            true => starting_address + increment,
            false => starting_address,
        };

        let rd = cpu.get_register_mut(rd_i);
        *rd = final_address;
    }
}

pub fn swi_inst(cpu: &mut Nds9) {
    // break out of THUMB
    cpu.cpsr.t = false; 

    // save LR
    let pc = cpu.get_register(15);
    let r14_svc = cpu.get_register_mut_mode(14, CpsrMode::Svc);
    *r14_svc = pc - 4;

    // save cpsr
    cpu.write_to_spsr(cpu.cpsr, super::CpsrMode::Svc);

    // change mode and irqs
    cpu.cpsr.mode = super::CpsrMode::Svc;
    cpu.cpsr.i = false;

    // jump
    let pc = cpu.get_register_mut(15);
    *pc = 0x8;
    cpu.clear_pipeline = true;
}
pub fn bkpt_inst(cpu: &mut Nds9) {
    // break out of THUMB
    cpu.cpsr.t = false; 

    // save LR
    let pc = cpu.get_register(15);
    let r14_svc = cpu.get_register_mut_mode(14, CpsrMode::Abt);
    *r14_svc = pc - 4;

    // save cpsr
    cpu.write_to_spsr(cpu.cpsr, super::CpsrMode::Abt);

    // change mode and irqs
    cpu.cpsr.mode = super::CpsrMode::Abt;
    cpu.cpsr.i = false;

    // jump
    let pc = cpu.get_register_mut(15);
    *pc = 0xC;
    cpu.clear_pipeline = true; 
}