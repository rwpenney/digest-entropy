/*
    Copyright 2026 RW Penney

    Licensed under the Apache License, Version 2.0 (the "License");
    you may not use this file except in compliance with the License.
    You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

    Unless required by applicable law or agreed to in writing, software
    distributed under the License is distributed on an "AS IS" BASIS,
    WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
    See the License for the specific language governing permissions and
    limitations under the License.
 */

use crate::combinations::CombIterator;

pub type DataIterator = Box<dyn Iterator<Item=Vec<u8>>>;

pub trait DataGenerator {
    fn iter(&self) -> DataIterator;
}


/// Simple 16-bit deterministic sequence generator, to simulate low-entropy source
#[derive(Clone, Debug)]
pub struct Seq16 {
    x: u16,
}

impl Seq16 {
    pub fn step(&mut self) -> [u8; 2] {
        self.x = self.x.wrapping_add(35951);
        self.x.to_be_bytes()
    }
}

impl Copy for Seq16 {}

impl Default for Seq16 {
    fn default() -> Self {
        Seq16 { x: 0x9e7b }
    }
}

impl Iterator for Seq16 {
    type Item = Vec<u8>;

    fn next(&mut self) -> Option<Self::Item> {
        Some(self.step().to_vec())
    }
}

impl DataGenerator for Seq16 {
    fn iter(&self) -> DataIterator { Box::new(*self) }
}


/// Crude pseudo-random byte-array generator
///
/// This is intended to produce a deterministic sequence of 16-byte arrays
/// suitable for passing to a cryptographic digest algorithm. There is no
/// requirement that the input byte sequence should have good statistical properties,
/// althought this mechanism should produce successive 128-bit values that
/// typically differ in about 30 bits before any rotations,
/// and whose initial value is an arbitrary 128-bit constant.
#[derive(Clone, Debug)]
pub struct Seq128 {
    x: u64,
    y: u64,
    rot: u32,
    buff: [u8; 16],
}

impl Seq128 {
    pub fn step(&mut self) -> &[u8] {
        use std::ptr::copy;

        self.x = self.x.wrapping_add(1062563);          // prime O(2^20)
        self.y = self.y.wrapping_add(1099511648461);    // prime O(2^40)
        self.rot = (self.rot + 1) & 0x3f;

        unsafe {
            copy(self.x.rotate_left(self.rot).to_le_bytes().as_ptr(),
                 self.buff[..8].as_mut_ptr(), 8);
            copy(self.y.rotate_right(self.rot).to_be_bytes().as_ptr(),
                 self.buff[8..].as_mut_ptr(), 8);
        }
        // FIXME - check whether rotation significantly reduces sequence length

        &self.buff
    }
}

impl Copy for Seq128 {}

impl Default for Seq128 {
    fn default() -> Self {
        Seq128 {
            x: 0x3f88dc55ddf3ce55,
            y: 0xcf589e02bf83df24,
            rot: 0,
            buff: [0; 16],
        }
    }
}

impl Iterator for Seq128 {
    type Item = Vec<u8>;

    fn next(&mut self) -> Option<Self::Item> {
        Some(self.step().to_vec())
    }
}

impl DataGenerator for Seq128 {
    fn iter(&self) -> DataIterator { Box::new(*self) }
}


/// Byte-array generator based on Gray sequence
#[derive(Clone, Debug, Default)]
pub struct Gray48 {
    n: u64,
}

impl Copy for Gray48 {}

impl Iterator for Gray48 {
    type Item = Vec<u8>;

    fn next(&mut self) -> Option<Self::Item> {
        let g = self.n ^ (self.n >> 1);
        self.n += 1;

        Some(g.to_be_bytes()[2..].to_vec())
    }
}

impl DataGenerator for Gray48 {
    fn iter(&self) -> DataIterator { Box::new(*self) }
}


/// Byte array formed from 2^512 power-set, typically having very low entropy
///
/// This will step through sequences of single bits, pairs or bits, etc.
/// starting from all-zeros, and all ones, flipping small numbers of bits
/// to the opposite state. As inputs to a cryptographic hash, this
/// generates bit sequences that have almost no information content
/// until one has consumed a very large number of such sequences.
///
/// See [CombIterator].
#[derive(Clone, Debug)]
pub struct Sparse {
    buff: [u8; 64],
    combinations: CombIterator,
    invert: bool,
}

impl Default for Sparse {
    fn default() -> Sparse {
        Sparse {
            buff: [0; 64],
            combinations: CombIterator::new(512, 5),
            invert: false,
        }
    }
}

