//! The workbench atlas: every torus on one screen.
//!
//! One self-contained HTML page (canvas + inlined data, no network) drawn
//! from the exact objects the crate computes:
//!
//! - the small torus: the 34 certified class masks (16 × 16), the rule 110
//!   strip on the 256-word ring, the ring itself;
//! - the blanket torus (256 × 256 = 65,536 sites): the blanket weave, the
//!   solved U(1) field (flux and matter after four sweeps), the 32² rung of
//!   the coarse ladder;
//! - the library arenas not yet on the donut: the hex 3-colouring on
//!   `Triangular<16>`, the SU(2) 24-unit lattice plaquette action on 12×12;
//! - the pipeline strip at the bottom: ring -> machine -> blanket -> gauge
//!   -> ladder with the couplings labelled.
//!
//! ```sh
//! cargo run -q -p maph-view --example atlas -- [--out PATH]
//! ```

use maph::pipeline::donut::{Machine, SIDE as DONUT_SIDE, bit, popcount, ring_step};
use maph::pipeline::link::{
    SIDE as L, action, blanket_charges, flux_distance, matter_from_blanket, matter_sweep,
    plaquette, solve_gauss,
};
use maph::pipeline::universe::blanket_derived;
use maph::search::gale_dd::parse_checkpoint_file;
use maph::structure::su2_lattice::{Su2Links, UNITS, action_of, plaquette as su2_plaquette};
use maph::structure::triangular::Triangular;

const HEX: &[u8; 16] = b"0123456789abcdef";

fn hex_digit(v: i32, max: i32) -> char {
    let q = ((v.clamp(0, max) as i64) * 15 / max.max(1) as i64) as usize;
    HEX[q] as char
}

