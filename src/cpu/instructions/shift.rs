use crate::cpu::AddressingMode;
use crate::cpu::Bus;
use crate::cpu::Cpu;

pub fn lsr(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let address = cpu.fetch_data(addressing_mode);
    let mut value = cpu.mem_read_u8(address);
    cpu.set_carry_flag((value & 1) > 0);

    value >>= 1;
    cpu.set_zero_flag(value == 0);
    cpu.set_negative_flag(false);

    cpu.mem_write_u8(address, value);
}
