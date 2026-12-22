use crate::cpu::AddressingMode;
use crate::cpu::Bus;
use crate::cpu::Cpu;

pub fn bcc(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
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
