struct Cpu {
    a_register : u8,
    status_register : u8,
    program_counter: u16,
    memory: [u8; 0x10000],
}

impl Cpu {
    fn new() -> Self {
        Cpu {
            a_register: 0,
            status_register: 0,
            program_counter: 0,
            memory: [0; 0x10000],
        }
    }
    fn mem_read_u8(&self, address : u16) -> u8 {
        self.memory[address as usize]
    }
    fn mem_read_u16(&self, address : u16) -> u16 {
        let low_data = self.mem_read_u8(address) as u16;
        let high_data = self.mem_read_u8(address+1) as u16;
        low_data | (high_data << 8)
    }
    fn mem_write_u8(&mut self, address : u16, value : u8){
        self.memory[address as usize] = value;
    }
    fn mem_write_u16(&mut self, address : u16, value : u16){
        self.mem_write_u8(address, (value & 0xFF) as u8);
        self.mem_write_u8(address + 1, (value >> 8) as u8);
    }
    fn load(&mut self, program: Vec<u8>){
        self.memory[0x8000..(0x8000 + program.len())].copy_from_slice(&program[..]);
        self.mem_write_u16(0xFFFC, 0x8000);
    }
    fn reset(&mut self){
        self.program_counter = self.mem_read_u16(0xFFFC);
    }
    fn run(&mut self){
        loop {
            let opcode = self.mem_read_u8(self.program_counter);
            match opcode {
                0 => break,
                0xA9 => {
                    self.program_counter += 1;
                    self.a_register = self.mem_read_u8(self.program_counter);
                    if self.a_register == 0 {
                        self.status_register |= 0b10;
                    }
                    else{
                        self.status_register &= !0b10;
                    }
                    self.program_counter += 1;
                }
               _other => panic!("Unknown opcode"),
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_0xa9_lda_inmediate_load_data() {
        let mut cpu = Cpu::new();
        cpu.load(vec![0xA9, 0x7, 0]);
        cpu.reset();
        cpu.run();
        assert_eq!(cpu.a_register, 0x7);
        assert_eq!(cpu.status_register & 0b10, 0);
    }

    #[test]
    fn test_0xa9_lda_zero_flag() {
        let mut cpu = Cpu::new();
        cpu.load(vec![0xA9, 0x0, 0]);
        cpu.reset();
        cpu.run();
        assert_eq!(cpu.a_register, 0x0);
        assert_eq!(cpu.status_register & 0b10, 0b10);
    }
}

