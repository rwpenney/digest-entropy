pub mod combinations;
pub mod datagen;
pub mod stats;


pub fn bytes_to_hex(arr: &[u8]) -> String {
    arr.iter()
       .map(|b| format!("{:02x}", b))
       .collect::<Vec<_>>()
       .join("")
}


#[cfg(test)]
mod test {
    use super::*;
    use digest::Digest;

    #[test]
    fn hex_format() {
        assert_eq!(bytes_to_hex(&[]), "");

        assert_eq!(bytes_to_hex(&[7, 11, 13, 17, 19]), "070b0d1113");
        assert_eq!(bytes_to_hex(&[0xe6, 0x58, 0xf4, 0x6b, 0x1c, 0x0d, 0xf7]),
                   "e658f46b1c0df7");
    }

    #[test]
    fn algorithms() {
        const MSG: &str = "Whereas recognition of the inherent dignity and of the equal and inalienable rights of all members of the human family is the foundation of freedom, justice and peace in the world,";
        fn hash<H: digest::DynDigest>(mut h: H) -> String {
            h.update(MSG.as_bytes());
            bytes_to_hex(&h.finalize_reset())
        }

        // "Correct" results derived via md5sum/sha1sum/etc. from GNU coreutils
        assert_eq!(hash(md5::Md5::new()),
                   "14465b0877147ce798abc584cb942b43");
        assert_eq!(hash(sha1::Sha1::new()),
                   "d09359ca8e88b1ea11d8a28ace4a77aff325d3ef");
        assert_eq!(hash(sha2::Sha256::new()),
                   "34f9112d695418b8458c7020a372e7525897b449e5a406d8dc23d77617fedc1e");
        assert_eq!(hash(sha2::Sha512::new()),
                   "00db19bbf824ee9eadaac8cf0a5c34b56654a5c335653f37567be829d5b59b29a85f2afe6eab087038ae54b717a6f4342f50e28580c1963e2f648c06781de85d");

        // "Correct" results derived via openssl-dgst
        assert_eq!(hash(blake2::Blake2b512::new()),
                   "d70d6b1a8329250099d93acf35e675e15998bf4093769c0df1de2976c1c095457c7f663342001884becd5a8eeece629a4693a2018ee0113235a44039b54ad204");
        assert_eq!(hash(blake2::Blake2s256::new()),
                   "01b900a692150ad225a17825e4080d464b583d08a52c93905a7d41689b0a7b44");
        assert_eq!(hash(ripemd::Ripemd160::new()),
                   "baeba06387b0bc89685e407f6cec85f62af2d426");
    }
}
