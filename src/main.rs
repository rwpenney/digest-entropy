use digest_entropy::{
    datagen::Seq128,
    stats::HashHistograms };

fn main() {
    use sha1::Digest;

    let mut seq = Seq128::default();

    seq.iter()
       .take(16)
       .map(|v| v.iter()
                 .map(|b| format!("{b:02x}"))
                 .collect::<Vec<_>>()
                 .join(""))
       .for_each(|hex| println!("{}", hex));

    let h0 = HashHistograms::new(sha1::Sha1::new(), 1<<20);
    //println!("Counts: {:?}", h0);
    println!("Entropies: {:?}", h0.entropies());
}
