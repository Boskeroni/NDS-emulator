use crate::cpu::*;
use crate::cpu::common::*;
use crate::cpu::decode::ThumbInstruction;
use crate::memory::Memory;

pub fn execute_thumb(
    opcode: u16,
    instruction: ThumbInstruction,
    cpu: &mut Nds9,
    mem: &mut Memory,
) {
    use ThumbInstruction as T;
    match instruction {
        T::Shifted => shift_instruction(opcode, cpu),
        T::AddSub => add_sub_instruction(opcode, cpu),
        T::Imm => imm_instruction(opcode, cpu),
        T::AluOp => alu_op_instruction(opcode, cpu),
        T::HiReg => hi_reg_instruction(opcode, cpu),
        T::LdrPc => load_pc_relative(opcode, cpu, mem),
        T::LdrStr => load_store_reg_offset(opcode, cpu, mem),
        T::LdrStrSignExt => load_store_sign_ext(opcode, cpu, mem),
        T::LdrStrB => load_store_imm_offset(opcode, cpu, mem),
        T::LdrStrH => load_store_halfword(opcode, cpu, mem),
        T::LdrStrSp => load_store_sp(opcode, cpu, mem),
        T::AddPcSp => rel_address(opcode, cpu),
        T::AddSp => offset_sp(opcode, cpu),
        T::PushPop => push_pop(opcode, cpu, mem),
        T::StmLdm => ldm_stm(opcode, cpu, mem),
        T::BCond => cond_jump(opcode, cpu),
        T::Branch => branch(opcode, cpu),
        T::BlxArm9 | T::Bl => long_branch(opcode, cpu),
        T::Swi => common::swi_inst(cpu),
        T::Bkpt => common::bkpt_inst(cpu),
        T::Undef => panic!("didn't expect this instruction to exist: UNDEFINED"),
    }
}

