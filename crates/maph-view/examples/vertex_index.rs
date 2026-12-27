//! The Index page: the addressbook's names made addressable. A class
//! vertex is a SET of v-addresses, so its IPv6 name is not one
//! address but a prefix list: the mask's maximal contiguous runs as
//! start/prefix pairs (the CIDR decomposition mask_addr renders).
//! The run-list reconstructs the mask bit-for-bit — the uniqueness is
//! structural, not hashed — so Index can hand the vertex back:
//! machine[c] by position, machine[&name] by address. The census:
//! 34 names, 34 distinct, the popcount inventory checked against the
//! banked m-table, and the known instructions re-read through Index.
use maph::search::gale_dd::parse_checkpoint_file;
use std::collections::HashMap;

/// The vertex's name: the mask's maximal contiguous lit runs, each as
/// (start, len). Lossless: the runs tile the mask exactly.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
struct VertexAddr(Vec<(u16, u16)>);

impl VertexAddr {
    fn of(mask: &[u64], total: usize) -> Self {
        let mut runs = Vec::new();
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
                runs.push((start.unwrap() as u16, (v - start.unwrap()) as u16));
                start = None;
            }
        }
        if let Some(s) = start {
            runs.push((s as u16, (total - s) as u16));
        }
        Self(runs)
    }
    /// The IPv6 prefix-list typography: each run as start/len.
    fn render(&self) -> String {
        self.0
            .iter()
            .map(|(s, l)| format!("{}/{}", s, l))
            .collect::<Vec<_>>()
            .join(",")
    }
}

/// The certified machine: the checkpoint's classes, exact-size,
/// addressable by position and by name. The trait ladder: iter
/// (the censuses walk it), ExactSize (len = 34), Index (both keys).
struct Machine {
    masks: Vec<Vec<u64>>,
    by_name: HashMap<VertexAddr, usize>,
}

impl Machine {
    fn load(masks: Vec<Vec<u64>>) -> Self {
        let total = masks.first().map(|m| m.len() * 64).unwrap_or(0);
        let mut by_name = HashMap::new();
        for (c, mask) in masks.iter().enumerate() {
            by_name.insert(VertexAddr::of(mask, total), c);
        }
        Self { masks, by_name }
    }
    fn len(&self) -> usize {
        self.masks.len()
    }
    fn addr(&self, c: usize) -> VertexAddr {
        VertexAddr::of(&self.masks[c], self.masks[c].len() * 64)
    }
    /// The instruction from one vertex to another: the XOR.
    fn instruction(&self, from: usize, to: usize) -> usize {
        self.masks[from]
            .iter()
            .zip(self.masks[to].iter())
            .map(|(a, b)| (a ^ b).count_ones() as usize)
            .sum()
    }
}

impl std::ops::Index<usize> for Machine {
    type Output = [u64];
    fn index(&self, c: usize) -> &[u64] {
        &self.masks[c]
    }
}

impl std::ops::Index<&VertexAddr> for Machine {
    type Output = [u64];
    fn index(&self, name: &VertexAddr) -> &[u64] {
        &self.masks[self.by_name[name]]
    }
}

fn popcount(mask: &[u64]) -> usize {
    mask.iter().map(|w| w.count_ones() as usize).sum()
}

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let machine = Machine::load(masks);

    println!("== the Index page: the classes by position and by name ==");
    println!("  len() = {} (the ExactSize rung)", machine.len());

    // the uniqueness census: 34 names, 34 distinct
    let names: Vec<VertexAddr> = (0..machine.len()).map(|c| machine.addr(c)).collect();
    let distinct: std::collections::HashSet<&VertexAddr> = names.iter().collect();
    println!(
        "  the names: {} computed, {} distinct — the uniqueness {}",
        names.len(),
        distinct.len(),
        if distinct.len() == names.len() {
            "HOLDS (the run-list is lossless)"
        } else {
            "FAILS — two masks share a name?!"
        }
    );

    // the m-table check: the popcount inventory, verified from the
    // checkpoint (distrusting memory — the table either matches or
    // the example says so)
    let m_table = [
        82usize, 81, 160, 104, 75, 128, 144, 128, 72, 72, 56, 82, 72, 64, 58, 240, 160, 96, 96,
        104, 105, 55, 128, 128, 76, 60, 89, 80, 88, 56, 64, 68, 91, 112,
    ];
    let agree = (0..machine.len())
        .filter(|&c| popcount(&machine[c]) == m_table[c])
        .count();
    println!(
        "  the m-table: {}/34 popcounts agree — {}",
        agree,
        if agree == 34 {
            "the banked inventory verified live"
        } else {
            "MEMORY VS CHECKPOINT DISAGREE — read the truth above"
        }
    );

    // the by-name lookups: the noble gas, the gateway, the oddball
    for c in [15usize, 16, 27] {
        let name = machine.addr(c);
        let got = &machine[&name];
        println!(
            "  machine[&\"{}\"] -> the class m{} ({} runs) — position Index: m{}",
            name.render(),
            popcount(got),
            name.0.len(),
            popcount(&machine[c])
        );
    }

    // the round-trip: every name resolves back to its own class
    let round = (0..machine.len())
        .filter(|&c| {
            let name = machine.addr(c);
            popcount(&machine[&name]) == popcount(&machine[c])
        })
        .count();
    println!("  the name round-trips: {}/34", round);

    // the instructions, re-read through Index: the debugger's
    // receipts (c0 -> c9 = 22 bits; c2 -> c16 = 24 cells)
    println!(
        "  the instruction machine[0] -> machine[9]: {} bits (the debugger's 22)",
        machine.instruction(0, 9)
    );
    println!(
        "  the instruction machine[2] -> machine[16]: {} cells (the fork's 24)",
        machine.instruction(2, 16)
    );

    // a name in full, for the typography: the noble gas's prefix list
    let c15 = machine.addr(15);
    println!("  the noble gas's name: {}", c15.render());
}
