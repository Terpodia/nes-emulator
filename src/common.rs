pub fn bit_set(x: &mut u8, pos: u8, on: bool) {
    if on {
        *x |= 1 << pos;
    } else {
        *x &= !(1 << pos)
    }
}