fn main() {
    let mut out = std::env::var("ATLAS_OUT")
        .unwrap_or_else(|_| "/Users/packy/.hermes/profiles/maph/cache/scratch/atlas.html".into());
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--out" && i + 1 < args.len() {
            out = args[i + 1].clone();
            i += 2;
        } else {
            i += 1;
        }
    }

    // ---- the small torus: the 34 certified class masks --------------------
    let ckpt = std::env::var("DONUT_CHECKPOINT").unwrap_or_else(|_| {
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/bell_2244_34classes.masks"
        )
        .into()
    });
    let (scenario, _rays, masks) = parse_checkpoint_file(std::path::Path::new(&ckpt))
        .unwrap_or_else(|e| panic!("the donut checkpoint ({ckpt}): {e}"));
    let machine =
        Machine::new([scenario.0, scenario.1, scenario.2, scenario.3], masks).expect("a machine");
    let mut machine_js = String::new();
    for c in 0..machine.len() {
        let st = machine.state(c);
        machine_js.push('"');
        for cell in 0..DONUT_SIDE * DONUT_SIDE {
            machine_js.push(if bit(&st, cell) { '1' } else { '0' });
        }
        machine_js.push_str("\",");
    }
    let lit0 = popcount(&machine.state(0));
    println!(
        "machine: {} classes, class 0 has {lit0} bits lit",
        machine.len()
    );

    // ---- evolve: rule 110 on the ring from class 0 ------------------------
    let mut state = machine.state(0);
    let mut evolve_js = String::new();
    for _ in 0..96 {
        evolve_js.push('"');
        for cell in 0..DONUT_SIDE * DONUT_SIDE {
            evolve_js.push(if bit(&state, cell) { '1' } else { '0' });
        }
        evolve_js.push_str("\",");
        state = ring_step(&state);
    }

    // ---- the blanket torus: 256 x 256 -------------------------------------
    let blanket = blanket_derived();
    let mut blanket_js = String::with_capacity(L * L + 2);
    blanket_js.push('"');
    for y in 0..L {
        for x in 0..L {
            blanket_js.push(if blanket.get(y, x) { '1' } else { '0' });
        }
    }
    blanket_js.push('"');

    // ---- the solved U(1) field and its matter ------------------------------
    let charges = blanket_charges();
    let links = solve_gauss(&charges);
    let mut matter = matter_from_blanket();
    for _ in 0..4 {
        matter_sweep(&links, &mut matter);
    }
    let mut flux_js = String::with_capacity(L * L + 2);
    flux_js.push('"');
    let mut matter_js = String::with_capacity(L * L + 2);
    matter_js.push('"');
    for y in 0..L {
        for x in 0..L {
            let d = flux_distance(plaquette(&links, x, y));
            flux_js.push(hex_digit(d, 32768));
            matter_js.push(hex_digit(matter.at(x, y) as i32, 65535));
        }
    }
    flux_js.push('"');
    matter_js.push('"');
    let solved_action = action(&links);
    println!("gauge: solved field action {solved_action}");

    // ---- the ladder: 32^2 block coherence of the matter phase -------------
    const LAD: usize = 32;
    const BLOCK: usize = L / LAD;
    let mut ladder_js = String::with_capacity(LAD * LAD + 2);
    ladder_js.push('"');
    for by in 0..LAD {
        for bx in 0..LAD {
            let mut c = 0.0f64;
            let mut s = 0.0f64;
            for dy in 0..BLOCK {
                for dx in 0..BLOCK {
                    let ph = matter.at(bx * BLOCK + dx, by * BLOCK + dy) as f64 / 65536.0
                        * std::f64::consts::TAU;
                    c += ph.cos();
                    s += ph.sin();
                }
            }
            let n = (BLOCK * BLOCK) as f64;
            let coh = ((c / n).powi(2) + (s / n).powi(2)).sqrt();
            let q = (coh * 15.0).round().clamp(0.0, 15.0) as usize;
            ladder_js.push(HEX[q] as char);
        }
    }
    ladder_js.push('"');

    // ---- the library arenas ------------------------------------------------
    let mut hex_js = String::with_capacity(DONUT_SIDE * DONUT_SIDE + 2);
    hex_js.push('"');
    for y in 0..DONUT_SIDE {
        for x in 0..DONUT_SIDE {
            hex_js.push((b'0' + Triangular::<16>::colour_at(x, y)) as char);
        }
    }
    hex_js.push('"');

    const S2: usize = 12;
    let mut su2 = Su2Links::<S2>::vacuum();
    let mut s = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    for i in 0..S2 * S2 {
        su2.one[i] = UNITS[(next() % 24) as usize];
        su2.two[i] = UNITS[(next() % 24) as usize];
    }
    let mut su2_js = String::with_capacity(S2 * S2 + 2);
    su2_js.push('"');
    for y in 0..S2 {
        for x in 0..S2 {
            let a = action_of(&su2_plaquette(&su2, x, y));
            su2_js.push(hex_digit(a, 4));
        }
    }
    su2_js.push('"');
    println!(
        "library: su2 {S2}x{S2} action {}",
        maph::structure::su2_lattice::action(&su2)
    );

    // ---- the page ----------------------------------------------------------
    let data = format!(
        "const D = {{ machine: [{machine_js}] , evolve: [{evolve_js}] , blanket: {blanket_js}, flux: {flux_js}, matter: {matter_js}, ladder: {ladder_js}, hex: {hex_js}, su2: {su2_js} }};"
    );
    let page = PAGE.replace("__DATA__", &data);
    std::fs::write(&out, &page).expect("the atlas page");
    println!("wrote {out} ({} bytes)", page.len());
}

