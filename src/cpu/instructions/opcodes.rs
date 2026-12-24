use crate::cpu::instructions;
use std::collections::HashMap;
use std::sync::LazyLock;

use instructions::AddressingMode;
use instructions::Instruction;
use instructions::access::*;
use instructions::arithmetic::*;
use instructions::branch::*;
use instructions::jump::*;
use instructions::other::nop;
use instructions::shift::*;
use instructions::transfer::*;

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
        (0xAA, Instruction::new(tax, AddressingMode::NoneAddressing)),
        (0xA8, Instruction::new(tay, AddressingMode::NoneAddressing)),
        (0x8A, Instruction::new(txa, AddressingMode::NoneAddressing)),
        (0x98, Instruction::new(tya, AddressingMode::NoneAddressing)),
        (0x69, Instruction::new(adc, AddressingMode::Inmediate)),
        (0x65, Instruction::new(adc, AddressingMode::ZeroPage)),
        (0x75, Instruction::new(adc, AddressingMode::ZeroPageX)),
        (0x6D, Instruction::new(adc, AddressingMode::Absolute)),
        (0x7D, Instruction::new(adc, AddressingMode::AbsoluteX)),
        (0x79, Instruction::new(adc, AddressingMode::AbsoluteY)),
        (0x61, Instruction::new(adc, AddressingMode::IndirectX)),
        (0x71, Instruction::new(adc, AddressingMode::IndirectY)),
        (0xE9, Instruction::new(sbc, AddressingMode::Inmediate)),
        (0xE5, Instruction::new(sbc, AddressingMode::ZeroPage)),
        (0xF5, Instruction::new(sbc, AddressingMode::ZeroPageX)),
        (0xED, Instruction::new(sbc, AddressingMode::Absolute)),
        (0xFD, Instruction::new(sbc, AddressingMode::AbsoluteX)),
        (0xF9, Instruction::new(sbc, AddressingMode::AbsoluteY)),
        (0xE1, Instruction::new(sbc, AddressingMode::IndirectX)),
        (0xF1, Instruction::new(sbc, AddressingMode::IndirectY)),
        (0xE6, Instruction::new(inc, AddressingMode::ZeroPage)),
        (0xF6, Instruction::new(inc, AddressingMode::ZeroPageX)),
        (0xEE, Instruction::new(inc, AddressingMode::Absolute)),
        (0xFE, Instruction::new(inc, AddressingMode::AbsoluteX)),
        (0xE8, Instruction::new(inx, AddressingMode::NoneAddressing)),
        (0xC8, Instruction::new(iny, AddressingMode::NoneAddressing)),
        (0xC6, Instruction::new(dec, AddressingMode::ZeroPage)),
        (0xD6, Instruction::new(dec, AddressingMode::ZeroPageX)),
        (0xCE, Instruction::new(dec, AddressingMode::Absolute)),
        (0xDE, Instruction::new(dec, AddressingMode::AbsoluteX)),
        (0xCA, Instruction::new(dex, AddressingMode::NoneAddressing)),
        (0x88, Instruction::new(dey, AddressingMode::NoneAddressing)),
        (0x4A, Instruction::new(lsr, AddressingMode::Accumulator)),
        (0x46, Instruction::new(lsr, AddressingMode::ZeroPage)),
        (0x56, Instruction::new(lsr, AddressingMode::ZeroPageX)),
        (0x4E, Instruction::new(lsr, AddressingMode::Absolute)),
        (0x5E, Instruction::new(lsr, AddressingMode::AbsoluteX)),
        (0x0A, Instruction::new(asl, AddressingMode::Accumulator)),
        (0x06, Instruction::new(asl, AddressingMode::ZeroPage)),
        (0x16, Instruction::new(asl, AddressingMode::ZeroPageX)),
        (0x0E, Instruction::new(asl, AddressingMode::Absolute)),
        (0x1E, Instruction::new(asl, AddressingMode::AbsoluteX)),
        (0x2A, Instruction::new(rol, AddressingMode::Accumulator)),
        (0x26, Instruction::new(rol, AddressingMode::ZeroPage)),
        (0x36, Instruction::new(rol, AddressingMode::ZeroPageX)),
        (0x2E, Instruction::new(rol, AddressingMode::Absolute)),
        (0x3E, Instruction::new(rol, AddressingMode::AbsoluteX)),
        (0x6A, Instruction::new(ror, AddressingMode::Accumulator)),
        (0x66, Instruction::new(ror, AddressingMode::ZeroPage)),
        (0x76, Instruction::new(ror, AddressingMode::ZeroPageX)),
        (0x6E, Instruction::new(ror, AddressingMode::Absolute)),
        (0x7E, Instruction::new(ror, AddressingMode::AbsoluteX)),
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
