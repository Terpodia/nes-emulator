mod access;
mod arithmetic;
mod bitwise;
mod branch;
mod compare;
mod jump;
mod opcodes;
mod other;
mod shift;
mod transfer;

use crate::cpu::Cpu;

pub enum AddressingMode {
    Accumulator,
    Inmediate,
    ZeroPage,
    ZeroPageX,
    ZeroPageY,
    Absolute,
    AbsoluteX,
    AbsoluteY,
    Relative,
    Indirect,
    IndirectX,
    IndirectY,
    NoneAddressing,
}

#[derive(Clone, Copy)]
pub enum DataMemoryLocation {
    AccumulatorRegister,
    MemoryAddress(u16),
}

impl DataMemoryLocation {
    fn address(&self) -> u16 {
        match self {
            Self::AccumulatorRegister => {
                panic!("the accumulator register doesn't have memory address")
            }
            Self::MemoryAddress(address) => *address,
        }
    }
}

struct Instruction {
    handler: fn(&mut Cpu, &AddressingMode),
    addressing_mode: AddressingMode,
}

impl Instruction {
    fn new(handler: fn(&mut Cpu, &AddressingMode), addressing_mode: AddressingMode) -> Self {
        Instruction {
            handler,
            addressing_mode,
        }
    }
    fn execute(&self, cpu: &mut Cpu) {
        (self.handler)(cpu, &self.addressing_mode);
    }
}

pub fn execute_instruction_by_opcode(cpu: &mut Cpu, opcode: u8) {
    opcodes::decode(&opcode).execute(cpu);
}
