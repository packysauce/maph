//! Probe: where does the blanket lose windows? Checks (1) the strip's
//! 4x3 coral-slice injectivity and (2) the starting-colour constraints
//! per strip row.

use maph::de_bruijn::de_bruijn_sequence;

fn main() {
    let inner: Vec<bool> = de_bruijn_sequence::<2, 4>()
        .iter()
        .map(|word| (word >> 3) & 1 == 1)
        .collect();
    let base_windows = de_bruijn_sequence::<16, 2>();
    let base_steps: Vec<u16> = base_windows.iter().map(|word| word >> 4).collect();

    let rot_table: Vec<u16> = (0..16)
        .map(|s| {
            (0..16).fold(0u16, |acc, h| {
                acc | ((inner[(h + s) % 16] as u16) << (15 - h))
            })
        })
        .collect();

    // deterministic shuffle, same as blanket()
    let mut seed: u64 = 0x2424;
    let mut lcg = move || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        seed >> 33
    };
    let mut steps = base_steps.clone();
    let mut attempts = 0u32;
    'search: for _attempt in 0..2_000_000 {
        attempts += 1;
        let mut perm: Vec<u16> = (0..16).collect();
        for i in (1..16).rev() {
            let j = (lcg() % (i as u64 + 1)) as usize;
            perm.swap(i, j);
        }
        let shuffled: Vec<u16> = base_steps.iter().map(|s| perm[*s as usize]).collect();
        let mut rots = Vec::with_capacity(256);
        let mut shift = 0usize;
        for step in &shuffled {
            rots.push(shift);
            shift = (shift + *step as usize) % 16;
        }
        let mut parity = [0u8; 16];
        for j in 0..256 {
            let change = rot_table[rots[j]] ^ rot_table[rots[(j + 1) % 256]];
            for h in 0..16 {
                parity[h] ^= ((change >> (15 - h)) & 1) as u8;
            }
        }
        if parity.iter().all(|&p| p == 0) {
            steps = shuffled;
            break 'search;
        }
    }
    println!("parity found after {attempts} shuffles");

    let mut rots = Vec::with_capacity(256);
    let mut shift = 0usize;
    for step in &steps {
        rots.push(shift);
        shift = (shift + *step as usize) % 16;
    }
    let coral = |h: usize, c: usize| -> bool {
        (rot_table[rots[c]] ^ rot_table[rots[(c + 1) % 256]]) & (1 << (15 - h)) != 0
    };

    // (1) the strip's 4x3 coral slices: how many of the 4096 are distinct?
    let mut seen = std::collections::HashSet::new();
    for h in 0..16 {
        for c in 0..256 {
            let mut key: u16 = 0;
            for dy in 0..4 {
                for dx in 0..3 {
                    key <<= 1;
                    if coral((h + dy) % 16, (c + dx) % 256) {
                        key |= 1;
                    }
                }
            }
            seen.insert(key);
        }
    }
    println!("coral slices: {} distinct / 4096", seen.len());

    // (2) the naive tape-overlap starting colours: violations per h
    let tape_word = |b: usize| -> [bool; 4] {
        [
            inner[b % 16],
            inner[(b + 1) % 16],
            inner[(b + 2) % 16],
            inner[(b + 3) % 16],
        ]
    };
    let mut x = vec![[false; 16]; 16]; // X[b][h]
    for b in 0..16 {
        let word = tape_word(b);
        for h in 0..16 {
            x[b][h] = word[h % 4];
        }
    }
    for h in 0..16 {
        let mut words = std::collections::HashSet::new();
        for b in 0..16 {
            let w = (0..4).fold(0u16, |acc, i| {
                let hb = (h + i) % 16;
                let bb = if h + i < 16 { b } else { (b + 1) % 16 };
                acc << 1 | x[bb][hb] as u16
            });
            words.insert(w);
        }
        println!("h={h:2}: {}/16 distinct starting words", words.len());
    }
}
