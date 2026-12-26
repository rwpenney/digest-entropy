# Cryptographic hash statistics

This is an experimental application for investigating the statistical properties
of digests created by various cryptographic hash algorithms.

Cryptographic functions are provided from the RustCypto project:

  * [digest](https://docs.rs/digest/latest/digest/index.html)
  * [hashes](https://github.com/RustCrypto/hashes)

Typical usage is:

    digest-entropy -n 1000000 -a md5

This will apply an MD5 hash to one million pseudo-random 128-bit sequences,
and compute the Shannon entropy of each successive byte in the resulting hash.
Each of those entropies should be only slightly less than 8,
while the application would highlight any byte positions which has an entropy
lower than is expected given the chosen number of samples.

When one billion samples of SHA256 are analysed, a typical output is as follows:

     S[0] = 7.999999816064105
     S[1] = 7.999999811151683
     S[2] = 7.999999813706611
     S[3] = 7.999999827329038
     S[4] = 7.9999997948890265
     S[5] = 7.999999828797679
     S[6] = 7.999999813444429
     S[7] = 7.999999825387603
     S[8] = 7.999999837557738
     S[9] = 7.999999826308584
    S[10] = 7.999999837884515
    S[11] = 7.999999835898339
    S[12] = 7.9999998013188796
    S[13] = 7.9999998182964696
    S[14] = 7.999999779422626
    S[15] = 7.999999823989392
    S[16] = 7.999999823290559
    S[17] = 7.9999997996608725
    S[18] = 7.9999998158448085
    S[19] = 7.999999814985099
    S[20] = 7.999999828908509
    S[21] = 7.9999998039132025
    S[22] = 7.999999816797177
    S[23] = 7.999999814712896
    S[24] = 7.999999807021942
    S[25] = 7.9999998087298625
    S[26] = 7.999999834853324
    S[27] = 7.999999819348901
    S[28] = 7.999999773836265
    S[29] = 7.999999801113295
    S[30] = 7.999999801734289
    S[31] = 7.999999836474283
    Max@28, delta=2.26e-7 vs O(2.56e-7); 1.000e9 samples

As expected, there are no byte locations that have an entropy that deviate from 8-bits by more than one part in 4-million.

In order to assess whether the statistical properties of the hashes differ
significantly depending on the structure of the input data, one can switch
between a variety of different synthetic data sources using the `--data-generator`
command-line option. These cover cases such as:

  * 128-bit vectors with very low probability of repetition
    and quasi-random structure
  * 512-bit vectors with very low entropy, typically consisting of
    long runs of zeros or ones. This steps through all-zeros; all-ones;
    a single one or zero amongst 511 zeros or ones;
    two ones or two zeros selected amongst 510 zeros or ones; etc.
    This is essentially exploring the power-set of a 512-element array.
  * 48-bit vectors generated from a Gray code, such that successive inputs differ
    in only a single bit, with initial inputs being mostly zeros;
  * 16-bit vectors with bounded entropy, for demonstrating failure conditions


## License

All files here are shared under the [Apache-2.0](http://www.apache.org/licenses/LICENSE-2.0) license.