const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>maph · workbench atlas</title>
<style>
html,body{margin:0;background:#05040c;color:#d8dcff;font-family:ui-monospace,SFMono-Regular,Menlo,monospace}
#wrap{padding:12px}
canvas{display:block;max-width:100%;height:auto}
</style></head>
<body><div id="wrap"><canvas id="c" width="1720" height="1370"></canvas></div>
<script>
__DATA__

const cv = document.getElementById('c'), ctx = cv.getContext('2d');
const W = cv.width, H = cv.height;
const C = { bg:'#05040c', card:'#0d0b22', edge:'#3a2a6a', title:'#ff8cf0', ink:'#d8dcff', dim:'#8b91c9',
            gold:'#ffd479', cyan:'#7fd0ff', magenta:'#ff50d0', mint:'#8cffd0', violet:'#b79bff' };
ctx.fillStyle = C.bg; ctx.fillRect(0, 0, W, H);
ctx.textBaseline = 'top';

function rr(x, y, w, h, r) {
  ctx.beginPath();
  ctx.moveTo(x + r, y); ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r); ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r); ctx.closePath();
}
function card(x, y, w, h, title, lines) {
  ctx.fillStyle = C.card; rr(x, y, w, h, 10); ctx.fill();
  ctx.strokeStyle = C.edge; ctx.lineWidth = 1; rr(x, y, w, h, 10); ctx.stroke();
  ctx.fillStyle = C.title; ctx.font = 'bold 14px ui-monospace,Menlo,monospace';
  ctx.fillText(title, x + 14, y + 10);
  ctx.fillStyle = C.dim; ctx.font = '12px ui-monospace,Menlo,monospace';
  (lines || []).forEach((l, i) => ctx.fillText(l, x + 14, y + 30 + i * 16));
}
function stops(t, st) {
  const p = Math.max(0, Math.min(1, t)) * (st.length - 1);
  const i = Math.min(Math.floor(p), st.length - 2), f = p - i;
  const a = st[i], b = st[i + 1];
  return [a[0] + (b[0] - a[0]) * f | 0, a[1] + (b[1] - a[1]) * f | 0, a[2] + (b[2] - a[2]) * f | 0];
}
const HEAT = [[10,8,28],[58,26,128],[192,32,160],[255,212,121],[255,255,255]];
const TRI = [[255,212,121],[255,80,208],[140,255,208]];
function map_bin(ch) { return ch === '1' ? [255,212,121] : [16,14,40]; }
function map_tri(ch) { return TRI[+ch]; }
// normalised: the largest digit present becomes white, so a faint field still shows
function map_norm(str) {
  let mx = 1;
  for (const ch of str) { const v = parseInt(ch, 16); if (v > mx) mx = v; }
  return ch => stops(parseInt(ch, 16) / mx, HEAT);
}
function gridImage(cols, rows, str, map) {
  const oc = document.createElement('canvas'); oc.width = cols; oc.height = rows;
  const g = oc.getContext('2d'), id = g.createImageData(cols, rows);
  for (let i = 0; i < cols * rows; i++) {
    const c = map(str[i]);
    id.data[i*4] = c[0]; id.data[i*4+1] = c[1]; id.data[i*4+2] = c[2]; id.data[i*4+3] = 255;
  }
  g.putImageData(id, 0, 0);
  return oc;
}
function blit(img, x, y, w, h) { ctx.imageSmoothingEnabled = false; ctx.drawImage(img, x, y, w, h); }
function label(x, y, s, color, size) {
  ctx.fillStyle = color || C.dim; ctx.font = (size || 11) + 'px ui-monospace,Menlo,monospace';
  ctx.fillText(s, x, y);
}

// header
ctx.fillStyle = C.ink; ctx.font = 'bold 22px ui-monospace,Menlo,monospace';
ctx.fillText('the workbench atlas · every torus, one screen', 24, 20);
label(24, 50, 'all pictures are the exact objects the crate computes · one picture, not yet pretty', C.dim, 12);

// ---- left column: the small torus 16 x 16 ---------------------------------
card(24, 80, 500, 370, 'the machine · 16 × 16 = 256 cells · 34 certified classes', ['the 34 class masks of (2,4,2,4), one tile each · gold = lit vertex']);
D.machine.forEach((m, t) => {
  const cols = 8, cell = 48, gap = 6;
  const cx = 44 + (t % cols) * (cell + gap), cy = 114 + Math.floor(t / cols) * (cell + gap);
  blit(gridImage(16, 16, m, map_bin), cx, cy, cell, cell);
  ctx.strokeStyle = C.edge; ctx.strokeRect(cx - 0.5, cy - 0.5, cell + 1, cell + 1);
});

card(24, 470, 500, 330, 'evolve · rule 110 on the 256-word ring · 96 steps from class 0', ['each row = a generation · each column = a cell', 'rule 110 on the de Bruijn cycle B(4,4)']);
blit(gridImage(256, 96, D.evolve.join(''), map_bin), 44, 540, 460, 172);

card(24, 820, 500, 110, 'the ring · 256 words · B(4,4)', ['one 256-set, two readings: the 16×16 grid and the cycle', 'the (16,1) coil winds the ring round the torus', 'the NCA canvas is the same 16×16']);

// ---- middle column: the blanket torus 256 x 256 ----------------------------
card(572, 80, 560, 500, 'the blanket · 256 × 256 = 65,536 sites · the weave', ['16 blocks × 16 rows × 256 cols: bit = start ⊕ cumulative d', 'columns = the tape positions · blocks = the 16×16 coordinates']);
blit(gridImage(256, 256, D.blanket, map_bin), 652, 146, 400, 400);

