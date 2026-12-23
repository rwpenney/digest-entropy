use digest::Digest;
use hybrid_array::ArraySize;
use crate::datagen::Seq128;

/// Histogram of byte-counts derived from cryptographic hash of synthetic data
#[derive(Clone, Debug)]
pub struct HashHistograms {
    n_iterations: usize,
    byte_counts: Vec<[u32;256]>,
}

impl HashHistograms {
    pub fn new<H, S>(mut hasher: H, n: usize) -> Self
            where H: Digest<OutputSize=S> + digest::FixedOutputReset,
                  S: ArraySize {
        let hashlen = <H as Digest>::output_size();

        let mut byte_counts =
            (0..hashlen).into_iter()
                        .map(|_| [0; 256])
                        .collect::<Vec<_>>();

        Seq128::default()
            .iter()
            .take(n)
            .for_each(|buff| {
                Digest::update(&mut hasher, &buff);
                let hash = hasher.finalize_reset();

                hash.iter()
                    .enumerate()
                    .for_each(|(idx, &b)| {
                        byte_counts[idx][b as usize] += 1;
                    });
            });

        HashHistograms {
            n_iterations: n,
            byte_counts,
        }
    }

    pub fn entropies(&self) -> Vec<f32> {
        self.byte_counts
            .iter()
            .map(|counts| Self::entropy(counts))
            .collect()
    }

    fn entropy(counts: &[u32]) -> f32 {
        let n_total =
            counts.iter()
                  .map(|n| *n as usize)
                  .sum::<usize>() as f64;

        counts.iter()
              .cloned()
              .filter(|n| *n > 0)
              .map(|n| (n as f64) / n_total)
              .map(|p| -p * p.log2())
              .sum::<f64>() as f32
    }
}
