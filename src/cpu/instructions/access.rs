use crate::cpu;

use cpu::AddressingMode;
use cpu::Bus;
use cpu::Cpu;

pub fn lda(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    cpu.a_register = cpu.mem_read_u8(address);
    cpu.set_zero_flag(cpu.a_register == 0);
    cpu.set_negative_flag((cpu.a_register & 0x80) > 0);
}

pub fn ldx(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    cpu.x_register = cpu.mem_read_u8(address);
    cpu.set_zero_flag(cpu.x_register == 0);
    cpu.set_negative_flag((cpu.x_register & 0x80) > 0);
}

pub fn ldy(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    cpu.y_register = cpu.mem_read_u8(address);
    cpu.set_zero_flag(cpu.y_register == 0);
    cpu.set_negative_flag((cpu.y_register & 0x80) > 0);
}

pub fn sta(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    cpu.mem_write_u8(address, cpu.a_register);
}

pub fn stx(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    cpu.mem_write_u8(address, cpu.x_register);
}

pub fn sty(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    cpu.mem_write_u8(address, cpu.y_register);
}
