use crate::bus::Bus;

pub struct Mmu {
    memory: [u8; 0x10000],
}

impl Mmu {
    pub fn new(program: Vec<u8>) -> Self {
        let mut memo: [u8; 0x10000] = [0; 0x10000];
        memo[0x8000..(0x8000 + program.len())].copy_from_slice(&program[..]);

        let mut mmu = Mmu { memory: memo };
        mmu.mem_write_u16(0xFFFC, 0x8000);
        mmu
    }
}

impl Bus<u16> for Mmu {
    fn mem_read_u8(&self, address: u16) -> u8 {
        self.memory[address as usize]
    }
    fn mem_read_u16(&self, address: u16) -> u16 {
        let low_data = self.mem_read_u8(address) as u16;
        let high_data = self.mem_read_u8(address + 1) as u16;
        low_data | (high_data << 8)
    }
    fn mem_write_u8(&mut self, address: u16, value: u8) {
        self.memory[address as usize] = value;
    }

    fn mem_write_u16(&mut self, address: u16, value: u16) {
        self.mem_write_u8(address, (value & 0xFF) as u8);
        self.mem_write_u8(address + 1, (value >> 8) as u8);
    }
}