impl Iterator for Sparse {
    type Item = Vec<u8>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.invert {
            self.invert = false;
            self.buff.iter_mut()
                     .for_each(|b| *b ^= 0xff);
            Some(self.buff.to_vec())
        } else {
            self.combinations.next()
                .map(|indices| {
                    self.invert = true;
                    self.buff.fill(0);
                    indices.into_iter()
                           .for_each(|i| {
                                self.buff[i >> 3] |= 1 << (i & 0x07);
                           });
                    self.buff.to_vec()
                })
        }
    }
}

impl DataGenerator for Sparse {
    fn iter(&self) -> DataIterator { Box::new(self.clone()) }
}


#[cfg(test)]
mod test {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn seq16len() {
        let xs0: HashSet<Vec<u8>> =
            HashSet::from_iter(Seq16::default().iter().take(1<<16));
        let xs1: HashSet<Vec<u8>> =
            HashSet::from_iter(Seq16::default().iter().take(1<<17));

        assert_eq!(xs0.len(), 1<<16);
        assert_eq!(xs1.len(), 1<<16);
    }

    #[test]
    fn seq128len() {
        const N_STEPS: usize =
            if cfg!(feature="expensive-tests") { 1 << 25 } else { 1 << 20 };

        let mut seq = Seq128::default();
        let mut xs = HashSet::new();
        let mut ys = HashSet::new();

        for _ in 0..N_STEPS {
            xs.insert(seq.x);
            ys.insert(seq.x);
            seq.step();
        }

        assert_eq!(xs.len(), N_STEPS);
        assert_eq!(ys.len(), N_STEPS);
    }

    #[test]
    fn gray48() {
        let seq = Gray48::default().iter().take(8).collect::<Vec<_>>();

        assert_eq!(seq.len(), 8);
        assert_eq!(seq[0], vec![0, 0, 0, 0, 0, 0]);
        assert_eq!(seq[1], vec![0, 0, 0, 0, 0, 1]);
        assert_eq!(seq[2], vec![0, 0, 0, 0, 0, 3]);
        assert_eq!(seq[3], vec![0, 0, 0, 0, 0, 2]);
        assert_eq!(seq[4], vec![0, 0, 0, 0, 0, 6]);
        assert_eq!(seq[5], vec![0, 0, 0, 0, 0, 7]);
        assert_eq!(seq[6], vec![0, 0, 0, 0, 0, 5]);
        assert_eq!(seq[7], vec![0, 0, 0, 0, 0, 4]);
    }

    #[test]
    fn sparse() {
        let mut itr = Sparse::default().iter();
        fn head(o: Option<Vec<u8>>) -> Option<Vec<u8>> {
            o.map(|mut v| { v.resize(3, 0x0d); v })
        }

        assert_eq!(head(itr.next()), Some(vec![0, 0, 0]));
        assert_eq!(head(itr.next()), Some(vec![0xff, 0xff, 0xff]));
        assert_eq!(head(itr.next()), Some(vec![1, 0, 0]));
        assert_eq!(head(itr.next()), Some(vec![0xfe, 0xff, 0xff]));
        assert_eq!(head(itr.next()), Some(vec![2, 0, 0]));
        assert_eq!(head(itr.next()), Some(vec![0xfd, 0xff, 0xff]));
        assert_eq!(head(itr.next()), Some(vec![4, 0, 0]));
        assert_eq!(head(itr.next()), Some(vec![0xfb, 0xff, 0xff]));

        itr.nth(17).unwrap();

        assert_eq!(head(itr.next()), Some(vec![0, 16, 0]));
        assert_eq!(head(itr.next()), Some(vec![0xff, 0xef, 0xff]));

        itr.nth(1024 - 8 - 18 - 1).unwrap();

        assert_eq!(head(itr.next()), Some(vec![3, 0, 0]));
        assert_eq!(head(itr.next()), Some(vec![0xfc, 0xff, 0xff]));
        assert_eq!(head(itr.next()), Some(vec![5, 0, 0]));
        assert_eq!(head(itr.next()), Some(vec![0xfa, 0xff, 0xff]));

        itr.nth(512 * 511 - 5).unwrap();

        assert_eq!(head(itr.next()), Some(vec![7, 0, 0]));
        assert_eq!(head(itr.next()), Some(vec![0xf8, 0xff, 0xff]));
        assert_eq!(head(itr.next()), Some(vec![11, 0, 0]));
        assert_eq!(head(itr.next()), Some(vec![0xf4, 0xff, 0xff]));

        // A bit too costly, but is known to pass:
        #[cfg(feature="expensive-tests")]
        {   itr.nth(512 * 511 * 510 / 3 - 5).unwrap();

            assert_eq!(head(itr.next()), Some(vec![15, 0, 0]));
            assert_eq!(head(itr.next()), Some(vec![0xf0, 0xff, 0xff]));
            assert_eq!(head(itr.next()), Some(vec![23, 0, 0]));
            assert_eq!(head(itr.next()), Some(vec![0xe8, 0xff, 0xff]));
        }
    }
}
