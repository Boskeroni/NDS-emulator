use crate::cpu::*;
use crate::cpu::common;
use crate::cpu::decode::ArmInstruction;
use crate::memory::Memory;

pub fn execute_arm(inst: ArmInstruction, c_opcode: u32, cpu: &mut Nds9) {
    let cond = check_condition_code(&cpu.cpsr, (c_opcode >> 28) as u8);
    if !cond {
        return;
    }
    let opcode = c_opcode & 0x0FFFFFFF;
    use ArmInstruction as A;
    match inst {
        A::CoRegTrans => coproc_reg_trans(opcode, cpu),
        A::Branch => branch(opcode, cpu),
        A::Bx => branch_exchange(opcode, cpu),
        A::Swi => common::swi_inst(cpu),
        A::Bkpt => common::bkpt_inst(cpu),
        A::Undefined => panic!("this instruction is undefined"),
        A::DataProc => data_proc(opcode, cpu),
        A::MulHalf => multiply(opcode, cpu),
        A::MulLong => multiply(opcode, cpu),
        A::Mul => multiply(opcode, cpu),
        A::Clz => clz(opcode, cpu),
        A::Qalu => q_op(opcode, cpu),
        e => todo!("not implemented: {e:?}"),
    }
}

fn coproc_reg_trans(opcode: u32, cpu: &mut Nds9) {
    let cp_code = (opcode >> 21) & 0x7;
    let arm_op = (opcode >> 20) & 1 == 1;
    let cn = (opcode >> 16) & 0xF;
    let rd = (opcode >> 12) & 0xF;
    let pn = (opcode >> 8) & 0xF;
    let cp = (opcode >> 5) & 0x7;
    let cm = opcode & 0xF;

    todo!("no idea how to implement this yet");
}
fn branch(opcode: u32, cpu: &mut Nds9) {
    let hw_offset = (opcode >> 24) & 1;
    let nn = (opcode & 0xFFFFFF) << 2;

    let old_pc = cpu.get_register(15);
    let new_pc = old_pc + nn + hw_offset * 2;

    let pc = cpu.get_register_mut(15);
    *pc = new_pc;
    cpu.clear_pipeline = true;

    // means we swap into thumb
    if hw_offset == 1 {
        cpu.cpsr.t = true;
        let lr = cpu.get_register_mut(14);
        *lr = old_pc - 4; // should be plus 4, but we are 8 ahead anyways 
    }
}
fn branch_exchange(opcode: u32, cpu: &mut Nds9) {
    let rn = opcode as u8 & 0xF;

    let link = (opcode >> 5) & 0x1 == 1;
    let new_pc = cpu.get_register(rn);

    if link {
        let lr = cpu.get_register_mut(14);
        *lr = new_pc - 4;
    }
    let pc = cpu.get_register_mut(15);

    *pc = new_pc & !1;
    cpu.cpsr.t = new_pc & 1 == 1;
    cpu.clear_pipeline = true;
}
fn data_proc(opcode: u32, cpu: &mut Nds9) {
    let i = opcode >> 25 & 1 == 1;
    let op = opcode >> 21 & 4;
    let s = opcode >> 20 & 1 == 1;

    let rn_i = (opcode >> 16) & 0xF;
    let rn = cpu.get_register(rn_i as u8);
    let op2 = get_second_operand(i, opcode, cpu);

    let rd_i = (opcode >> 12) & 0xF;


    // all the arithmetic instructions
    if [0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0xa, 0xb].contains(&op) {
        let (res, n, z, c, v) = match op {
            0x2 => add_with_carry(rn, !op2, true), // sub
            0x3 => add_with_carry(op2, !rn, true), // rsb
            0x4 => add_with_carry(rn, op2, false), // add
            0x5 => add_with_carry(rn, op2, true), //  adc
            0x6 => add_with_carry(rn, !op2, cpu.cpsr.c), // sbc
            0x7 => add_with_carry(op, !rn, cpu.cpsr.c), // rsc
            0xA => add_with_carry(rn, !op2, true), // cmp
            0xB => add_with_carry(rn, op2, false), // cmn
            _ => unreachable!(),
        };

        if s {
            cpu.cpsr.n = n;
            cpu.cpsr.z = z;
            cpu.cpsr.c = c;
            cpu.cpsr.v = v;
        }

        if op != 0xA && op != 0xB {
            let rd = cpu.get_register_mut(rd_i as u8);
            *rd = res;
        }
    }

    // all the logical instructions
    if [0x0, 0x1, 0x8, 0x9, 0xc, 0xd, 0xe, 0xf].contains(&op) {
        let res = match op {
            0x0 => rn & op2,
            0x1 => rn ^ op2,
            0x8 => rn & op2,
            0x9 => rn ^ op2,
            0xc => rn | op2,
            0xd => op2,
            0xe => rn & !op2,
            0xf => !op2,
            _ => unreachable!(),
        };

        if s {
            cpu.cpsr.n = (res >> 31) & 1 == 1;
            cpu.cpsr.z = res == 0;
            // the c flag has already been updated
            // the v flag doesn't change
        }

        if op != 0x8 && op != 0x9 {
            let rd = cpu.get_register_mut(rd_i as u8);
            *rd = res;
        }
    }


    if rd_i == 15 && s {
        cpu.write_cpsr_from_spsr(cpu.cpsr.mode);
    }
}