fn hi_reg_instruction(opcode: u16, cpu: &mut Nds9) {
    let op = (opcode >> 8) & 0b11;
    let msbd = (opcode >> 7) & 1 == 1;
    let msbs = (opcode >> 6) & 1 == 1;
    let rd_index = (opcode >> 3) & 0x7 + if msbd { 8 } else { 0 };
    let rs_index = opcode & 0x7 + if msbs { 8 } else { 0 };

    let rs = cpu.get_register(rs_index as u8);
    let rd = cpu.get_register(rd_index as u8);
    if op == 1 {
        let (res, n, z, c, v) = add_with_carry(rd, !rs, true);
        cpu.cpsr.n = n;
        cpu.cpsr.z = z;
        cpu.cpsr.c = c;
        cpu.cpsr.v = v;

        let rd = cpu.get_register_mut(rd_index as u8);
        *rd = res;
        return;
    }

    let res = match op {
        0b00 => rd.wrapping_add(rs),
        0b10 => rs, // TODO: check out what r8=r8 means
        0b11 => {
            cpu.cpsr.t = (rs & 1) == 1;

            let new_pc = match cpu.cpsr.t {
                true => rs & !0b1,
                false => (rs + 4) & !0b11, // TODO: check if this is correct    
            };
            let r15 = cpu.get_register_mut(15);
            *r15 = new_pc; 
            cpu.clear_pipeline = true;

            if msbd {
                let pc = cpu.get_register(15) + 3;
                let lr = cpu.get_register_mut(14);
                *lr = pc;
            }

            return;
        }
        _ => unreachable!(),
    };

    let rd = cpu.get_register_mut(rd_index as u8);
    *rd = res;
}
fn alu_op_instruction(opcode: u16, cpu: &mut Nds9) {
    let op = (opcode >> 6) & 0xF;
    let rs_index = (opcode >> 3) & 0x7;
    let rd_index = opcode & 0x7;

    let rs = cpu.get_register(rs_index as u8);
    let rd = cpu.get_register(rd_index as u8);
    if [0x5, 0x6, 0x9, 0xa, 0xb].contains(&op) {
        let (res, n, z, c, v) = match op {
            0x5 => add_with_carry(rd, rs, cpu.cpsr.c), // adc
            0x6 => add_with_carry(rd, !rs, cpu.cpsr.c), // sbc
            0x9 => add_with_carry(0, !rs, true), // neg
            0xa => add_with_carry(rd, !rs, cpu.cpsr.c), // cmp
            0xb => add_with_carry(rs, rs, false), // cmn
            _ => unreachable!(),
        };

        cpu.cpsr.n = n;
        cpu.cpsr.z = z;
        cpu.cpsr.c = c;
        cpu.cpsr.v = v;

        if op == 0xa || op == 0xb {
            return;
        }

        let rd = cpu.get_register_mut(rd_index as u8);
        *rd = res;
        return;
    }

    if [0x0, 0x1, 0x8, 0xc, 0xe, 0xf].contains(&op) {
        let res = match op {
            0x0 => rd & rs,
            0x1 => rd ^ rs,
            0x8 => rd & rs,
            0xc => rd | rs,
            0xd => rd * rs,
            0xe => rd & !rs,
            0xf => !rs,
            _ => unreachable!(),
        };

        cpu.cpsr.n = (res >> 31) & 1 == 1;
        cpu.cpsr.z = res == 0;

        if op == 0x8 {
            return;
        }
        let rd = cpu.get_register_mut(rd_index as u8);
        *rd = res;

        return;
    }

    let (res, c) = match op {
        0x2 => rd.overflowing_shl(rs & 0xff),
        0x3 => rd.overflowing_shr(rs & 0xff),
        0x4 => arr_shift_right(rd, rs),
        0x7 => {
            let t = rd.rotate_right(rs & 0xff);
            (t, (t >> 31) & 1 == 1)
        }
        _ => unreachable!(),
    };

    cpu.cpsr.n = (res >> 31) & 1 == 1;
    cpu.cpsr.z = res == 0;
    cpu.cpsr.c = c;

    let rd = cpu.get_register_mut(rd_index as u8);
    *rd = res;
}
fn imm_instruction(opcode: u16, cpu: &mut Nds9) {
    let op = (opcode >> 11) & 0x3;
    let rd_index = (opcode >> 8) & 0x7;
    let nn = opcode as u32 & 0xFF;

    let rd = cpu.get_register(rd_index as u8);
    let (res, n, z, c, v) = match op {
        0b00 => add_with_carry(rd, 0, false), // mov
        0b01|0b11 => add_with_carry(rd, !nn, true), // sub/cmp
        0b10 => add_with_carry(rd, nn, false), // add
        _ => unreachable!()
    };

    cpu.cpsr.n = n;
    cpu.cpsr.z = z;
    cpu.cpsr.c = c;
    cpu.cpsr.v = v;

    if op != 0b01 {
        let rd = cpu.get_register_mut(rd_index as u8);
        *rd = res;
    }
}
fn add_sub_instruction(opcode: u16, cpu: &mut Nds9) {
    let op = (opcode >> 9) & 1 == 1;
    let imm = (opcode >> 10) & 1 == 1;
    let offset = (opcode as u32 >> 6) & 0x7;
    let rs_index = (opcode >> 3) & 0x7;
    let rd_index = opcode & 0x7;
    
    let val = match imm {
        true => offset,
        false => cpu.get_register(offset as u8)
    };

    let rs = cpu.get_register(rs_index as u8);
    let (res, n, z, c, v) = match op {
        false => add_with_carry(rs, val, false),
        true => add_with_carry(rs, !val, true),
    };

    cpu.cpsr.n = n;
    cpu.cpsr.z = z;
    cpu.cpsr.c = c;
    cpu.cpsr.v = v;

    let rd = cpu.get_register_mut(rd_index as u8);
    *rd = res;
}
fn shift_instruction(opcode: u16, cpu: &mut Nds9) {
    let shift_type = (opcode >> 11) & 0x3;
    let mut offset = (opcode as u32 >> 6) & 0x1F;
    let rs_index = (opcode >> 3) & 0x7;
    let rd_index = opcode & 0x7;

    if offset == 0 {
        if shift_type == 0 {
            // nothing happens (chud)
            return;
        }

        offset = 32;
    }

    let rs = cpu.get_register(rs_index as u8);
    let (result, c_flag) = match shift_type {
        0 => (rs.unbounded_shl(offset), (rs >> 32-offset) & 1 == 1),
        1 => (rs.unbounded_shr(offset), (rs >> offset+1) & 1 == 1),
        2 => {
            let mut temp = rs.unbounded_shr(offset);

            let top = (rs >> 31) == 1;
            if top {
                let mask = std::u32::MAX >> offset;
                let invert = !mask;
                temp |= invert
            }
            (temp, (rs >> offset+1) & 1 == 1)
        }
        _ => unreachable!(),
    };

    cpu.cpsr.n = (result >> 31) == 1;
    cpu.cpsr.z = result == 0;
    cpu.cpsr.c = c_flag;

    let rd = cpu.get_register_mut(rd_index as u8);
    *rd = result;
}

