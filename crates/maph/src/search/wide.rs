//! Fixed-width signed big integer as a bit array: sign plus `W` little-endian `u64` magnitude limbs.
//!
//! Used where a rational generator matrix has denominators whose common product exceeds `i128`
//! (the 39x39 dual action at the seed facet). All operations are counted loops over fixed arrays and
//! no heap, so the same body can be emitted on the GPU together with the orbit kernels.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Wide<const W: usize> {
    pub neg: bool,
    pub mag: [u64; W],
}

impl<const W: usize> Wide<W> {
    pub const fn zero() -> Self {
        Wide {
            neg: false,
            mag: [0u64; W],
        }
    }

    pub const fn from_u128(x: u128) -> Self {
        let mut mag = [0u64; W];
        if W > 0 {
            mag[0] = x as u64;
        }
        if W > 1 {
            mag[1] = (x >> 64) as u64;
        }
        Wide { neg: false, mag }
    }

    pub const fn from_i128(x: i128) -> Self {
        let mut r = Self::from_u128(if x < 0 {
            (-(x as i128)) as u128
        } else {
            x as u128
        });
        r.neg = x < 0 && !r.is_zero();
        r
    }

    pub const fn is_zero(&self) -> bool {
        let mut i = 0;
        while i < W {
            if self.mag[i] != 0 {
                return false;
            }
            i += 1;
        }
        true
    }

    pub const fn cmp_mag(a: &[u64; W], b: &[u64; W]) -> i32 {
        let mut i = W;
        while i > 0 {
            i -= 1;
            if a[i] > b[i] {
                return 1;
            }
            if a[i] < b[i] {
                return -1;
            }
        }
        0
    }

    pub const fn negate(self) -> Self {
        let mut r = self;
        if !r.is_zero() {
            r.neg = !r.neg;
        }
        r
    }

    pub const fn add_mag(a: &[u64; W], b: &[u64; W]) -> [u64; W] {
        let mut out = [0u64; W];
        let mut carry = 0u128;
        let mut i = 0;
        while i < W {
            let v = a[i] as u128 + b[i] as u128 + carry;
            out[i] = v as u64;
            carry = v >> 64;
            i += 1;
        }
        out
    }

    /// a - b, assuming a >= b.
    pub const fn sub_mag(a: &[u64; W], b: &[u64; W]) -> [u64; W] {
        let mut out = [0u64; W];
        let mut borrow = 0i128;
        let mut i = 0;
        while i < W {
            let v = a[i] as i128 - b[i] as i128 - borrow;
            if v < 0 {
                out[i] = (v + (1i128 << 64)) as u64;
                borrow = 1;
            } else {
                out[i] = v as u64;
                borrow = 0;
            }
            i += 1;
        }
        out
    }

    pub const fn add(self, other: Self) -> Self {
        if self.neg == other.neg {
            let mag = Self::add_mag(&self.mag, &other.mag);
            Wide { neg: self.neg, mag }
        } else {
            let c = Self::cmp_mag(&self.mag, &other.mag);
            if c == 0 {
                Self::zero()
            } else if c > 0 {
                Wide {
                    neg: self.neg,
                    mag: Self::sub_mag(&self.mag, &other.mag),
                }
            } else {
                Wide {
                    neg: other.neg,
                    mag: Self::sub_mag(&other.mag, &self.mag),
                }
            }
        }
    }

    pub const fn sub(self, other: Self) -> Self {
        self.add(other.negate())
    }

    pub const fn mul(self, other: Self) -> Self {
        let mut out = [0u64; W];
        let mut i = 0;
        while i < W {
            let ai = self.mag[i];
            if ai != 0 {
                let mut carry = 0u128;
                let mut j = 0;
                while j + i < W {
                    // 64x64 -> 128 product plus existing limb plus carry
                    let v = (ai as u128) * (other.mag[j] as u128) + out[i + j] as u128 + carry;
                    out[i + j] = v as u64;
                    carry = v >> 64;
                    j += 1;
                }
            }
            i += 1;
        }
        let neg = (self.neg != other.neg) && !(Self::cmp_mag(&out, &[0u64; W]) == 0);
        Wide { neg, mag: out }
    }

    pub const fn shr1(a: &[u64; W]) -> [u64; W] {
        let mut out = [0u64; W];
        let mut carry = 0u64;
        let mut i = W;
        while i > 0 {
            i -= 1;
            out[i] = (a[i] >> 1) | (carry << 63);
            carry = a[i] & 1;
        }
        out
    }

    pub const fn is_even(a: &[u64; W]) -> bool {
        if W == 0 { true } else { a[0] & 1 == 0 }
    }

    /// Unsigned binary gcd of two magnitudes.
    pub const fn gcd_mag(mut a: [u64; W], mut b: [u64; W]) -> [u64; W] {
        if Self::cmp_mag(&a, &b) < 0 {
            let t = a;
            a = b;
            b = t;
        }
        loop {
            if Self::cmp_mag(&b, &[0u64; W]) == 0 {
                return a;
            }
            // a = a mod b by shift-subtract division
            let r = Self::rem_mag(a, b);
            a = b;
            b = r;
        }
    }

    pub const fn rem_mag(a: [u64; W], d: [u64; W]) -> [u64; W] {
        let mut r = [0u64; W];
        let mut bit = W * 64;
        while bit > 0 {
            bit -= 1;
            // r = 2r + bit(a, bit)
            r = Self::shl1(&r);
            if (a[bit / 64] >> (bit % 64)) & 1 == 1 {
                r[0] |= 1;
            }
            if Self::cmp_mag(&r, &d) >= 0 {
                r = Self::sub_mag(&r, &d);
            }
        }
        r
    }

    pub const fn shl1(a: &[u64; W]) -> [u64; W] {
        let mut out = [0u64; W];
        let mut carry = 0u64;
        let mut i = 0;
        while i < W {
            out[i] = (a[i] << 1) | carry;
            carry = a[i] >> 63;
            i += 1;
        }
        out
    }

    pub const fn div_mag(a: &[u64; W], d: &[u64; W]) -> [u64; W] {
        let mut q = [0u64; W];
        let mut r = [0u64; W];
        let mut bit = W * 64;
        while bit > 0 {
            bit -= 1;
            r = Self::shl1(&r);
            if (a[bit / 64] >> (bit % 64)) & 1 == 1 {
                r[0] |= 1;
            }
            if Self::cmp_mag(&r, d) >= 0 {
                r = Self::sub_mag(&r, d);
                q[bit / 64] |= 1u64 << (bit % 64);
            }
        }
        q
    }

    pub const fn gcd(self, other: Self) -> Self {
        Wide {
            neg: false,
            mag: Self::gcd_mag(self.mag, other.mag),
        }
    }

    pub const fn div_exact(self, d: Self) -> Self {
        let q = Self::div_mag(&self.mag, &d.mag);
        Wide {
            neg: self.neg != d.neg,
            mag: q,
        }
    }
}