card(572, 600, 560, 290, 'gauge · the solved U(1) field · flux · 256²', ['charges = ±1 = the blanket bits', 'links = solve_gauss(charges)', 'flux = min(phase, −phase)', 'action = Σ flux']);
blit(gridImage(256, 256, D.flux, map_norm(D.flux)), 890, 630, 220, 220);

card(572, 910, 560, 290, 'matter · phase after 4 sweeps · 256²', ['matter_from_blanket():', 'phase 0 or ½ turn from the blanket', 'matter_sweep ×4 on the solved links']);
blit(gridImage(256, 256, D.matter, map_norm(D.matter)), 890, 940, 220, 220);

// ---- right column: the ladder and the library arenas -----------------------
card(1180, 80, 516, 270, 'ladder · block coherence · 32² → 1¹', ['block circular means', 'of the matter phase', 'six rungs: 32² … 1']);
blit(gridImage(32, 32, D.ladder, map_norm(D.ladder)), 1480, 132, 196, 196);

card(1180, 370, 516, 270, 'hex chart · Triangular<16> · 3-colouring', ['every triangle: 3 colours', '3 ∤ 16 → seam twist 1']);
blit(gridImage(16, 16, D.hex, map_tri), 1480, 422, 196, 196);

card(1180, 660, 516, 270, 'SU(2) · 12 × 12 · 24 Hurwitz units · action', ['action = 2 − tr ∈ 0..4', 'seed 1 random start']);
blit(gridImage(12, 12, D.su2, map_norm(D.su2)), 1480, 712, 196, 196);

card(1180, 950, 516, 150, 'library only · not yet on the donut', ['colour · 27-group · 3 families · N×N (tests 8–24)', 'chamber · θ,E ∈ Z/65536 on the same 256² Links', 'solved field + matter live on the 256² torus,', 'not wired to the 16×16 machine except by the weave']);

// ---- the pipeline strip ----------------------------------------------------
{
  const y = 1216;
  ctx.strokeStyle = C.edge; ctx.lineWidth = 1;
  rr(24, y, 1672, 140, 10); ctx.stroke();
  ctx.fillStyle = C.title; ctx.font = 'bold 14px ui-monospace,Menlo,monospace';
  ctx.fillText('the pipeline · who feeds whom', 40, y + 10);
  const nodes = ['ring 256', 'machine 16²', 'blanket 256²', 'gauge 256²', 'ladder 32²→1'];
  const xs = [50, 310, 630, 980, 1310];
  nodes.forEach((n, i) => {
    ctx.fillStyle = C.card; rr(xs[i], y + 36, 220, 44, 8); ctx.fill();
    ctx.strokeStyle = C.edge; rr(xs[i], y + 36, 220, 44, 8); ctx.stroke();
    ctx.fillStyle = C.ink; ctx.font = 'bold 13px ui-monospace,Menlo,monospace';
    ctx.fillText(n, xs[i] + 14, y + 50);
  });
  const links = ['16×16 cells = tape', 'weave: 16² blocks × 256 cols', 'charges ±1 → solve_gauss', 'block means'];
  for (let i = 0; i < 4; i++) {
    const x1 = xs[i] + 220, x2 = xs[i + 1] - 4, yy = y + 58;
    ctx.strokeStyle = C.gold; ctx.beginPath(); ctx.moveTo(x1 + 2, yy); ctx.lineTo(x2 - 6, yy); ctx.stroke();
    ctx.beginPath(); ctx.moveTo(x2, yy); ctx.lineTo(x2 - 8, yy - 4); ctx.lineTo(x2 - 8, yy + 4); ctx.closePath(); ctx.fillStyle = C.gold; ctx.fill();
    label(x1 + 2, yy - 18, links[i], C.dim, 10);
  }
  label(40, y + 92, 'library arenas join on the lattice type, not on the data: colour (27-group, hex), SU(2) and the chamber are separate objects on their own N×N tori', C.dim, 11);
  label(40, y + 110, 'and the 16×16 machine is not coupled to the 256² gauge field except by the weave (blanket_derived → blanket_charges → solve_gauss)', C.dim, 11);
}
</script></body></html>
"#;
