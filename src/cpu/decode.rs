// this is seperate as it is 32-bit, others are 28-bit
const BKPT_MASK: u32 = 0b1111_1111_1111_0000_0000_0000_1111_0000;
const BKPT_VAL: u32  = 0b1110_0001_0010_0000_0000_0000_0111_0000;

const INSTRUCTION_MASKS: [u32; 18] = [
    0b1111_1011_0000_0000_0000_0000_0000, // psr imm
    0b1111_1001_0000_0000_1111_1111_0000, // psr reg
    0b1111_1111_1111_1111_1111_1101_0000, // bx
    0b1111_1111_1111_0000_1111_1111_0000, // clz
    0b1111_1001_0000_0000_1111_1111_0000, // qalu
    0b1111_1100_0000_0000_0000_1111_0000, // mul
    0b1111_1000_0000_0000_0000_1111_0000, // mul long
    0b1111_1001_0000_0000_0000_1001_0000, // mul half
    0b1111_1011_0000_0000_1111_1111_0000, // trans swp 12
    0b1110_0100_0000_0000_1111_1001_0000, // trans reg 10
    0b1110_0100_0000_0000_0000_1001_0000, // trans imm 10
    0b1110_0000_0000_0000_0000_0000_0000, // trans imm 9
    0b1110_0000_0000_0000_0000_0001_0000, // trans reg 9
    0b1110_0000_0000_0000_0000_0001_0000, // undefined
    0b1111_1110_0000_0000_0000_0000_0000, // corr
    0b1110_0000_0000_0000_0000_0000_0000, // codata trans
    0b1111_0000_0000_0000_0000_0001_0000, // codata op
    0b1111_0000_0000_0000_0000_0001_0000, // coreg trans
];

const INSTRUCTION_VALS: [u32; 18] = [
    0b0011_0010_0000_0000_0000_0000_0000, // psr imm
    0b0001_0000_0000_0000_0000_0000_0000, // psr reg
    0b0001_0010_1111_1111_1111_0001_0000, // bx
    0b0001_0110_1111_0000_1111_0001_0000, // clz
    0b0001_0000_0000_0000_0000_0101_0000, // qalu
    0b0000_0000_0000_0000_0000_1001_0000, // mul
    0b0000_1000_0000_0000_0000_1001_0000, // mul long
    0b0001_0000_0000_0000_0000_1000_0000, // mul half
    0b0001_0000_0000_0000_0000_1001_0000, // trans swp 12
    0b0000_0000_0000_0000_0000_1001_0000, // trans reg 10
    0b0000_0100_0000_0000_0000_1001_0000, // trans imm 10
    0b0100_0000_0000_0000_0000_0000_0000, // trans imm 9
    0b0110_0000_0000_0000_0000_0000_0000, // trans reg 9
    0b0110_0000_0000_0000_0000_0001_0000, // undefined
    0b1100_0100_0000_0000_0000_0000_0000, // corr
    0b1100_0000_0000_0000_0000_0000_0000, // codata trans
    0b1110_0000_0000_0000_0000_0000_0000, // codata op
    0b1110_0000_0000_0000_0000_0001_0000, // coreg trans
];
#[derive(Debug, PartialEq)]
pub enum ArmInstruction {
    DataProc,
    PsrImm,
    PsrReg,
    Bx,
    Clz,
    Bkpt,
    Qalu,
    Mul,
    MulLong,
    MulHalf,
    TransSwp12,
    TransReg10,
    TransImm10,
    TransImm9,
    TransReg9,
    Undefined,
    BlockTrans,
    Branch,
    CodataTrans,
    CoRR,
    CodataOp,
    CoRegTrans,
    Swi
}


// first we are just gonna get it to return nothing
pub fn decode_arm(conditioned_opcode: u32) -> ArmInstruction {
    use ArmInstruction as A;
    // the only one where the condition matters
    if conditioned_opcode & BKPT_MASK == BKPT_VAL {
        return A::Bkpt// BKPT
    }

    let opcode = conditioned_opcode & 0x0fffffff;

    let mut i = 0;
    while i < INSTRUCTION_MASKS.len() {
        // matches the instruction
        if INSTRUCTION_MASKS[i] & opcode == INSTRUCTION_VALS[i] {
            break;
        }
        i += 1;
    }        
    
    match i {
        0 => return A::PsrImm,
        1 => return A::PsrReg,
        2 => return A::Bx,
        3 => return A::Clz,
        4 => return A::Qalu,
        5 => return A::Mul,
        6 => return A::MulLong,
        7 => return A::MulHalf,
        8 => return A::TransSwp12,
        9 => return A::TransReg10,
        10 => return A::TransImm10,
        11 => return A::TransImm9,
        12 => return A::TransReg9,
        13 => return A::Undefined,
        14 => return A::CoRR,
        15 => return A::CodataTrans,
        16 => return A::CodataOp,
        17 => return A::CoRegTrans,
        _ => {}
    }

    // manually handle the last few
    let id = (opcode >> 25) & 0b111;
    match id {
        0b000 => return A::DataProc, // data proc
        0b100 => return A::BlockTrans, // block trans
        0b101 => return A::Branch, // branch
        0b111 => return A::Swi, // swi
        _ => {},
    }
    return A::Undefined;
}

