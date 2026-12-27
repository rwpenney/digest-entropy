# Cryptographic hash statistics

This is an experimental application for investigating the statistical properties
of digests created by various cryptographic hash algorithms.

Cryptographic functions are provided from the RustCypto project:

  * [digest](https://docs.rs/digest/latest/digest/index.html)
  * [hashes](https://github.com/RustCrypto/hashes)

After compiling (e.g. with `cargo build --release`), typical usage is:

    digest-entropy -n 1000000 -a md5

This will apply an MD5 hash to one million pseudo-random 128-bit sequences,
and compute the Shannon entropy of each successive byte in the resulting hash.
Each of those entropies should be only slightly less than 8,
while the application would highlight any byte positions which has an entropy
lower than is expected given the chosen number of samples.

When one billion samples of SHA256 are analysed on randomized sample data,
a typical output is as follows:

     S[0] = 7.999999816064105
     S[1] = 7.999999811151683
     S[2] = 7.999999813706611
     S[3] = 7.999999827329038
     ...
    S[30] = 7.999999801734289
    S[31] = 7.999999836474283
    Max@28, delta=2.26e-7 vs O(1.85e-7); 1.000e9 samples

As expected, there are no byte locations that have an entropy that deviate from 8-bits by more than one part in 4-million.

In order to assess whether the statistical properties of the hashes differ
significantly depending on the structure of the input data, one can switch
between a variety of different synthetic data sources using the `--data-generator`
command-line option. These cover cases such as:

  * 512-bit vectors with very low entropy, typically consisting of
    long runs of zeros or ones. This steps through all-zeros; all-ones;
    a single one or zero amongst 511 zeros or ones;
    two ones or two zeros permuted amongst 510 zeros or ones; etc.
    This is essentially exploring the power-set of a 512-element array.
  * 128-bit vectors with very low probability of repetition
    and quasi-random structure
  * 48-bit vectors generated from a Gray code, such that successive inputs differ
    in only a single bit, with initial inputs being mostly zeros;
  * 16-bit vectors with bounded entropy, for demonstrating failure conditions

Using one billion samples from the "sparse" data generator, the maximum
entropy deviations (per byte) for some common crytpo hashes are as follows:

| algorithm  | 8 - entropy |
| ------     | ------ |
| blake2b512 | 2.25e-7 |
| blake2s256 | 2.20e-7 |
| md4        | 2.21e-7 |
| md5        | 2.09e-7 |
| ripemd160  | 2.28e-7 |
| ripemd320  | 2.23e-7 |
| sha1       | 2.19e-7 |
| sha256     | 2.27e-7 |
| sha512     | 2.16e-7 |
| sha3-256   | 2.28e-7 |
| whirlpool  | 2.17e-7 |

Theoretically, assuming Poisson-like statistics, one would expect these
deviations to be about 1.85e-7 on this sample size.


## License

All files here are shared under the [Apache-2.0](http://www.apache.org/licenses/LICENSE-2.0) license.