fn multiply(opcode: u32, cpu: &mut Nds9) {
    let op = (opcode >> 21) & 0xF;
    let s = opcode >> 20 & 1 == 1;
    
    let rd_i = (opcode >> 16) & 0xF;
    let rn_i = (opcode >> 12) & 0xF;
    let rs_i = (opcode >> 8)  & 0xF;
    let rm_i = opcode & 0xF;

    let rn = cpu.get_register(rn_i as u8) as u64;
    let rs = cpu.get_register(rs_i as u8) as u64;
    let rm = cpu.get_register(rm_i as u8) as u64;
    let rd = cpu.get_register(rd_i as u8) as u64;
    
    match op {
        0b0000|0b0001 => { // mul + mla
            assert!(rd_i != rm_i);
            assert!(![rd_i, rn_i, rs_i, rm_i].contains(&15));

            let mut res = rm * rs;
            
            let acc_bit = (opcode >> 21) & 1 == 1;
            if acc_bit {
                res += rn;
            }

            let short_res = res as u32;
            let rd = cpu.get_register_mut(rd_i as u8);
            *rd = short_res;

            if s {
                cpu.cpsr.z = short_res == 0;
                cpu.cpsr.n = (short_res >> 31) == 1;
            }
        } 
        0b0100..=0b0111 => { // umull + umlal + smull + smlal
            let sign_bit = (opcode >> 22) & 1 == 1;
            let (op1, op2) = match sign_bit {
                true => (sign_extend(rm, 31), sign_extend(rn, 31)),
                false => (rm, rn),
            };
            
            let mut res = op1 * op2;
            let acc_bit = (opcode >> 21) & 1 == 1;
            if acc_bit {
                res += (rd ) << 32 + rn ;
            }

            let lower = res as u32;
            let upper = (res >> 32) as u32;

            let rd = cpu.get_register_mut(rd_i as u8);
            *rd = upper;
            let rn = cpu.get_register_mut(rn_i as u8);
            *rn = lower;

            if s {
                cpu.cpsr.z = res == 0;
                cpu.cpsr.n = (res >> 63) == 1;
            }
        } 
        0b1001 => { // smlawy + smulwy
            let rs_t = (opcode >> 6) & 1 == 1;
            let acc_bit = (opcode >> 5) & 1 == 1;

            let op2 = match rs_t {
                true => (rs >> 16) ,
                false => (rs & 0xFFFF) ,
            };

            let mut res = (rm  * op2) / 0x10000;
            if acc_bit {
                res += rn ;
            }

            let short_res = res as u32;
            let rd = cpu.get_register_mut(rd_i as u8);
            *rd = short_res;

            // says the q flag doesn't get changed?
        }
        0b1000..=0b1011 => { // smlaxy  + smlalxy + smulxy
            let rs_t = (opcode >> 6) & 1 == 1;
            let rm_t = (opcode >> 5) & 1 == 1;

            let op1 = match rs_t {
                true => (rs >> 16) ,
                false => (rs & 0xFFFF) ,
            };
            let op2 = match rm_t {
                true => (rm >> 16) ,
                false => (rm & 0xFFFF) ,
            };

            let res = match opcode {
                0b1000 => op1 * op2 + rn ,
                0b1010 => (rd << 32 + rn) + op1 * op2,
                0b1011 => op1 * op2,
                _ => unreachable!(),
            };

            if opcode != 0b1010 {
                let rd = cpu.get_register_mut(rd_i as u8);
                *rd = res as u32;
            } else {
                let upper = (res >> 32) as u32;
                let lower = res as u32;

                let rd = cpu.get_register_mut(rd_i as u8);
                *rd = upper;
                let rn = cpu.get_register_mut(rn_i as u8);
                *rn = lower;
            }

            cpu.cpsr.q = true;
        }
        _ => unreachable!(),
    }
}
fn clz(opcode: u32, cpu: &mut Nds9) {
    let rd_i = (opcode >> 12) & 0xF;
    let rm_i = opcode & 0xF;

    let rm = cpu.get_register(rm_i as u8);
    let clz = rm.leading_zeros();

    let rd = cpu.get_register_mut(rd_i as u8);
    *rd = clz;
}
fn q_op(opcode: u32, cpu: &mut Nds9) {
    let op = opcode >> 21 & 1 == 1;
    let size = opcode >> 22 & 1 == 1;

    let rn_i = opcode >> 16 & 0xF;
    let rd_i = opcode >> 12 & 0xF;
    let rm_i = opcode & 0xF;

    let rn = cpu.get_register(rn_i as u8);
    let rm = cpu.get_register(rm_i as u8);

    let (op2, overflow_op2) = match size {
        true => rn.overflowing_mul(2),
        false => (rn, false),
    };

    let (res, overflow_res) = match op {
        true => rm.overflowing_sub(op2),
        false => rm.overflowing_add(op2),
    };

    let rd = cpu.get_register_mut(rd_i as u8);
    *rd = res;

    cpu.cpsr.q |= overflow_op2 | overflow_res;
}