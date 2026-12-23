use digest::Digest;
use digest_entropy::{
    stats::HashHistograms };

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
enum DigestAlgo {
    Md5,
    Sha1,
    Sha256,
    Sha512,
    Sha3_256,
}

impl DigestAlgo {
    pub fn init(&self) -> Box<dyn digest::DynDigest> {
        use DigestAlgo::*;

        match self {
            Md5 =>
                Box::new(md5::Md5::new()),
            Sha1 =>
                Box::new(sha1::Sha1::new()),
            Sha256 =>
                Box::new(sha2::Sha256::new()),
            Sha512 =>
                Box::new(sha2::Sha512::new()),
            Sha3_256 =>
                Box::new(sha3::Sha3_256::new()),
        }
    }
}

#[derive(clap::Parser)]
#[command(version)]
struct Cli {
    /// Number of hash sampls
    #[arg(short='n', long, default_value_t=1000)]
    n_samples: usize,

    /// Hashing algorithm
    #[arg(short='a', long, value_enum, default_value_t=DigestAlgo::Sha1)]
    algorithm: DigestAlgo,
}


fn main() {
    use clap::Parser;

    let opts = Cli::parse();

    let algo = opts.algorithm.init();
    let stats = HashHistograms::new(algo, opts.n_samples);
    println!("{}", stats.report_entropies("", 2.0));
}
