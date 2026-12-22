mod opcodes;

use crate::bus::Bus;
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

fn turn_bit(x: &mut u8, pos: u8, on: bool) {
    if on {
        *x |= 1 << pos;
    } else {
        *x &= !(1 << pos)
    }
}

fn lda(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    cpu.a_register = cpu.mem_read_u8(address);
    turn_bit(&mut cpu.status_register, 1, cpu.a_register == 0);
    turn_bit(&mut cpu.status_register, 7, (cpu.a_register & (1 << 7)) > 0);
}

fn ldx(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    cpu.x_register = cpu.mem_read_u8(address);
    turn_bit(&mut cpu.status_register, 1, cpu.x_register == 0);
    turn_bit(&mut cpu.status_register, 7, (cpu.x_register & (1 << 7)) > 0);
}

fn lsr(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    let mut value = cpu.mem_read_u8(address);
    turn_bit(&mut cpu.status_register, 0, (value & 1) == 1);

    value >>= 1;
    turn_bit(&mut cpu.status_register, 1, value == 0);
    turn_bit(&mut cpu.status_register, 7, false);

    cpu.mem_write_u8(address, value);
}

fn jmp(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let data_location = cpu.fetch_data(addressing_mode);
    match addressing_mode {
        AddressingMode::Absolute => cpu.program_counter = data_location.address(),
        AddressingMode::Indirect => {
            let address = data_location.address();

            cpu.program_counter = cpu.mmu.mem_read_u8(address) as u16;

            let mut low = (address & 0xFF) as u8;
            low = low.wrapping_add(1);

            let high = address & 0xFF00;
            let address = high | (low as u16);

            cpu.program_counter |= (cpu.mmu.mem_read_u8(address) as u16) << 8;
        }
        _ => panic!("Unsupported addressing mode for jmp"),
    }
}

fn bcc(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    if (cpu.status_register & 1) > 0 {
        let address = cpu.fetch_data(addressing_mode);
        let offset = cpu.mem_read_u8(address) as i8;
        if offset < 0 {
            cpu.program_counter -= offset.unsigned_abs() as u16;
        } else {
            cpu.program_counter += offset as u16;
        }
    }
}

fn nop(_cpu: &mut Cpu, _addressing_mode: &AddressingMode) {}

pub fn execute_instruction_by_opcode(cpu: &mut Cpu, opcode: u8) {
    opcodes::decode(&opcode).execute(cpu);
}
