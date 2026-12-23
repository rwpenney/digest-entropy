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
    pub fn new<H, S>(mut hasher: H, n_iterations: usize) -> Self
            where H: Digest<OutputSize=S> + digest::FixedOutputReset,
                  S: ArraySize {
        let hashlen = <H as Digest>::output_size();

        let mut byte_counts =
            (0..hashlen).map(|_| [0; 256])
                        .collect::<Vec<_>>();

        Seq128::default()
            .iter()
            .take(n_iterations)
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
            n_iterations,
            byte_counts,
        }
    }

    /// Compute entropy (in bits) of each byte in the hasher's output
    pub fn entropies(&self) -> Vec<f32> {
        self.byte_counts
            .iter()
            .map(|counts| Self::entropy(counts))
            .collect()
    }

    /// Estimate expected scale of fluctuations from perfect entropy
    pub fn entropy_deviation(&self) -> f32 {
        256f32 / self.n_iterations as f32
        // Note that net effect of fluctuations is second-order in the per-bin deviation
    }

    pub fn report_entropies(&self, prefix: &str, scale: f32) -> String {
        let dev0 = self.entropy_deviation();
        let thresh = scale * dev0;

        self.entropies()
            .into_iter()
            .enumerate()
            .map(|(idx, s)| { ( idx, s, (8f32 - s) > thresh ) })
            .map(|(idx, s, suss)| {
                format!("{prefix}{:>5} = {s:<20}{}",
                        format!("S[{idx}]"),
                        if suss { format!("{:.1}σ", (8f32 - s) / dev0) }
                        else { String::default() }) })
            .collect::<Vec<String>>()
            .join("\n")
    }

    /// Compute the entropy (in bits) of an arbitrary sequence of counts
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


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn simple_entropy() {
        fn entropy(counts: &[u32]) -> f32 {
            HashHistograms::entropy(counts)
        }

        assert_eq!(entropy(&[]), 0.0);
        assert_eq!(entropy(&[17, 17]), 1.0);
        assert_eq!(entropy(&[5, 5, 5, 5]), 2.0);

        assert!((entropy(&[2, 3, 5]) -
                 (10f32.log2() - (2f32.log2() * 2f32 + 3f32.log2() * 3f32
                                  + 5f32.log2() * 5f32) / 10f32)).abs() < 1e-6);
    }
}
