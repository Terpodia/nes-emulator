use crate::cpu;
use cpu::AddressingMode;
use cpu::Cpu;

pub fn tax(cpu: &mut Cpu, _addressing_mode: &AddressingMode) {
    cpu.x_register = cpu.a_register;
    cpu.set_zero_flag(cpu.x_register == 0);
    cpu.set_negative_flag((cpu.x_register & 0x80) > 0);
}

pub fn tay(cpu: &mut Cpu, _addressing_mode: &AddressingMode) {
    cpu.y_register = cpu.a_register;
    cpu.set_zero_flag(cpu.y_register == 0);
    cpu.set_negative_flag((cpu.y_register & 0x80) > 0);
}

pub fn txa(cpu: &mut Cpu, _addressing_mode: &AddressingMode) {
    cpu.a_register = cpu.x_register;
    cpu.set_zero_flag(cpu.a_register == 0);
    cpu.set_negative_flag((cpu.a_register & 0x80) > 0);
}

pub fn tya(cpu: &mut Cpu, _addressing_mode: &AddressingMode) {
    cpu.a_register = cpu.y_register;
    cpu.set_zero_flag(cpu.a_register == 0);
    cpu.set_negative_flag((cpu.a_register & 0x80) > 0);
}
