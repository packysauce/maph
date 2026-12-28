# The explosion dedup spike — the fruit-sizing receipts

The (2,2,2,12) walk's step-409 explosion pool (the shuffle-0 ladder
attempt's 9,941,399-ray materialization, the cut whose screen took
817.5 GPU-seconds in the v1 walk over 10,880,316,164 candidate pairs
with 6,422,276 adjacent) was dumped via the cap trick and censused.
Instrument: `crates/maph/examples/explosion_dedup_spike.rs` (probe /
dump / census modes). Dump: `/private/tmp/q12_explosion_pool/`
(9,941,399 rows x 9 words, 715MB, holo words asserted zero; the dump
err log's per-step ray counts match the live walk log's shuffle-0
attempt 408/408 steps — the pool is byte-for-byte the walk's own
materialization).

## 1. The exact duplicate census: ZERO duplicates

`CENSUS count=9941399 distinct=9941399 duplicates=0 dup_frac=0.000000
max_mult=1` — every one of the 9,941,399 support masks is
byte-distinct. The content-hash dedup fruit is DEAD: dedup alone
collapses nothing, and the 10.88B-pair screen input cannot shrink by
dedup (the 6,422,276 adjacent yield stands on all-distinct inputs).

## 2. The orbit sample: the collapse is local-twin, not bulk

|G| = 3,671,080,524,840,960,000 (26 generators, Schreier-Sims). The
random-word ladder over the walk's own generators (200 rays x 2000
elements per word cap, membership binary-searched in the pool):

| max_word | self_hits | other_hits | other/self |
|---|---|---|---|
| 4   | 28,963 | 21,143 | 0.730 |
| 12  | 10,064 |  8,372 | 0.832 |
| 40  |  4,303 |  3,870 | 0.899 |
| 100 |  1,284 |    913 | 0.711 |
| 400 |     74 |     20 | 0.270 |
| 1000 |    239 |     18 | 0.075 |

The default word cap (12) reading — other/self = 0.83, i.e. the
pool-members-per-orbit k ~ 1.8 and a ~2x fold collapse — is a
SHORT-WORD ARTIFACT: as the words lengthen toward uniform group
elements the co-membership rate collapses (0.046 -> 0.0006 hit rate,
other/self -> 0.075). The pool is NOT G-stable; its orbits under G
are effectively empty of other pool members at mixing scale. What
the short words find is a local-twin structure: single/near
generator words (the per-setting answer relabels) map ~0.7-0.9
self-hits' worth of rays to one other pool member each. The honest
collapse bound: ~1.1x (near-uniform reading) to at most ~2x
(short-word local twins), versus the >50%-collapsible bar the fruit
needed.

## 3. The verdict: the fruit is SMALL — killed honestly

- Dedup-only: 0% duplicates — dead on arrival.
- Orbit-fold: the pool shrinks at most ~2x and plausibly ~1.1x, and
  the canonicalization machinery to measure/realize even that is a
  Schreier-tree project over a 3.67e18-element group with 26
  generators. At the optimistic 2x, the 10.88B-pair screen drops to
  ~2.7B pairs (~205s at the v1 GPU rate) — but only IF the local-twin
  structure is bulk, which the ladder says it is not. The 817.5s
  monster cut stays; the orbit-fold instrument is not justified.

## 4. The reconciliation note

The delegation context's "12.7B-pair screen, 356K adjacent" receipt
is v1 attempt 2's step-426 cut (`dd: gpu step 426/507
pairs=12765448772 adjacent=356660 gpu=525.5s`), a different explosion
from the step-409 one censused here (both live in the ladder; the
step-409 cut of the shuffle-0 attempt is the 10.88B/6.42M/817.5s
one).

## 5. The scoping caveats

- One rung, one attempt: the dump is the shuffle-0 attempt's step-409
  pool (the one that carried the 817.5s v1 screen). The ladder's
  other attempts (natural order, shuffle-1..) have different
  intermediates — not censused.
- The census is on the SUPPORT MASKS (the screen's own adjacency
  inputs); same-mask/different-i128-coords value duplicates are not
  ruled out (the 91.5GB exact pool was not dumped). The walk's final
  `seen` dedup is downstream and unaffected either way.
- The orbit probe samples random generator WORDS, not uniform group
  elements; the ladder (word cap 4..1000) is the bias control, and
  the near-uniform end (400/1000) has small counts (20/18 other
  hits) — the ~1.1x reading carries that noise bar.
- The q8 fallback (dumping the q8 rung's largest intermediate and
  estimating q12 from it) was not needed: the full q12 dump ran in
  242s nice'd under `taskpolicy -c utility` beside the live v2 walk.
