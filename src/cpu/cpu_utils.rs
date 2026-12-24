use crate::{common::bit_set, cpu::Cpu};

const CARRY_FLAG: u8 = 0;
const ZERO_FLAG: u8 = 1;
const OVERFLOW_FLAG: u8 = 6;
const NEGATIVE_FLAG: u8 = 7;

impl Cpu {
    pub fn carry_flag(&self) -> u8 {
        (self.status_register >> CARRY_FLAG) & 1
    }
    pub fn set_carry_flag(&mut self, on: bool) {
        bit_set(&mut self.status_register, CARRY_FLAG, on);
    }

    pub fn zero_flag(&self) -> u8 {
        (self.status_register >> ZERO_FLAG) & 1
    }
    pub fn set_zero_flag(&mut self, on: bool) {
        bit_set(&mut self.status_register, ZERO_FLAG, on);
    }

    pub fn negative_flag(&self) -> u8 {
        (self.status_register >> NEGATIVE_FLAG) & 1
    }
    pub fn set_negative_flag(&mut self, on: bool) {
        bit_set(&mut self.status_register, NEGATIVE_FLAG, on);
    }

    pub fn overflow_flag(&self) -> u8 {
        (self.status_register >> OVERFLOW_FLAG) & 1
    }
    pub fn set_overflow_flag(&mut self, on: bool) {
        bit_set(&mut self.status_register, OVERFLOW_FLAG, on);
    }
}
