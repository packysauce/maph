//! The masks as addresses: each class's tight-vertex mask read as the
//! IPv6-style CIDR decomposition — the maximal contiguous runs, each
//! run's alignment depth (how far its start sits on a power-of-two
//! boundary, the "prefix length"), the hexdump for the raw view. The
//! placement rule's raw material: the campaign's phase alphabet was read
//! from exactly this boundary data.
use maph::search::gale_dd::{HoloPolicy, walk_classes};

/// The maximal contiguous lit runs of a bit mask, as (start, len).
fn runs(mask: &[u64], total: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for v in 0..total {
        let lit = mask
            .get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false);
        if lit && start.is_none() {
            start = Some(v);
        }
        if !lit && start.is_some() {
            out.push((start.unwrap(), v - start.unwrap()));
            start = None;
        }
    }
    if let Some(s) = start {
        out.push((s, total - s));
    }
    out
}

/// The CIDR-ish rendering of one run: the alignment depth is how many
/// low bits of the start are zero — the prefix the block lives at.
fn cidr(start: usize, len: usize) -> String {
    let depth = if len == 0 {
        0
    } else {
        (len as f64).log2().floor() as u32
    };
    let aligned = start.trailing_zeros() as usize;
    let fit = depth.min(aligned as u32) as usize;
    if (1usize << depth) == len && (aligned as u32) >= depth {
        format!("[{}/{}]", start, 6 - fit) // the prefix notation at 6 bits
    } else {
        format!("[{}..{}]", start, start + len - 1)
    }
}

