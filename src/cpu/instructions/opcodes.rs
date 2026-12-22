use crate::cpu::instructions;
use std::collections::HashMap;
use std::sync::LazyLock;

use instructions::AddressingMode;
use instructions::Instruction;
use instructions::access::*;
use instructions::branch::*;
use instructions::jump::*;
use instructions::other::nop;
use instructions::shift::*;

static OPCODES_TO_INSTRUCTION: LazyLock<HashMap<u8, Instruction>> = LazyLock::new(|| {
    HashMap::from([
        (0xA9, Instruction::new(lda, AddressingMode::Inmediate)),
        (0xA5, Instruction::new(lda, AddressingMode::ZeroPage)),
        (0xB5, Instruction::new(lda, AddressingMode::ZeroPageX)),
        (0xAD, Instruction::new(lda, AddressingMode::Absolute)),
        (0xBD, Instruction::new(lda, AddressingMode::AbsoluteX)),
        (0xB9, Instruction::new(lda, AddressingMode::AbsoluteY)),
        (0xA1, Instruction::new(lda, AddressingMode::IndirectX)),
        (0xB1, Instruction::new(lda, AddressingMode::IndirectY)),
        (0xA2, Instruction::new(ldx, AddressingMode::Inmediate)),
        (0xA6, Instruction::new(ldx, AddressingMode::ZeroPage)),
        (0xB6, Instruction::new(ldx, AddressingMode::ZeroPageY)),
        (0xAE, Instruction::new(ldx, AddressingMode::Absolute)),
        (0xBE, Instruction::new(ldx, AddressingMode::AbsoluteY)),
        (0xA0, Instruction::new(ldy, AddressingMode::Inmediate)),
        (0xA4, Instruction::new(ldy, AddressingMode::ZeroPage)),
        (0xB4, Instruction::new(ldy, AddressingMode::ZeroPageX)),
        (0xAC, Instruction::new(ldy, AddressingMode::Absolute)),
        (0xBC, Instruction::new(ldy, AddressingMode::AbsoluteX)),
        (0x85, Instruction::new(sta, AddressingMode::ZeroPage)),
        (0x95, Instruction::new(sta, AddressingMode::ZeroPageX)),
        (0x8D, Instruction::new(sta, AddressingMode::Absolute)),
        (0x9D, Instruction::new(sta, AddressingMode::AbsoluteX)),
        (0x99, Instruction::new(sta, AddressingMode::AbsoluteY)),
        (0x81, Instruction::new(sta, AddressingMode::IndirectX)),
        (0x91, Instruction::new(sta, AddressingMode::IndirectY)),
        (0x86, Instruction::new(stx, AddressingMode::ZeroPage)),
        (0x96, Instruction::new(stx, AddressingMode::ZeroPageY)),
        (0x8E, Instruction::new(stx, AddressingMode::Absolute)),
        (0x84, Instruction::new(sty, AddressingMode::ZeroPage)),
        (0x4A, Instruction::new(lsr, AddressingMode::Accumulator)),
        (0x46, Instruction::new(lsr, AddressingMode::ZeroPage)),
        (0x56, Instruction::new(lsr, AddressingMode::ZeroPageX)),
        (0x4E, Instruction::new(lsr, AddressingMode::Absolute)),
        (0x5E, Instruction::new(lsr, AddressingMode::AbsoluteX)),
        (0x4C, Instruction::new(jmp, AddressingMode::Absolute)),
        (0x6C, Instruction::new(jmp, AddressingMode::Indirect)),
        (0x90, Instruction::new(bcc, AddressingMode::Relative)),
        (0xEA, Instruction::new(nop, AddressingMode::NoneAddressing)),
    ])
});

pub fn decode<'a>(opcode: &u8) -> &'a Instruction {
    match OPCODES_TO_INSTRUCTION.get(&opcode) {
        Some(instruction) => instruction,
        None => panic!("Unknown opcode: {opcode:?}"),
    }
}
