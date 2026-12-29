use maph::pipeline::nca::MultiNca;
fn main() {
    let (nca, _) = MultiNca::from_preset("worms").unwrap();
    let module = nca.wgsl_module(256);
    for (i, line) in module.lines().take(24).enumerate() {
        println!("{:3} | {}", i, line);
    }
}