fn main() {
    let joined = std::env::args().skip(1).collect::<Vec<_>>().join(",");
    let eisenstein = joined.contains("eisenstein");
    let nums: Vec<usize> = joined
        .split(',')
        .filter_map(|x| x.trim().parse().ok())
        .collect();
    let (sa, oa, sb, ob) = match nums.as_slice() {
        [a, b, c, d] => (*a, *b, *c, *d),
        _ => (2, 2, 2, 4),
    };
    let report = walk_classes(sa, oa, sb, ob, 100_000, HoloPolicy::Auto, None).expect("the walk");
    let total = oa.pow(sa as u32) * ob.pow(sb as u32);
    // the Eisenstein digit order for the Bob answers: the pairs
    // (b0, b1) in {0..q}^2 are the Eisenstein-lattice points b0 + w*b1;
    // order them by their w-phase (the hexagonal cyclic order) — the
    // phase sector (b0 - b1) mod q, then b0. The dyadic layout reads
    // the same points as b0 + q*b1 — the misalignment the binary grid
    // cannot express; the Eisenstein order is the carrier's OWN base.
    let fibres_a = oa.pow(sa as u32);
    let mut display_to_vertex = Vec::with_capacity(total);
    let mut fa = 0usize;
    while fa < fibres_a {
        // the (b0, b1) pairs sorted by (phase, b0)
        let mut pairs: Vec<(usize, usize)> = Vec::new();
        for b1 in 0..ob {
            for b0 in 0..ob {
                pairs.push((b0, b1));
            }
        }
        if eisenstein {
            pairs.sort_by_key(|(b0, b1)| {
                let phase = ((*b0 as i64 + *b1 as i64).rem_euclid(ob as i64)) as usize;
                (phase, *b0)
            });
        }
        for (b0, b1) in &pairs {
            display_to_vertex.push(fa * ob * ob + b0 + ob * b1);
        }
        fa += 1;
    }
    for (ci, mask) in report.masks.iter().enumerate() {
        let class = &report.classes[ci];
        let mut perm_mask = vec![0u64; total / 64 + 1];
        for (d, &v) in display_to_vertex.iter().enumerate() {
            let lit = mask
                .get(v / 64)
                .map(|w| (w >> (v % 64)) & 1 == 1)
                .unwrap_or(false);
            if lit {
                perm_mask[d / 64] |= 1u64 << (d % 64);
            }
        }
        let mask = &perm_mask;
        let rs = runs(mask, total);
        // the route table: each run decomposed into its ALIGNED CIDR
        // blocks (the greedy a router uses for aggregation) and each
        // address printed as the dotted-quad of its answer digits
        // a0.a1.b0.b1 — the bits visible, the /N the true prefix
        let abits = (total as f64).log2().ceil() as u32;
        let decompose = |s: usize, l: usize| -> Vec<(usize, u32)> {
            let mut out = Vec::new();
            let (mut a, mut n) = (s, l);
            while n > 0 {
                let tz = a.trailing_zeros();
                let room = 63 - (n as u64).leading_zeros(); // floor(log2 n)
                let k = tz.min(room).min(abits);
                out.push((a, abits - k));
                a += 1usize << k;
                n -= 1usize << k;
            }
            out
        };
        let quad = |addr: usize| -> String {
            let a0 = (addr >> (abits - 1)) & 1;
            let a1 = (addr >> (abits - 2)) & 1;
            let rest = abits - 2;
            let half = rest / 2;
            let b0 = (addr >> half) & ((1usize << half) - 1);
            let b1 = addr & ((1usize << half) - 1);
            format!("{}.{}.{}.{}", a0, a1, b0, b1)
        };
        let mut routes: Vec<(String, u32, usize)> = Vec::new();
        for &(s, l) in &rs {
            for (a, p) in decompose(s, l) {
                routes.push((quad(a), p, 1usize << (abits - p)));
            }
        }
        let cover: usize = routes.iter().map(|r| r.2).sum();
        println!(
            "== class {} (m = {}) route table: {} routes covering {} vertices ==",
            class.id,
            class.m,
            routes.len(),
            cover
        );
        for (addr, p, n) in &routes {
            println!("  {addr}/{}   ({} addrs)", p, n);
        }
        let blocks: Vec<String> = rs.iter().map(|(s, l)| cidr(*s, *l)).collect();
        let blocks: Vec<String> = rs.iter().map(|(s, l)| cidr(*s, *l)).collect();
        println!(
            "class {} (m = {}): {} blocks: {}",
            class.id,
            class.m,
            rs.len(),
            blocks.join(" ")
        );
        // the digit-space CIDR: each run decoded into the answer digits
        // (fa = the Alice strategy, then Bob's b0, b1) and compressed —
        // the mixed-radix prefix form. In digit space every block is
        // aligned by construction: the flat index's "misaligned
        // strides" were digit-boundary phase, not misalignment.
        let mut digit_form = Vec::new();
        for &(s, l) in &rs {
            let fa0 = s / (ob * ob);
            let fa1 = (s + l - 1) / (ob * ob);
            for fa in fa0..=fa1 {
                let lo = s.max(fa * ob * ob) - fa * ob * ob;
                let hi = (s + l - 1).min((fa + 1) * ob * ob - 1) - fa * ob * ob;
                let b1lo = lo / ob;
                let b1hi = hi / ob;
                let mut parts = Vec::new();
                for b1 in b1lo..=b1hi {
                    let b0lo = if b1 == b1lo { lo % ob } else { 0 };
                    let b0hi = if b1 == b1hi { hi % ob } else { ob - 1 };
                    if b0lo == b0hi {
                        parts.push(format!("b0={}", b0lo));
                    } else {
                        parts.push(format!("b0={}..{}", b0lo, b0hi));
                    }
                    parts.push(format!("b1={}", b1));
                }
                digit_form.push(format!("fa={} {}", fa, parts.join(" ")));
            }
        }
        println!("  digits: {}", digit_form.join(" | "));
        // the hexdump: 8 bytes per line, the 64-bit space as 8 rows
        for row in 0..total / 8 {
            let mut hex = String::new();
            for byte in 0..8 {
                let v = row * 8 + byte;
                let lit = mask
                    .get(v / 64)
                    .map(|w| (w >> (v % 64)) & 1 == 1)
                    .unwrap_or(false);
                let byte_val = (0..8)
                    .filter(|b| {
                        mask.get((v + b) / 64)
                            .map(|w| (w >> ((v + b) % 64)) & 1 == 1)
                            .unwrap_or(false)
                    })
                    .fold(0u8, |acc, b| acc | (1 << b));
                let _ = lit;
                hex.push_str(&format!("{:02x} ", byte_val));
            }
            // the "ascii" column: the runs' glyph markers
            let row_start = row * 8;
            let in_run = rs.iter().any(|(s, l)| *s <= row_start && row_start < s + l);
            println!(
                "  {:04x}: {} {}",
                row_start * 8,
                hex,
                if in_run { "#" } else { "." }
            );
        }
        println!();
    }
    // the addressbook: every vertex its N-bit address in IPv6 hextet
    // typography, the classes as membership columns, the special
    // addresses (the unspecified/router ::0, the broadcast ::max)
    // flagged — the campaign's ipv6-shaped hints, made literal
    let fibres_a = oa.pow(sa as u32);
    let fibres_b = ob.pow(sb as u32);
    println!(
        "== the addressbook: {} addresses, one column per class ==",
        total
    );
    let classes_n = report.classes.len();
    let mut header = String::from("  addr      hextet  ");
    for ci in 0..classes_n {
        header.push_str(&format!("c{} ", report.classes[ci].id));
    }
    println!("{}", header.trim_end());
    for v in 0..total {
        let fa = v / fibres_b;
        let fb = v % fibres_b;
        let a0 = fa / oa;
        let a1 = fa % oa;
        let b0 = fb % ob;
        let b1 = fb / ob;
        let hextet = format!("{:04x}", v);
        let special = if v == 0 {
            " <- the router (::0)"
        } else if v == total - 1 {
            " <- the broadcast"
        } else {
            ""
        };
        let mut cols = String::new();
        for mask in &report.masks {
            let lit = mask
                .get(v / 64)
                .map(|w| (w >> (v % 64)) & 1 == 1)
                .unwrap_or(false);
            cols.push_str(if lit { " x " } else { " . " });
        }
        println!(
            "  {:04}      {}   {}{}   [a0={} a1={} b0={} b1={}]",
            v, hextet, cols, special, a0, a1, b0, b1
        );
    }
}
