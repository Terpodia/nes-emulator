use crate::cpu::instructions;
use crate::cpu::instructions::AddressingMode;
use crate::cpu::instructions::Instruction;
use std::collections::HashMap;
use std::sync::LazyLock;

static OPCODES_TO_INSTRUCTION: LazyLock<HashMap<u8, Instruction>> = LazyLock::new(|| {
    HashMap::from([
        (
            0xA9,
            Instruction::new(instructions::lda, AddressingMode::Inmediate),
        ),
        (
            0xA5,
            Instruction::new(instructions::lda, AddressingMode::ZeroPage),
        ),
        (
            0xB5,
            Instruction::new(instructions::lda, AddressingMode::ZeroPageX),
        ),
        (
            0xAD,
            Instruction::new(instructions::lda, AddressingMode::Absolute),
        ),
        (
            0xBD,
            Instruction::new(instructions::lda, AddressingMode::AbsoluteX),
        ),
        (
            0xB9,
            Instruction::new(instructions::lda, AddressingMode::AbsoluteY),
        ),
        (
            0xA1,
            Instruction::new(instructions::lda, AddressingMode::IndirectX),
        ),
        (
            0xB1,
            Instruction::new(instructions::lda, AddressingMode::IndirectY),
        ),
        (
            0xEA,
            Instruction::new(instructions::nop, AddressingMode::NoneAddressing),
        ),
        (
            0xA2,
            Instruction::new(instructions::ldx, AddressingMode::Inmediate),
        ),
        (
            0xA6,
            Instruction::new(instructions::ldx, AddressingMode::ZeroPage),
        ),
        (
            0xB6,
            Instruction::new(instructions::ldx, AddressingMode::ZeroPageY),
        ),
        (
            0xAE,
            Instruction::new(instructions::ldx, AddressingMode::Absolute),
        ),
        (
            0xBE,
            Instruction::new(instructions::ldx, AddressingMode::AbsoluteY),
        ),
        (
            0x4A,
            Instruction::new(instructions::lsr, AddressingMode::Accumulator),
        ),
        (
            0x46,
            Instruction::new(instructions::lsr, AddressingMode::ZeroPage),
        ),
        (
            0x56,
            Instruction::new(instructions::lsr, AddressingMode::ZeroPageX),
        ),
        (
            0x4E,
            Instruction::new(instructions::lsr, AddressingMode::Absolute),
        ),
        (
            0x5E,
            Instruction::new(instructions::lsr, AddressingMode::AbsoluteX),
        ),
        (
            0x4C,
            Instruction::new(instructions::jmp, AddressingMode::Absolute),
        ),
        (
            0x6C,
            Instruction::new(instructions::jmp, AddressingMode::Indirect),
        ),
        (
            0x90,
            Instruction::new(instructions::bcc, AddressingMode::Relative),
        ),
    ])
});

pub fn decode<'a>(opcode: &u8) -> &'a Instruction {
    match OPCODES_TO_INSTRUCTION.get(&opcode) {
        Some(instruction) => instruction,
        None => panic!("Unknown opcode: {opcode:?}"),
    }
}
