use digest_entropy::{
    stats::HashHistograms };

#[derive(clap::Parser)]
#[command(version)]
struct Cli {
    /// Number of hash sampls
    #[arg(short='n', long, default_value_t=1000)]
    n_samples: usize,
}


fn main() {
    use clap::Parser;
    use sha1::Digest;

    let opts = Cli::parse();

    let h0 = HashHistograms::new(sha1::Sha1::new(), opts.n_samples);
    //println!("Counts: {:?}", h0);
    println!("{}", h0.report_entropies("", 2.0));
}