fn load_pc_relative(opcode: u16, cpu: &mut Nds9, mem: &mut Memory) {
    let rd_index = (opcode >> 8) * 0x7;
    let offset = (opcode as u32 & 0xFF) << 2;

    let r15 = cpu.get_register(15) & !2;
    let address = r15.wrapping_add(offset);
    let data = mem.read_u32(address);

    let rd = cpu.get_register_mut(rd_index as u8);
    *rd = data;
}
fn load_store_reg_offset(opcode: u16, cpu: &mut Nds9, mem: &mut Memory) {
    let (op, size) = ((opcode >> 10) & 1 == 1, (opcode >> 9) & 1 == 1);
    let ro_index = (opcode >> 6) & 0x7;
    let rb_index = (opcode >> 3) & 0x7;
    let rd_index = opcode & 0x7;

    let address = {
        let ro = cpu.get_register(ro_index as u8);
        let rb = cpu.get_register(rb_index as u8);
        rb.wrapping_add(ro)
    };

    match op {
        false => {
            let rd = cpu.get_register(rd_index as u8);
            match size {
                false => mem.write_u32(address, rd),// word
                true => mem.write_u8(address, rd as u8),// byte
            }
        }
        true => {
            let rd = cpu.get_register_mut(rd_index as u8);
            match size {
                false => {
                    let data = mem.read_u32(address);
                    *rd = data;
                }
                true => {
                    let data = mem.read_u8(address) as u32;
                    *rd &= !0xFF;
                    *rd |= data;
                }
            }
        }
    }
}
fn load_store_sign_ext(opcode: u16, cpu: &mut Nds9, mem: &mut Memory) {
    let op = (opcode >> 10) & 0b11;
    let ro_index = (opcode >> 6) & 0x7;
    let rb_index = (opcode >> 3) & 0x7;
    let rd_index = opcode & 0x7;

    let address = {
        let ro = cpu.get_register(ro_index as u8);
        let rb = cpu.get_register(rb_index as u8);
        ro.wrapping_add(rb)
    };

    match op {
        0 => {
            // strh
            let rd = cpu.get_register(rd_index as u8) as u16;
            mem.write_u16(address, rd);
        }
        1 => {
            let data = mem.read_u8(address);
            let sign_extended = sign_extend(data as u32, 7);
            let rd = cpu.get_register_mut(rd_index as u8);
            *rd = sign_extended;
        }
        2 => {
            let rd = cpu.get_register_mut(rd_index as u8);
            let data = mem.read_u16(address) as u32;
            *rd = data;
        }
        3 => {
            let rd = cpu.get_register_mut(rd_index as u8);
            let data = sign_extend(mem.read_u16(address) as u32, 15);
            *rd = data;
        }
        _ => unreachable!(),
    }
}
fn load_store_imm_offset(opcode: u16, cpu: &mut Nds9, mem: &mut Memory) {
    let op = (opcode >> 11) & 0x3;
    let nn = (opcode as u32 >> 6) & 0x5;
    let rb_index = (opcode >> 3) & 0x7;
    let rd_index = opcode & 0x7;

    let rb = cpu.get_register(rb_index as u8);
    match op {
        0 => {
            let address = rb + (nn << 2);
            let rd = cpu.get_register(rd_index as u8);
            mem.write_u32(address, rd);
        }
        1 => {
            let address = rb + (nn << 2);
            let rd = cpu.get_register_mut(rd_index as u8);
            *rd = mem.read_u32(address);
        }
        2 => {
            let address = rb + nn;
            let rd = cpu.get_register(rd_index as u8);
            mem.write_u8(address, rd as u8);
        }
        3 => {
            let address = rb + (nn << 2);
            let rd = cpu.get_register_mut(rd_index as u8);
            *rd = mem.read_u8(address) as u32;
        }
        _ => unreachable!(),
    }
}
fn load_store_halfword(opcode: u16, cpu: &mut Nds9, mem: &mut Memory) {
    let op = (opcode >> 11) & 1 == 1;
    let nn = ((opcode as u32 >> 6) & 0x5) << 1;
    let rb_index = (opcode >> 3) & 0x7;
    let rd_index = opcode & 0x7;

    let address = {
        let rb = cpu.get_register(rb_index as u8);
        rb + nn
    };
    match op {
        false => {
            let rd = cpu.get_register(rd_index as u8);
            mem.write_u16(address, rd as u16);
        }
        true => {
            let rd = cpu.get_register_mut(rd_index as u8);
            let data = mem.read_u16(address);
            *rd = data as u32;
        }
    }
}
fn load_store_sp(opcode: u16, cpu: &mut Nds9, mem: &mut Memory) {
    let op = (opcode >> 11) & 1 == 1;
    let rd_index = (opcode >> 8) & 0x7;
    
    let address = {
        let nn = (opcode as u32 & 0xFF) << 2;
        let sp = cpu.get_register(13);
        nn + sp
    };
    match op {
        false => {
            let rd = cpu.get_register(rd_index as u8);
            mem.write_u32(address, rd);
        }
        true => {
            let rd = cpu.get_register_mut(rd_index as u8);
            let data = mem.read_u32(address);
            *rd = data;
        }
    }
}

