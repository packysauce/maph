use maph::de_bruijn::de_bruijn_sequence;
fn main() {
    let tape: Vec<u16> = de_bruijn_sequence::<2, 4>()
        .iter()
        .map(|w| w >> 3)
        .collect();
    let v: u32 = tape.iter().fold(0u32, |a, b| (a << 1) | (*b as u32));
    println!("INNER={:016b}", v);
    let steps: Vec<u16> = de_bruijn_sequence::<16, 2>()
        .iter()
        .map(|w| w >> 4)
        .collect();
    let s: String = steps
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join(",");
    println!("STEPS={}", s);
}
