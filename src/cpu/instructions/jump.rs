use crate::cpu::AddressingMode;
use crate::cpu::Bus;
use crate::cpu::Cpu;

pub fn jmp(cpu: &mut Cpu, addressing_mode: &AddressingMode) {
    let data_location = cpu.fetch_data(addressing_mode);
    match addressing_mode {
        AddressingMode::Absolute => cpu.program_counter = data_location.address(),
        AddressingMode::Indirect => {
            let address = data_location.address();

            cpu.program_counter = cpu.mmu.mem_read_u8(address) as u16;

            let mut low = (address & 0xFF) as u8;
            low = low.wrapping_add(1);

            let high = address & 0xFF00;
            let address = high | (low as u16);

            cpu.program_counter |= (cpu.mmu.mem_read_u8(address) as u16) << 8;
        }
        _ => panic!("Unsupported addressing mode for jmp"),
    }
}
