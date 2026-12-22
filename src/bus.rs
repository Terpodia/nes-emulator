pub trait Bus<T> {
    fn mem_read_u8(&self, data_location: T) -> u8;
    fn mem_read_u16(&self, data_location: T) -> u16;

    fn mem_write_u8(&mut self, data_location: T, value: u8);
    fn mem_write_u16(&mut self, data_location: T, value: u16);
}
