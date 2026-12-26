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

use digest::Digest;
use digest_entropy::{
    datagen::{ DataGenerator, DataIterator },
    stats::HashHistograms };

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
enum DigestAlgo {
    Blake2b512,
    Blake2s256,
    Md2,
    Md4,
    Md5,
    Ripemd160,
    Ripemd320,
    Sha1,
    Sha256,
    Sha512,
    Sha3_256,
    Whirlpool,
}

impl DigestAlgo {
    pub fn init(&self) -> Box<dyn digest::DynDigest> {
        use DigestAlgo::*;

        match self {
            Blake2b512 =>
                Box::new(blake2::Blake2b512::new()),
            Blake2s256 =>
                Box::new(blake2::Blake2s256::new()),
            Md2 =>
                Box::new(md2::Md2::new()),
            Md4 =>
                Box::new(md4::Md4::new()),
            Md5 =>
                Box::new(md5::Md5::new()),
            Ripemd160 =>
                Box::new(ripemd::Ripemd160::new()),
            Ripemd320 =>
                Box::new(ripemd::Ripemd320::new()),
            Sha1 =>
                Box::new(sha1::Sha1::new()),
            Sha256 =>
                Box::new(sha2::Sha256::new()),
            Sha512 =>
                Box::new(sha2::Sha512::new()),
            Sha3_256 =>
                Box::new(sha3::Sha3_256::new()),
            Whirlpool =>
                Box::new(whirlpool::Whirlpool::new()),
        }
    }
}


#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
enum DataGen {
    Gray48,
    Seq16,
    Seq128,
    Sparse,
}

impl DataGen {
    pub fn init(&self) -> DataIterator {
        use DataGen::*;
        use digest_entropy::datagen;

        match self {
            Gray48 => datagen::Gray48::default().iter(),
            Seq16 => datagen::Seq16::default().iter(),
            Seq128 => datagen::Seq128::default().iter(),
            Sparse => datagen::Sparse::default().iter(),
        }
    }
}


#[derive(clap::Parser)]
#[command(version)]
struct Cli {
    /// Number of hash sampls
    #[arg(short='n', long, default_value_t=100000)]
    n_samples: usize,

    /// Hashing algorithm
    #[arg(short='a', long, value_enum, default_value_t=DigestAlgo::Sha1)]
    algorithm: DigestAlgo,

    /// Input data generator
    #[arg(short='g', long, value_enum, default_value_t=DataGen::Seq128)]
    data_generator: DataGen,
}


fn main() {
    use clap::Parser;

    let opts = Cli::parse();

    let algo = opts.algorithm.init();
    let dgen = opts.data_generator.init();
    let stats = HashHistograms::new(algo, dgen, opts.n_samples);
    println!("{}", stats.report_entropies(2.0));
}
