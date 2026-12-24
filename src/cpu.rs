mod cpu_fetch;
mod cpu_utils;
mod instructions;

use instructions::AddressingMode;
use instructions::DataMemoryLocation;

use crate::bus::Bus;
use crate::mmu::Mmu;

struct Cpu {
    a_register: u8,
    x_register: u8,
    y_register: u8,
    status_register: u8,
    program_counter: u16,
    mmu: Mmu,
}

impl Cpu {
    fn new(mmu: Mmu) -> Self {
        Cpu {
            a_register: 0,
            x_register: 0,
            y_register: 0,
            status_register: 0,
            program_counter: 0,
            mmu,
        }
    }
    fn reset(&mut self) {
        self.program_counter = self.mmu.mem_read_u16(0xFFFC);
    }
    fn run(&mut self) {
        loop {
            let opcode = self.mmu.mem_read_u8(self.program_counter);
            self.program_counter += 1;
            if opcode == 0 {
                break;
            }
            instructions::execute_instruction_by_opcode(self, opcode);
        }
    }
}

impl Bus<DataMemoryLocation> for Cpu {
    fn mem_read_u8(&self, data_location: DataMemoryLocation) -> u8 {
        match data_location {
            DataMemoryLocation::AccumulatorRegister => self.a_register,
            DataMemoryLocation::MemoryAddress(address) => self.mmu.mem_read_u8(address),
        }
    }
    fn mem_read_u16(&self, data_location: DataMemoryLocation) -> u16 {
        match data_location {
            DataMemoryLocation::AccumulatorRegister => {
                panic!("Can't read 2 bytes from accumulator register")
            }
            DataMemoryLocation::MemoryAddress(address) => self.mmu.mem_read_u16(address),
        }
    }
    fn mem_write_u8(&mut self, data_location: DataMemoryLocation, value: u8) {
        match data_location {
            DataMemoryLocation::AccumulatorRegister => {
                self.a_register = value;
            }
            DataMemoryLocation::MemoryAddress(address) => {
                self.mmu.mem_write_u8(address, value);
            }
        }
    }
    fn mem_write_u16(&mut self, data_location: DataMemoryLocation, value: u16) {
        match data_location {
            DataMemoryLocation::AccumulatorRegister => {
                panic!("Can't write 2 bytes to accumulator register");
            }
            DataMemoryLocation::MemoryAddress(address) => {
                self.mmu.mem_write_u16(address, value);
            }
        }
    }
}

mod cpu_test;
