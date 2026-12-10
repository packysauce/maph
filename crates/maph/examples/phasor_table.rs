//! The rotation table, printed and written as a memory image.
//!
//! ```sh
//! cargo run --example phasor_table                       # the bound and a few rows
//! cargo run --example phasor_table -- --check            # the f64 oracle, and the headroom
//! cargo run --example phasor_table -- --mif /tmp/phasor  # writes phasor-re.mif and phasor-im.mif
//! ```
//!
//! The table is `e^(-i delta ln n)` for `n` from one to `--terms`, in the fixed scale of
//! [`maph::phasor`]. Every entry carries the bound it was computed to; the table's own bound is the
//! worst row's, and it is the number a machine's error wire would carry.

use maph::fix::Fix;
use maph::phasor::{FRAC, QUARTER, TARGET, Table, rotations};

fn main() {
    let mut terms = 64usize;
    let mut delta_bits = QUARTER.bits();
    let mut check = false;
    let mut mif: Option<String> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--terms" => terms = args.next().and_then(|v| v.parse().ok()).unwrap_or(64),
            "--delta-bits" => {
                delta_bits = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(delta_bits)
            }
            "--check" => check = true,
            "--mif" => mif = args.next(),
            other => {
                eprintln!("unknown argument `{other}`");
                std::process::exit(2);
            }
        }
    }

    let delta = Fix::<FRAC>::from_bits(delta_bits);
    let table: Table<64> = rotations::<64>(delta, Fix::from_bits(0));

    println!("terms      {terms}");
    println!("scale      2^-{FRAC}");
    println!(
        "delta      {} bits = {:.6} rad (one step per unit of ln)",
        delta_bits,
        delta.to_f64()
    );
    println!(
        "bound      {} bits = 2^{:.1} = {:.3e}",
        table.bound.bits(),
        (table.bound.bits() as f64).log2() - FRAC as f64,
        table.bound.to_f64()
    );
    println!(
        "machine    {} bits = 2^-17, half a unit of 18 bits",
        TARGET.bits()
    );

    let worst = table
        .error
        .iter()
        .enumerate()
        .max_by_key(|(_, error)| error.bits())
        .map(|(at, error)| (at + 1, error.bits()))
        .expect("a table has rows");
    println!("worst row  n = {}, bound {} bits", worst.0, worst.1);

    println!("\n  n   re bits     im bits   bound bits");
    for n in [1usize, 2, 3, 4, 5, 8, 16, 32, 64] {
        if n > terms || n > 64 {
            continue;
        }
        let at = n - 1;
        println!(
            "{n:>3}   {:>10}  {:>10}  {:>10}",
            table.re[at].bits(),
            table.im[at].bits(),
            table.error[at].bits()
        );
    }

    if check {
        let mut ratio = 0.0f64;
        for n in 1..=terms.min(64) {
            let at = n - 1;
            let theta = delta.to_f64() * (n as f64).ln();
            let (sin, cos) = (-theta).sin_cos();
            let error = ((table.re[at].to_f64() - cos).powi(2)
                + (table.im[at].to_f64() - sin).powi(2))
            .sqrt();
            ratio = ratio.max(error / table.error[at].to_f64());
        }
        println!(
            "\ncheck      the worst row uses {:.1}% of its bound",
            100.0 * ratio
        );
        if ratio > 1.0 {
            eprintln!("the bound is wrong: a row is outside it");
            std::process::exit(1);
        }
    }

    if let Some(prefix) = mif {
        let re = format!("{prefix}-re.mif");
        let im = format!("{prefix}-im.mif");
        let (re_image, re_clamped) = memory_image(&table.re, terms);
        let (im_image, im_clamped) = memory_image(&table.im, terms);
        std::fs::write(&re, re_image).expect("write the real bank");
        std::fs::write(&im, im_image).expect("write the imaginary bank");
        println!("\nwrote      {re}\nwrote      {im}");
        if re_clamped + im_clamped > 0 {
            // +1 has no representation in an eighteen-bit signed fraction: the range is [-1, 1).
            // The clamp is one quantum, 2^-17, which is exactly the bound the table was built for.
            println!(
                "note       {re_clamped} + {im_clamped} entries clamped to +1 - 2^-17 (the range is [-1, 1))"
            );
        }
    }
}

/// A Quartus memory image: `width` eighteen, two's complement, one entry per row.
///
/// The scale is Q1.17, because the machine stores eighteen-bit phasors. `+1` is outside that range,
/// so it is clamped to the largest representable value, and the count is returned rather than hidden.
fn memory_image(bank: &[Fix<FRAC>], terms: usize) -> (String, usize) {
    let depth = terms.min(bank.len());
    let mut clamped = 0usize;
    let mut out = String::with_capacity(depth * 8 + 64);
    out.push_str(&format!("DEPTH = {depth};\n"));
    out.push_str("WIDTH = 18;\n");
    out.push_str("ADDRESS_RADIX = HEX;\n");
    out.push_str("DATA_RADIX = HEX;\n");
    out.push_str("CONTENT BEGIN\n");
    for (at, value) in bank.iter().take(depth).enumerate() {
        let wide = value.bits() >> (FRAC - 17);
        let field = wide.clamp(-(1 << 17), (1 << 17) - 1);
        if field != wide {
            clamped += 1;
        }
        let two_s_complement = field & 0x3_ffff;
        out.push_str(&format!("{at:X} : {two_s_complement:05X};\n"));
    }
    out.push_str("END;\n");
    (out, clamped)
}
