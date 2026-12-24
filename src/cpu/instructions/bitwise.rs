use crate::cpu::AddressingMode;
use crate::cpu::Bus;
use crate::cpu::Cpu;

pub fn and(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    cpu.a_register &= cpu.mem_read_u8(address);
    cpu.set_zero_flag(cpu.a_register == 0);
    cpu.set_negative_flag((cpu.a_register & 0x80) > 0);
}

pub fn ora(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    cpu.a_register |= cpu.mem_read_u8(address);
    cpu.set_zero_flag(cpu.a_register == 0);
    cpu.set_negative_flag((cpu.a_register & 0x80) > 0);
}

pub fn eor(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    cpu.a_register ^= cpu.mem_read_u8(address);
    cpu.set_zero_flag(cpu.a_register == 0);
    cpu.set_negative_flag((cpu.a_register & 0x80) > 0);
}

pub fn bit(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    let result = cpu.a_register & cpu.mem_read_u8(address);
    cpu.set_zero_flag(result == 0);
    cpu.set_overflow_flag((result & 0x40) > 0);
    cpu.set_negative_flag((result & 0x80) > 0);
}
