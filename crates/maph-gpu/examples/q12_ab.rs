//! The q12 giant-cut A/B: regen_sweep on (2,2,2,12), bounded to the
//! cuts past the ray explosion (step 409 materialized 9,941,399 rays —
//! the first pools big enough to test the crossover the walked rungs
//! never reached). The probe's grinding step-410 is the CPU baseline;
//! this sweep is the GPU side's chance.
fn main() {
    match maph_gpu::regen_sweep(2, 2, 2, 12, Some(412)) {
        Ok(reports) => {
            for r in &reports {
                println!(
                    "cut {}: pos {} x neg {}, the candidates {}, the CPU {:.0} ms, the GPU {:.0} ms, the sets equal: {}, the count-only: {}",
                    r.cut,
                    r.pos,
                    r.neg,
                    r.candidates,
                    r.cpu_ms,
                    r.gpu_ms,
                    r.sets_equal,
                    r.count_only
                );
            }
        }
        Err(e) => {
            eprintln!("the q12 A/B failed: {e}");
            std::process::exit(1);
        }
    }
}
