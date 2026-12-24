use crate::cpu;

use cpu::AddressingMode;
use cpu::Bus;
use cpu::Cpu;

pub fn sum_to_accumulator(cpu: &mut Cpu, value: u8) {
    let carry = cpu.status_register & 0b1;
    let sum = (value as u16) + (carry as u16) + (cpu.a_register as u16);
    let a = cpu.a_register;

    cpu.a_register = cpu.a_register.wrapping_add(value);
    cpu.a_register = cpu.a_register.wrapping_add(carry);

    let v = (cpu.a_register ^ a) & (cpu.a_register ^ value) & 0x80;

    cpu.set_zero_flag(cpu.a_register == 0);
    cpu.set_carry_flag(sum > 0xFF);
    cpu.set_overflow_flag(v > 0);
    cpu.set_negative_flag((cpu.a_register & 0x80) > 0);
}

pub fn adc(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    let value = cpu.mem_read_u8(address);
    sum_to_accumulator(cpu, value);
}

pub fn sbc(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    let value = !cpu.mem_read_u8(address);
    sum_to_accumulator(cpu, value);
}

pub fn inc(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    let mut value = cpu.mem_read_u8(address);
    value = value.wrapping_add(1);
    cpu.mem_write_u8(address, value);
    cpu.set_zero_flag(value == 0);
    cpu.set_negative_flag((value & 0x80) > 0);
}

pub fn inx(cpu: &mut Cpu, _addressing_mode: &AddressingMode) {
    cpu.x_register = cpu.x_register.wrapping_add(1);
    cpu.set_zero_flag(cpu.x_register == 0);
    cpu.set_negative_flag((cpu.x_register & 0x80) > 0);
}

pub fn iny(cpu: &mut Cpu, _addressing_mode: &AddressingMode) {
    cpu.y_register = cpu.y_register.wrapping_add(1);
    cpu.set_zero_flag(cpu.y_register == 0);
    cpu.set_negative_flag((cpu.y_register & 0x80) > 0);
}

pub fn dec(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    let mut value = cpu.mem_read_u8(address);
    value = value.wrapping_sub(1);
    cpu.mem_write_u8(address, value);
    cpu.set_zero_flag(value == 0);
    cpu.set_negative_flag((value & 0x80) > 0);
}

pub fn dex(cpu: &mut Cpu, _addressing_mode: &AddressingMode) {
    cpu.x_register = cpu.x_register.wrapping_sub(1);
    cpu.set_zero_flag(cpu.x_register == 0);
    cpu.set_negative_flag((cpu.x_register & 0x80) > 0);
}

pub fn dey(cpu: &mut Cpu, _addressing_mode: &AddressingMode) {
    cpu.y_register = cpu.y_register.wrapping_sub(1);
    cpu.set_zero_flag(cpu.y_register == 0);
    cpu.set_negative_flag((cpu.y_register & 0x80) > 0);
}
