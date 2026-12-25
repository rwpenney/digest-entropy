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

/// Mechanism for iterating through power-set of [0, n) in increasing order
#[derive(Clone, Debug)]
pub struct CombIterator {
    n_bins: usize,
    max_order: usize,
    order: usize,
    indices: Vec<usize>,
}

impl CombIterator {
    pub fn new(n_bins: usize, max_order: usize) -> CombIterator {
        if (n_bins as f32).log10() * max_order as f32 > 15.0 {
            panic!("Astronomic permutations for {n_bins}.C.{max_order}");
        }

        CombIterator {
            n_bins,
            max_order: max_order.min(n_bins),
            order: 0,
            indices: vec![],
        }
    }

    pub fn is_exhausted(&self) -> bool {
        (self.order > self.n_bins) ||
        (self.order > self.max_order)
    }

    pub fn step(&mut self) {
        for pos in 0..self.order {
            self.indices[pos] += 1;

            for i in 0..pos {
                self.indices[i] = self.indices[pos] + (pos - i);
            }

            if self.indices[pos] < (self.n_bins - pos) {
                return;
            }
        }

        self.order += 1;
        self.indices = (0..self.order).map(|i| self.order - (i + 1)).collect();
    }
}

impl Iterator for CombIterator {
    type Item = Vec<usize>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.is_exhausted() {
            None
        } else {
            let mut result = self.indices.clone();
            result.reverse();
            self.step();
            Some(result)
        }
    }
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn itr1() {
        assert_eq!(CombIterator::new(4, 1).collect::<Vec<_>>(),
                   vec![vec![], vec![0], vec![1], vec![2], vec![3]]);
    }

    #[test]
    fn itr2() {
        assert_eq!(CombIterator::new(5, 2).collect::<Vec<_>>(),
                   vec![vec![],
                        vec![0], vec![1], vec![2], vec![3], vec![4],
                        vec![0, 1], vec![0, 2], vec![0, 3], vec![0, 4],
                        vec![1, 2], vec![1, 3], vec![1, 4],
                        vec![2, 3], vec![2, 4],
                        vec![3, 4]]);
    }

    #[test]
    fn counts() {
        assert_eq!(CombIterator::new(0, 10).count(), 1);
        assert_eq!(CombIterator::new(1, 10).count(), 1 << 1);
        assert_eq!(CombIterator::new(2, 10).count(), 1 << 2);
        assert_eq!(CombIterator::new(3, 10).count(), 1 << 3);
        assert_eq!(CombIterator::new(4, 10).count(), 1 << 4);
        assert_eq!(CombIterator::new(5, 10).count(), 1 << 5);

        assert_eq!(CombIterator::new(6, 3).count(),
                   1 + 6 + 15 + 20);
    }
}
