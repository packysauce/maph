use maph::pipeline::link::*;
fn main() {
    let charges = blanket_charges();
    let mut links = solve_gauss(&charges);
    let start = action(&links);
    for sweep in 1..=64 {
        relax_sweep(&mut links);
        if sweep % 8 == 0 {
            let mut vortices = 0usize;
            for i in 0..SIDE * SIDE {
                if plaquette(&links, i % SIDE, i / SIDE) != 0 {
                    vortices += 1;
                }
            }
            println!(
                "sweep {:3}: action {} vortices {}",
                sweep,
                action(&links),
                vortices
            );
        }
    }
    let _ = start;
}
