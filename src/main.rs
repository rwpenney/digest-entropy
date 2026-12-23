use digest_entropy::datagen::Seq128;

fn main() {
    let mut seq = Seq128::default();

    for _ in 0..16 {
        let buff = seq.step();
        let hex = buff.iter()
                      .map(|b| format!("{b:02x}"))
                      .collect::<Vec<_>>()
                      .join("");
        println!("{}", hex);
    }
}
