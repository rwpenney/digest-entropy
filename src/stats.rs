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

use digest::DynDigest;
use crate::{
    datagen::DataIterator };

/// Histogram of byte-counts derived from cryptographic hash of synthetic data
#[derive(Clone, Debug)]
pub struct HashHistograms {
    n_iterations: usize,
    byte_counts: Vec<[u32;256]>,
}

impl HashHistograms {
    pub fn new(mut hasher: Box<dyn DynDigest>, data: DataIterator,
               n_iterations: usize) -> Self {
        let hashlen = hasher.output_size();

        let mut byte_counts =
            (0..hashlen).map(|_| [0; 256])
                        .collect::<Vec<_>>();

        let mut hash = vec![0u8; hashlen];

        data.take(n_iterations)
            .for_each(|buff| {
                hasher.update(&buff);
                hasher.finalize_into_reset(&mut hash)
                      .expect("unexpected hash size");

                hash.iter()
                    .enumerate()
                    .for_each(|(idx, &b)| {
                        byte_counts[idx][b as usize] += 1;
                    });
            });

        HashHistograms {
            n_iterations,
            byte_counts,
        }
    }

    /// Compute entropy (in bits) of each byte in the hasher's output
    pub fn entropies(&self) -> Vec<f64> {
        self.byte_counts
            .iter()
            .map(|counts| Self::entropy(counts))
            .collect()
    }

    /// Estimate expected scale of fluctuations from perfect entropy
    pub fn entropy_deviation(&self) -> f64 {
        256f64 / (2.0 * self.n_iterations as f64 * 2f64.ln())
        // Note that net effect of fluctuations is second-order in the per-bin deviation
    }

    pub fn report_entropies(&self, scale: f64) -> String {
        const TARGET_ENTROPY: f64 = 8.0;

        let dev0 = self.entropy_deviation();
        let thresh = scale * dev0;

        let stats =
            self.entropies()
                .into_iter()
                .enumerate()
                .map(|(idx, s)| { ( idx, s, (TARGET_ENTROPY - s) ) })
                .collect::<Vec<_>>();

        let mut lines = Vec::new();

        lines.extend(
            stats.iter()
                 .map(|(idx, s, delta)| {
                    let suss = *delta > thresh;
                    format!("{:>5} = {s:<20}{}",
                            format!("S[{idx}]"),
                            if suss { format!("{:.1}σ", (8f64 - s) / dev0) }
                            else { String::default() }) })
        );

        let (idx_max, _, delta_max) =
            stats.iter().max_by(|i0, i1| i0.2.total_cmp(&i1.2)).unwrap();
        lines.push(format!("Max@{idx_max}, delta={delta_max:.2e} vs O({dev0:.2e}); {:.3e} samples", self.n_iterations));

        lines.join("\n")
    }

    /// Compute the entropy (in bits) of an arbitrary sequence of counts
    fn entropy(counts: &[u32]) -> f64 {
        let n_total =
            counts.iter()
                  .map(|n| *n as usize)
                  .sum::<usize>() as f64;

        counts.iter()
              .cloned()
              .filter(|n| *n > 0)
              .map(|n| (n as f64) / n_total)
              .map(|p| -p * p.log2())
              .sum::<f64>()
    }
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn simple_entropy() {
        fn entropy(counts: &[u32]) -> f64 {
            HashHistograms::entropy(counts)
        }

        assert_eq!(entropy(&[]), 0.0);
        assert_eq!(entropy(&[17, 17]), 1.0);
        assert_eq!(entropy(&[5, 5, 5, 5]), 2.0);

        assert!((entropy(&[2, 3, 5]) -
                 (10f64.log2() - (2f64.log2() * 2f64 + 3f64.log2() * 3f64
                                  + 5f64.log2() * 5f64) / 10f64)).abs() < 1e-9);
    }
}
