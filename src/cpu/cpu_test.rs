#[cfg(test)]
use super::*;

#[test]
fn test_0xa9_lda_inmediate_load_data() {
    let mmu = Mmu::new(vec![0xA9, 7, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.run();
    assert_eq!(cpu.a_register, 7);
    assert_eq!(cpu.status_register & 0b10, 0);
    assert_eq!(cpu.status_register & 0x80, 0);
}

#[test]
fn test_lda_zero_flag() {
    let mmu = Mmu::new(vec![0xA9, 0, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.run();
    assert_eq!(cpu.a_register, 0);
    assert_eq!(cpu.status_register & 0b10, 0b10);
    assert_eq!(cpu.status_register & 0x80, 0);
}

#[test]
fn test_lda_negative_flag() {
    let mmu = Mmu::new(vec![0xA9, 0xFF, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.run();
    assert_eq!(cpu.a_register, 0xFF);
    assert_eq!(cpu.status_register & 0b10, 0);
    assert_eq!(cpu.status_register & 0x80, 0x80);
}

#[test]
fn test_0xa5_lda_zero_page_load_data() {
    let mmu = Mmu::new(vec![0xA5, 0x10, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.mmu.mem_write_u8(0x10, 7);

    cpu.run();
    assert_eq!(cpu.a_register, 7);
}

#[test]
fn test_0xb5_lda_zero_page_x_load_data() {
    let mmu = Mmu::new(vec![0xB5, 0x10, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();

    cpu.x_register = 2;
    cpu.mmu.mem_write_u8(0x12, 7);

    cpu.run();
    assert_eq!(cpu.a_register, 7);
}

#[test]
fn test_0xad_lda_absolute_load_data() {
    let mmu = Mmu::new(vec![0xAD, 0xA5, 0xFF, 0x00]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();

    cpu.mmu.mem_write_u8(0xFFA5, 5);

    cpu.run();
    assert_eq!(cpu.a_register, 5);
}

#[test]
fn test_0xbd_lda_absolute_x_load_data() {
    let mmu = Mmu::new(vec![0xBD, 0xA5, 0xFF, 0x00]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();

    cpu.x_register = 2;
    cpu.mmu.mem_write_u8(0xFFA7, 5);

    cpu.run();
    assert_eq!(cpu.a_register, 5);
}

#[test]
fn test_0xb9_lda_absolute_y_load_data() {
    let mmu = Mmu::new(vec![0xB9, 0xA5, 0xFF, 0x00]);
    let mut cpu = Cpu::new(mmu);

    cpu.reset();

    cpu.y_register = 3;
    cpu.mmu.mem_write_u8(0xFFA8, 9);

    cpu.run();
    assert_eq!(cpu.a_register, 9);
}

#[test]
fn test_0xa1_lda_indirect_x_load_data() {
    let mmu = Mmu::new(vec![0xA1, 0x8, 0x00]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();

    cpu.x_register = 2;
    cpu.mmu.mem_write_u16(0xA, 0x8100);
    cpu.mmu.mem_write_u8(0x8100, 3);

    cpu.run();
    assert_eq!(cpu.a_register, 3);
}

#[test]
fn test_0xa1_lda_indirect_y_load_data() {
    let mmu = Mmu::new(vec![0xB1, 0x8, 0x00]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();

    cpu.y_register = 2;
    cpu.mmu.mem_write_u16(0x8, 0x8100);
    cpu.mmu.mem_write_u8(0x8102, 3);

    cpu.run();
    assert_eq!(cpu.a_register, 3);
}

#[test]
fn test_0xa2_ldx_inmediate_load_data() {
    let mmu = Mmu::new(vec![0xA2, 7, 0]);
    let mut cpu = Cpu::new(mmu);

    cpu.reset();
    cpu.run();
    assert_eq!(cpu.a_register, 0);
    assert_eq!(cpu.x_register, 7);
    assert_eq!(cpu.status_register & 0b10, 0);
    assert_eq!(cpu.status_register & 0x80, 0);
}

#[test]
fn test_ldx_zero_flag() {
    let mmu = Mmu::new(vec![0xA2, 0, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.run();
    assert_eq!(cpu.x_register, 0);
    assert_eq!(cpu.status_register & 0b10, 0b10);
}

#[test]
fn test_ldx_negative_flag() {
    let mmu = Mmu::new(vec![0xA2, 0xFF, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.run();
    assert_eq!(cpu.x_register, 0xFF);
    assert_eq!(cpu.status_register & 0b10, 0);
    assert_eq!(cpu.status_register & 0x80, 0x80);
}

#[test]
fn test_0xa6_ldx_zero_page_load_data() {
    let mmu = Mmu::new(vec![0xA6, 0x10, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();

    cpu.mmu.mem_write_u8(0x10, 7);

    cpu.run();
    assert_eq!(cpu.x_register, 7);
}

#[test]
fn test_0xb6_ldx_zero_page_y_load_data() {
    let mmu = Mmu::new(vec![0xB6, 0x10, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();

    cpu.y_register = 2;
    cpu.mmu.mem_write_u8(0x12, 7);

    cpu.run();
    assert_eq!(cpu.x_register, 7);
}

#[test]
fn test_0xae_ldx_absolute_load_data() {
    let mmu = Mmu::new(vec![0xAE, 0xA5, 0xFF, 0x00]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();

    cpu.mmu.mem_write_u8(0xFFA5, 5);

    cpu.run();
    assert_eq!(cpu.x_register, 5);
}

#[test]
fn test_0xbe_ldx_absolute_y_load_data() {
    let mmu = Mmu::new(vec![0xBE, 0xA5, 0xFF, 0x00]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();

    cpu.y_register = 3;
    cpu.mmu.mem_write_u8(0xFFA8, 9);

    cpu.run();
    assert_eq!(cpu.x_register, 9);
}

#[test]
fn test_0xa0_ldy_inmediate_load_data() {
    let mmu = Mmu::new(vec![0xA0, 7, 0]);
    let mut cpu = Cpu::new(mmu);

    cpu.reset();
    cpu.run();
    assert_eq!(cpu.y_register, 7);
    assert_eq!(cpu.status_register & 0b10, 0);
    assert_eq!(cpu.status_register & 0x80, 0);
}

#[test]
fn test_0x85_sta_zero_page_store_data() {
    let mmu = Mmu::new(vec![0x85, 0x30]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 15;
    cpu.run();
    assert_eq!(cpu.mmu.mem_read_u8(0x30), 15);
}

#[test]
fn test_0x86_stx_zero_page_store_data() {
    let mmu = Mmu::new(vec![0x86, 0x30]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.x_register = 7;
    cpu.run();
    assert_eq!(cpu.mmu.mem_read_u8(0x30), 7);
}

#[test]
fn test_0x84_sty_zero_page_store_data() {
    let mmu = Mmu::new(vec![0x84, 0x30]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.y_register = 9;
    cpu.run();
    assert_eq!(cpu.mmu.mem_read_u8(0x30), 9);
}

#[test]
fn test_0xaa_tax_copies_accumulator_to_x_register() {
    let mmu = Mmu::new(vec![0xAA, 0x4A, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 8;
    cpu.run();
    assert_eq!(cpu.a_register, 4);
    assert_eq!(cpu.x_register, 8);
}

#[test]
fn test_0xa8_tay_copies_accumulator_to_y_register() {
    let mmu = Mmu::new(vec![0xA8, 0x4A, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 8;
    cpu.run();
    assert_eq!(cpu.a_register, 4);
    assert_eq!(cpu.y_register, 8);
}

#[test]
fn test_0x8a_txa_copies_x_register_to_accumulator() {
    let mmu = Mmu::new(vec![0x8A, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.x_register = 8;
    cpu.run();
    assert_eq!(cpu.a_register, 8);
}

#[test]
fn test_0x98_tya_copies_y_register_to_accumulator() {
    let mmu = Mmu::new(vec![0x98, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.y_register = 8;
    cpu.run();
    assert_eq!(cpu.a_register, 8);
}

#[test]
fn test_0x69_adc_adds_inmediate_to_accumulator() {
    let mmu = Mmu::new(vec![0x69, 24, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 3;
    cpu.run();
    assert_eq!(cpu.a_register, 27);
}

#[test]
fn test_0x69_adc_adds_carry_to_accumulator() {
    let mmu = Mmu::new(vec![0x69, 24, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 3;
    cpu.status_register = 1;
    cpu.run();
    assert_eq!(cpu.a_register, 28);
    assert_eq!(cpu.status_register & 0b10, 0);
    assert_eq!(cpu.status_register & 0b1, 0);
}

#[test]
fn test_0x69_adc_can_set_zero_flag() {
    let mmu = Mmu::new(vec![0x69, 0, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 0;
    cpu.run();
    assert_eq!(cpu.a_register, 0);
    assert_eq!(cpu.status_register & 0b10, 0b10);
    assert_eq!(cpu.status_register & 0x40, 0);
}

#[test]
fn test_0x69_adc_can_set_carry_flag() {
    let mmu = Mmu::new(vec![0x69, 0xFE, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 2;
    cpu.run();
    assert_eq!(cpu.a_register, 0);
    assert_eq!(cpu.status_register & 0b10, 0b10);
    assert_eq!(cpu.status_register & 0b1, 0b1);
    assert_eq!(cpu.status_register & 0x40, 0);
}

#[test]
fn test_0x69_adc_can_set_overflow_flag() {
    let mmu = Mmu::new(vec![0x69, 0x7E, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 0x2;
    cpu.run();
    assert_eq!(cpu.a_register, 0x80);
    assert_eq!(cpu.status_register & 0b10, 0);
    assert_eq!(cpu.status_register & 0b1, 0);
    assert_eq!(cpu.status_register & 0x40, 0x40);
}

#[test]
fn test_0x69_adc_can_set_negative_flag() {
    let mmu = Mmu::new(vec![0x69, 0x80, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 0x2;
    cpu.run();
    assert_eq!(cpu.a_register, 0x82);
    assert_eq!(cpu.status_register & 0b10, 0);
    assert_eq!(cpu.status_register & 0b1, 0);
    assert_eq!(cpu.status_register & 0x40, 0);
    assert_eq!(cpu.status_register & 0x80, 0x80);
}

#[test]
fn test_0x4a_lsr_shifts_a_register() {
    let mmu = Mmu::new(vec![0x4A, 0x00]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 4;
    cpu.run();
    assert_eq!(cpu.a_register, 2);
}

#[test]
fn test_0x4a_lsr_zero_flag() {
    let mmu = Mmu::new(vec![0x4A, 0x00]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 1;
    cpu.run();
    assert_eq!(cpu.a_register, 0);
    assert_eq!(cpu.status_register & 0b10, 0b10);
}

#[test]
fn test_0x4a_lsr_carry_flag() {
    let mmu = Mmu::new(vec![0x4A, 0x00]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 3;
    cpu.run();
    assert_eq!(cpu.a_register, 1);
    assert_eq!(cpu.status_register & 0b1, 1);
    assert_eq!(cpu.status_register & 0b10, 0);
    assert_eq!(cpu.status_register & 0x80, 0);
}

#[test]
fn test_0x46_lsr_shifts_zero_page() {
    let mmu = Mmu::new(vec![0x46, 0x10]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.mmu.mem_write_u8(0x10, 8);
    cpu.run();
    assert_eq!(cpu.mmu.mem_read_u8(0x10), 4);
}

#[test]
fn test_0x46_lsr_shifts_negative_flag() {
    let mmu = Mmu::new(vec![0xA9, 0xFF, 0x46, 0x10]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.mmu.mem_write_u8(0x10, 8);
    cpu.run();
    assert_eq!(cpu.status_register & 0x80, 0);
}

#[test]
fn test_0x0a_asl_shifts_a_register() {
    let mmu = Mmu::new(vec![0x0A, 0x00]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 4;
    cpu.run();
    assert_eq!(cpu.a_register, 8);
    assert_eq!(cpu.status_register & 0b1, 0);
    assert_eq!(cpu.status_register & 0b10, 0);
    assert_eq!(cpu.status_register & 0x80, 0);
}

#[test]
fn test_0x0a_asl_zero_flag() {
    let mmu = Mmu::new(vec![0x0A, 0x00]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 0;
    cpu.run();
    assert_eq!(cpu.a_register, 0);
    assert_eq!(cpu.status_register & 0b10, 0b10);
}

#[test]
fn test_0x0a_asl_negative_flag() {
    let mmu = Mmu::new(vec![0x0A, 0x00]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 0x40;
    cpu.run();
    assert_eq!(cpu.a_register, 0x80);
    assert_eq!(cpu.status_register & 0b10, 0);
    assert_eq!(cpu.status_register & 0x80, 0x80);
}

#[test]
fn test_0x0a_asl_carry_flag() {
    let mmu = Mmu::new(vec![0x0A, 0x00]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 0x80;
    cpu.run();
    assert_eq!(cpu.a_register, 0);
    assert_eq!(cpu.status_register & 1, 1);
    assert_eq!(cpu.status_register & 0b10, 0b10);
    assert_eq!(cpu.status_register & 0x80, 0);
}

#[test]
fn test_0xc9_cmp_can_set_negative_flag() {
    let mmu = Mmu::new(vec![0xc9, 0x10]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 0x4;
    cpu.run();
    assert_eq!(cpu.status_register & 1, 0);
    assert_eq!(cpu.status_register & 0b10, 0);
    assert_eq!(cpu.status_register & 0x80, 0x80);
}

#[test]
fn test_0xc9_cmp_can_set_zero_flag() {
    let mmu = Mmu::new(vec![0xc9, 0x10]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 0x10;
    cpu.run();
    assert_eq!(cpu.status_register & 0b10, 0b10);
    assert_eq!(cpu.status_register & 0x80, 0);
}

#[test]
fn test_0xc9_cmp_can_set_carry_flag() {
    let mmu = Mmu::new(vec![0xc9, 0x10]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 0x11;
    cpu.run();
    assert_eq!(cpu.status_register & 0b1, 0b1);
    assert_eq!(cpu.status_register & 0b10, 0);
    assert_eq!(cpu.status_register & 0x80, 0);
}

#[test]
fn test_0x4c_jmp_absolute() {
    let mmu = Mmu::new(vec![0x4C, 0xFF, 0x80, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.run();
    assert_eq!(cpu.program_counter, 0x8100);
}

#[test]
fn test_0x6c_jmp_indirect() {
    let mmu = Mmu::new(vec![0x6C, 0x10, 0x30, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.mmu.mem_write_u16(0x3010, 0x8010);
    cpu.run();
    assert_eq!(cpu.program_counter, 0x8011);
}

#[test]
fn test_0x6c_jmp_indirect_bug() {
    let mmu = Mmu::new(vec![0x6C, 0xFF, 0x30, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.mmu.mem_write_u8(0x30FF, 0xFF);
    cpu.mmu.mem_write_u8(0x3000, 0x80);
    cpu.run();
    assert_eq!(cpu.program_counter, 0x8100);
}

#[test]
fn test_0x90_bcc_with_positive_offset() {
    let mmu = Mmu::new(vec![0x4A, 0x90, 0x10, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 1;
    cpu.run();
    assert_eq!(cpu.program_counter, 0x8014);
}

#[test]
fn test_0x90_bcc_with_negative_offset() {
    let mmu = Mmu::new(vec![0x4A, 0x90, 0x80, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.a_register = 1;
    cpu.run();
    assert_eq!(cpu.program_counter, 0x7F84);
}

#[test]
fn test_0xea_nop_does_nothing() {
    let mmu = Mmu::new(vec![0xEA, 0]);
    let mut cpu = Cpu::new(mmu);
    cpu.reset();
    cpu.run();
    assert_eq!(cpu.a_register, 0);
}
