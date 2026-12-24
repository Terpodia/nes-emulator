use crate::cpu::AddressingMode;
use crate::cpu::Bus;
use crate::cpu::Cpu;

fn branch(cpu: &mut Cpu, addressing_mode: &AddressingMode, condition: bool) {
    if condition {
        let address = cpu.fetch_data(addressing_mode);
        let offset = cpu.mem_read_u8(address) as i8;
        if offset < 0 {
            cpu.program_counter -= offset.unsigned_abs() as u16;
        } else {
            cpu.program_counter += offset as u16;
        }
    }
}

pub fn bcc(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    branch(cpu, addressing_mode, cpu.carry_flag() == 0);
}

pub fn bcs(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    branch(cpu, addressing_mode, cpu.carry_flag() == 1);
}

pub fn beq(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    branch(cpu, addressing_mode, cpu.zero_flag() == 1);
}

pub fn bne(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    branch(cpu, addressing_mode, cpu.zero_flag() == 0);
}

pub fn bpl(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    branch(cpu, addressing_mode, cpu.negative_flag() == 0);
}

pub fn bmi(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    branch(cpu, addressing_mode, cpu.negative_flag() == 1);
}

pub fn bvc(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    branch(cpu, addressing_mode, cpu.overflow_flag() == 0);
}

pub fn bvs(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    branch(cpu, addressing_mode, cpu.overflow_flag() == 1);
}