fn rel_address(opcode: u16, cpu: &mut Nds9) {
    let op = (opcode >> 11) & 1 == 1;
    let rd_index = (opcode >> 8) & 0x7;
    let nn = (opcode as u32 & 0xFF) << 2;

    let adress = match op {
        false => cpu.get_register(15) + nn,
        true => cpu.get_register(13) + nn,
    };

    let rd = cpu.get_register_mut(rd_index as u8);
    *rd = adress;
}
fn offset_sp(opcode: u16, cpu: &mut Nds9) {
    let op = (opcode >> 7) & 1 == 1;
    let nn = opcode & 0x7f;
    
    let sign_extended = {
        if nn >> 6 == 1 {
            (nn as u32) << 2 | 0xfffffe00
        } else {
            (nn as u32) << 2
        }
    };

    let sp = cpu.get_register(13);
    let new_sp = match op {
        true => sp.wrapping_sub(sign_extended),
        false => sp.wrapping_add(sign_extended),
    };

    let sp = cpu.get_register_mut(13);
    *sp = new_sp;
}

fn push_pop(opcode: u16, cpu: &mut Nds9, mem: &mut Memory) {
    let op = (opcode >> 11) & 1 == 1;
    let ret_bit = (opcode >> 8) & 1 == 1;
    let mut rlist = opcode & 0xFF;

    match op {
        true => { // ldmia 
            if ret_bit { rlist |= 1<<15 }
            ldm_inst(cpu, mem, rlist, 13, false, true, false, true);
        }
        false => { // stmdb
            if ret_bit { rlist |= 1<<14 }
            stm_inst(cpu, mem, rlist, 13, true, false, false, true);
        }
    }
}
fn ldm_stm(opcode: u16, cpu: &mut Nds9, mem: &mut Memory) {
    let op = (opcode >> 11) & 1 == 1;
    let rlist = opcode & 0xFF;
    let rb_i = (opcode >> 8) as u8 & 0x7;

    match op {
        true => ldm_inst(cpu, mem, rlist, rb_i, false, true, false, true),
        false => stm_inst(cpu, mem, rlist, rb_i, false, true, false, true),
    }
}

fn cond_jump(opcode: u16, cpu: &mut Nds9) {
    let cond = (opcode >> 8) & 0xF;
    if !check_condition_code(&cpu.cpsr, cond as u8) {
        return;
    }

    let byte = opcode & 0xFF;
    let offset = sign_extend(byte as u32, 7);

    let pc = cpu.get_register_mut(15);
    *pc = pc.wrapping_add(offset);
    cpu.clear_pipeline = true;
}
fn branch(opcode: u16, cpu: &mut Nds9) {
    let data = opcode & 0x7FF;
    let offset = sign_extend(data as u32, 10);

    let pc = cpu.get_register_mut(15);
    *pc = pc.wrapping_add(offset);
    cpu.clear_pipeline = true;
}
fn branch_link(opcode: u16, cpu: &mut Nds9) {

}
fn long_branch(opcode: u16, cpu: &mut Nds9) {
    // is first instruction?
    let first = opcode >> 11 & 1 == 1;
    if first  {
        let nn = opcode as u32 & 0x7FF;

        let pc = cpu.get_register(15);
        let lr = cpu.get_register_mut(14);

        *lr = pc.wrapping_add(nn << 12);
        return;
    }

    let nn = opcode as u32 & 0x7FF;
    let lr = cpu.get_register(14);
    let pc = cpu.get_register_mut(15);
    let saved_pc = *pc;

    *pc = lr.wrapping_add(nn << 1);
    cpu.clear_pipeline = true;
    
    let lr = cpu.get_register_mut(14);
    *lr = saved_pc + 2;

    if opcode >> 12 & 1 == 1 {
        cpu.cpsr.t = false;
    }
}