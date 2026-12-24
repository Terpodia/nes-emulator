use crate::bus::Bus;
use crate::cpu::AddressingMode;
use crate::cpu::Cpu;
use crate::cpu::DataMemoryLocation;

impl Cpu {
    pub fn fetch_data(&mut self, addressing_mode: &AddressingMode) -> DataMemoryLocation {
        let mmu = &self.mmu;
        match addressing_mode {
            AddressingMode::Accumulator => DataMemoryLocation::AccumulatorRegister,
            AddressingMode::Inmediate => {
                let address = self.program_counter;
                self.program_counter += 1;
                DataMemoryLocation::MemoryAddress(address)
            }
            AddressingMode::Relative => {
                let address = self.program_counter;
                self.program_counter += 1;
                DataMemoryLocation::MemoryAddress(address)
            }
            AddressingMode::ZeroPage => {
                let address = mmu.mem_read_u8(self.program_counter);
                self.program_counter += 1;
                DataMemoryLocation::MemoryAddress(address as u16)
            }
            AddressingMode::ZeroPageX => {
                let mut address = mmu.mem_read_u8(self.program_counter);
                self.program_counter += 1;
                address += self.x_register;
                DataMemoryLocation::MemoryAddress(address as u16)
            }
            AddressingMode::ZeroPageY => {
                let mut address = mmu.mem_read_u8(self.program_counter);
                self.program_counter += 1;
                address += self.y_register;
                DataMemoryLocation::MemoryAddress(address as u16)
            }
            AddressingMode::Absolute => {
                let address = mmu.mem_read_u16(self.program_counter);
                self.program_counter += 2;
                DataMemoryLocation::MemoryAddress(address)
            }
            AddressingMode::Indirect => {
                let address = mmu.mem_read_u16(self.program_counter);
                self.program_counter += 2;
                DataMemoryLocation::MemoryAddress(address)
            }
            AddressingMode::AbsoluteX => {
                let mut address = mmu.mem_read_u16(self.program_counter);
                self.program_counter += 2;
                address += self.x_register as u16;
                DataMemoryLocation::MemoryAddress(address)
            }
            AddressingMode::AbsoluteY => {
                let mut address = mmu.mem_read_u16(self.program_counter);
                self.program_counter += 2;
                address += self.y_register as u16;
                DataMemoryLocation::MemoryAddress(address)
            }
            AddressingMode::IndirectX => {
                let mut arg = mmu.mem_read_u8(self.program_counter);
                self.program_counter += 1;

                arg = arg.wrapping_add(self.x_register);
                let low = mmu.mem_read_u8(arg as u16) as u16;

                arg = arg.wrapping_add(1);
                let high = mmu.mem_read_u8(arg as u16) as u16;

                DataMemoryLocation::MemoryAddress(low | (high << 8))
            }
            AddressingMode::IndirectY => {
                let mut arg = mmu.mem_read_u8(self.program_counter);
                self.program_counter += 1;

                let low = mmu.mem_read_u8(arg as u16) as u16;

                arg = arg.wrapping_add(1);
                let high = mmu.mem_read_u8(arg as u16) as u16;

                let mut address = low | (high << 8);
                address += self.y_register as u16;

                DataMemoryLocation::MemoryAddress(address)
            }
            AddressingMode::NoneAddressing => panic!("Can't fetch data with none addressing mode"),
            _ => panic!("Unknown addressing mode"),
        }
    }
}
