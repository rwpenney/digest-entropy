/// Crude pseudo-random byte-array generator
///
/// This is intended to produce a deterministic sequence of length-16 byte arrays
/// suitable for passing to a cryptographic digest algorithm. There is no
/// requirement that the input byte sequence should have good statistical properties,
/// althought this mechanism should produce successive 128-bit values that
/// typically differ in about 30 bits, and whose initial value is an arbitrary
/// 128-bit constant.
pub struct Seq128 {
    x: u64,
    y: u64,

    buff: [u8; 16],
}

impl Seq128 {
    pub fn step(&mut self) -> &[u8] {
        use std::ptr::copy;

        self.x += 1062563;          // prime O(2^20)
        self.y += 1099511648461;    // prime O(2^40)

        unsafe {
            copy(self.x.to_le_bytes().as_ptr(),
                 self.buff[..8].as_mut_ptr(), 8);
            copy(self.y.to_be_bytes().as_ptr(),
                 self.buff[8..].as_mut_ptr(), 8);
        }

        &self.buff
    }
}

impl Default for Seq128 {
    fn default() -> Self {
        Seq128 {
            x: 0x3f88dc55ddf3ce55,
            y: 0xcf589e02bf83df24,
            buff: [0; 16],
        }
    }
}
