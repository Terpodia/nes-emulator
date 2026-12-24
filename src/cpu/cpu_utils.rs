use crate::{common::bit_set, cpu::Cpu};

pub const CARRY_FLAG: u8 = 0;
pub const ZERO_FLAG: u8 = 1;
pub const OVERFLOW_FLAG: u8 = 6;
pub const NEGATIVE_FLAG: u8 = 7;

impl Cpu {
    pub fn set_carry_flag(&mut self, on: bool) {
        bit_set(&mut self.status_register, CARRY_FLAG, on);
    }
    pub fn set_zero_flag(&mut self, on: bool) {
        bit_set(&mut self.status_register, ZERO_FLAG, on);
    }
    pub fn set_negative_flag(&mut self, on: bool) {
        bit_set(&mut self.status_register, NEGATIVE_FLAG, on);
    }
    pub fn set_overflow_flag(&mut self, on: bool) {
        bit_set(&mut self.status_register, OVERFLOW_FLAG, on);
    }
}
