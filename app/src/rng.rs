//! Mersenne Twister (MT19937), so that a layout number gives the same pattern
//! here as rands() gives it in OpenSCAD.
pub struct Mt {
    s: [u32; 624],
    i: usize,
}
impl Mt {
    pub fn new(seed: u32) -> Self {
        let mut s = [0u32; 624];
        s[0] = seed;
        for i in 1..624 {
            s[i] = 1812433253u32.wrapping_mul(s[i - 1] ^ (s[i - 1] >> 30)).wrapping_add(i as u32);
        }
        Mt { s, i: 624 }
    }
    fn next(&mut self) -> u32 {
        if self.i == 624 {
            for k in 0..624 {
                let y = (self.s[k] & 0x8000_0000) | (self.s[(k + 1) % 624] & 0x7fff_ffff);
                self.s[k] = self.s[(k + 397) % 624] ^ (y >> 1) ^ if y & 1 == 1 { 0x9908_b0df } else { 0 };
            }
            self.i = 0;
        }
        let mut y = self.s[self.i];
        self.i += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }
    fn unit(&mut self) -> f64 {
        let a = self.next() as f64;
        (a + self.next() as f64 * 4294967296.0) / 18446744073709551616.0
    }
}
/// n numbers from lo to hi.
pub fn rands(lo: f64, hi: f64, n: usize, seed: f64) -> Vec<f64> {
    let mut m = Mt::new(seed as i64 as u32);
    (0..n).map(|_| m.unit() * (hi - lo) + lo).collect()
}

#[cfg(test)]
mod tests {
    /// Read back from OpenSCAD 2026.12.19: rands(0, 1, 4, 146).
    #[test]
    fn same_numbers_as_openscad() {
        let r = super::rands(0.0, 1.0, 4, 146.0);
        for (v, (a, b)) in r.iter().zip([(45484, 19298), (46927, 21246), (43358, 48480), (36009, 14729)]) {
            assert_eq!((v * 65536.0).floor() as i64, a);
            assert_eq!(((v * 65536.0).fract() * 65536.0).floor() as i64, b);
        }
    }
}