#[derive(Debug, PartialEq)]
pub enum ThumbInstruction {
    Shifted,
    AddSub,
    Imm,
    AluOp,
    HiReg,
    LdrPc,
    LdrStr,
    LdrStrSignExt,
    LdrStrH,
    LdrStrB,
    LdrStrSp,
    AddPcSp,
    AddSp,
    PushPop,
    Bkpt,
    StmLdm,
    BCond,
    Undef,
    Swi,
    Branch,
    BlxArm9,
    Bl
}

pub fn decode_thumb(opcode: u16) -> ThumbInstruction {
    use ThumbInstruction as T;
    let mut id = opcode >> 8;

    match id {
        0b10110000 => return T::AddSp,
        0b10111110 => return T::Bkpt,
        0b11011110 => return T::Undef,
        0b11011111 => return T::Swi,
        _ => {}
    }

    id >>= 2;
    match id {
        0b010000 => return T::AluOp,
        0b010001 => return T::HiReg,
        _ => {}
    }

    id >>= 1;
    match id {
        0b00011 => return T::AddSub,
        0b01001 => return T::LdrPc,
        0b11100 => return T::Branch,
        0b11101 => {
            match opcode & 1 == 1 {
                true => return T::Undef,
                false => return T::BlxArm9,
            }
        }
        _ => {}
    }

    id >>= 1;
    match id {
        0b0101 => {
            match (opcode >> 9) & 1 == 1 {
                true => return T::LdrStrSignExt,
                false => return T::LdrStr,
            }
        }
        0b1000 => return T::LdrStrH,
        0b1001 => return T::LdrStrSp,
        0b1010 => return T::AddPcSp,
        0b1011 => return T::PushPop,
        0b1100 => return T::StmLdm,
        0b1101 => return T::BCond,
        0b1111 => return T::Bl,
        _ => {}
    }

    id >>= 1;
    match id {
        0b000 => return T::Shifted,
        0b001 => return T::Imm,
        0b011 => return T::LdrStrB,
        _ => unreachable!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arm() {
        use ArmInstruction as A;
        assert_eq!(decode_arm(0x00000000), A::DataProc);
        assert_eq!(decode_arm(0x00000010), A::DataProc);
        assert_eq!(decode_arm(0x03200000), A::PsrImm);
        assert_eq!(decode_arm(0x01000000), A::PsrReg);
        assert_eq!(decode_arm(0x012FFF10), A::Bx);
        assert_eq!(decode_arm(0xE1200070), A::Bkpt);
        assert_eq!(decode_arm(0x016F0F10), A::Clz);
        assert_eq!(decode_arm(0x01000050), A::Qalu);
        assert_eq!(decode_arm(0x00000090), A::Mul);
        assert_eq!(decode_arm(0x00800090), A::MulLong);
        assert_eq!(decode_arm(0x01000080), A::MulHalf);
        assert_eq!(decode_arm(0x01000090), A::TransSwp12);
        assert_eq!(decode_arm(0x000000F0), A::TransReg10);
        assert_eq!(decode_arm(0x00400090), A::TransImm10);
        assert_eq!(decode_arm(0x04000000), A::TransImm9);
        assert_eq!(decode_arm(0x06000000), A::TransReg9);
        assert_eq!(decode_arm(0x06000010), A::Undefined);
        assert_eq!(decode_arm(0x08000000), A::BlockTrans);
        assert_eq!(decode_arm(0x0A000000), A::Branch);
        assert_eq!(decode_arm(0x0C000000), A::CodataTrans);
        assert_eq!(decode_arm(0x0C400000), A::CoRR);
        assert_eq!(decode_arm(0x0E000000), A::CodataOp);
        assert_eq!(decode_arm(0x0E000010), A::CoRegTrans);
        assert_eq!(decode_arm(0x0F000000), A::Swi);
    }

    #[test]
    fn test_thumb() {
        use ThumbInstruction as T;
        assert_eq!(decode_thumb(0x0000), T::Shifted);
        assert_eq!(decode_thumb(0x1800), T::AddSub);
        assert_eq!(decode_thumb(0x2000), T::Imm);
        assert_eq!(decode_thumb(0x4000), T::AluOp);
        assert_eq!(decode_thumb(0x4800), T::LdrPc);
        assert_eq!(decode_thumb(0x5000), T::LdrStr);
        assert_eq!(decode_thumb(0x5200), T::LdrStrSignExt);
        assert_eq!(decode_thumb(0x6000), T::LdrStrB);
        assert_eq!(decode_thumb(0x8000), T::LdrStrH);
        assert_eq!(decode_thumb(0x9000), T::LdrStrSp);
        assert_eq!(decode_thumb(0xA000), T::AddPcSp);
        assert_eq!(decode_thumb(0xB000), T::AddSp);
        assert_eq!(decode_thumb(0xB400), T::PushPop);
        assert_eq!(decode_thumb(0xBE00), T::Bkpt);
        assert_eq!(decode_thumb(0xC000), T::StmLdm);
        assert_eq!(decode_thumb(0xD000), T::BCond);
        assert_eq!(decode_thumb(0xDE00), T::Undef);
        assert_eq!(decode_thumb(0xDF00), T::Swi);
        assert_eq!(decode_thumb(0xE000), T::Branch);
        assert_eq!(decode_thumb(0xE800), T::BlxArm9);
        assert_eq!(decode_thumb(0xE801), T::Undef);
        assert_eq!(decode_thumb(0xF000), T::Bl);
    }
}