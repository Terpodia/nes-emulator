use crate::cpu;

use cpu::AddressingMode;
use cpu::Bus;
use cpu::Cpu;

pub fn cmp(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    let value = cpu.mem_read_u8(address);
    let result = cpu.a_register.wrapping_sub(value);

    cpu.set_carry_flag(cpu.a_register >= value);
    cpu.set_zero_flag(cpu.a_register == value);
    cpu.set_negative_flag((result & 0x80) > 0);
}

pub fn cpx(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    let value = cpu.mem_read_u8(address);
    let result = cpu.x_register.wrapping_sub(value);

    cpu.set_carry_flag(cpu.x_register >= value);
    cpu.set_zero_flag(cpu.x_register == value);
    cpu.set_negative_flag((result & 0x80) > 0);
}

pub fn cpy(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    let value = cpu.mem_read_u8(address);
    let result = cpu.y_register.wrapping_sub(value);

    cpu.set_carry_flag(cpu.y_register >= value);
    cpu.set_zero_flag(cpu.y_register == value);
    cpu.set_negative_flag((result & 0x80) > 0);
}
