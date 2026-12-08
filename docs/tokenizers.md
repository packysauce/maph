# 🔤 sensitive dependence on initial conditions, and the tokenizer

The question that produced this page: *chaos theory says a butterfly can cause a tornado. An AI tokenizer
turns one extra character into a different subsequence of ids. Is a tokenizer chaotic?*

Short answer: **the phrase is ungrammatical here, and the three things it was reaching for are integers.**
Everything below was measured with `tiktoken` 0.14.0 against `gpt2`, `cl100k_base` and `o200k_base` on
2026-12-08. The recipe is [at the bottom](#-reproduce).

## 🌪 chaos needs a map with an orbit

Devaney's definition asks for a map `f: X → X` on a metric space that is topologically transitive, has dense
periodic points, and is sensitive to initial conditions. Banks, Brooks, Cairns, Davis and Stacey showed the third
follows from the first two, for spaces without isolated points (`10.1080/00029890.1992.11995856`).

A tokenizer fails the typing, not the conditions. It is a total function `Σ* → V*`, evaluated once per string.
There is no `X → X`, no orbit, no second iterate, so no Lyapunov exponent and no attractor. Asking whether a
tokenizer is chaotic is asking a question of the wrong type.

What it has instead is a **step function on a graph**, and three integers describe it completely.

## 🪜 one: the period is a declared constant

Repeat a unit `n` times and count the tokens. The result is piecewise constant, and where it steps is readable
from the tokenizer's own source.

| encoding | numeric cap | digit step | 12 spaces | 7 × `a` | 8 × `a` | append invalidates a non-last token | a substitution changes the count |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `gpt2` | `\p{N}++` | +1 every **4** | 12 | 2 | 2 | **2 / 243** | 80 / 81 |
| `cl100k_base` | `\p{N}{1,3}` | +1 every **3** | 1 | 2 | 1 | **14 / 243** | 77 / 81 |
| `o200k_base` | `\p{N}{1,3}` | +1 every **3** | 1 | 2 | 1 | **7 / 243** | 78 / 81 |

The phenomenon has a refereed name. Chai, Fang, Peng and Li call it *the curse of tokenization*, and measure
that scaling the model mitigates it without removing the bias (Findings of EMNLP 2024,
`10.18653/v1/2024.findings-emnlp.86`). What they name, this page counts.

The digit ladder is the cleanest case. `cl100k_base` and `o200k_base` pre-tokenize numeric runs with
`\p{N}{1,3}`, so a run is cut into three-character chunks *before any merge runs*, and the token count steps
every three. `gpt2` has `\p{N}++`, unbounded, and its step is four because four digits is the longest numeric
merge its vocabulary holds. Read from the source, measured, and the two agree. **The period is not emergent.**

The same table holds the opposite behaviour. `cl100k_base` encodes twelve spaces as **one** token; it stays at
one until 81 spaces, then oscillates between one and two, drops back to one at exactly 128 spaces, and reaches
three by 300. `gpt2`, which has no long-whitespace merges, charges one token per space. So a tokenizer has
directions with period 3, period 4, and a staircase nobody wrote down.

And in `cl100k_base` and `o200k_base` the count is **not monotone**: seven `a`s cost two tokens, eight cost
one. Adding text can remove a token.

## 🔀 two: the frontier recedes, by a measured amount

The folk claim is "one character can change every token after it". What is true is narrower and stranger.

| encoding | `T("abaa")` | `T("abaab")` |
| --- | --- | --- |
| `gpt2` | `['ab', 'aa']` | `['aba', 'ab']` |
| `cl100k_base` | `['ab', 'aa']` | `['aba', 'ab']` |
| `o200k_base` | `['abaa']` | `['abaab']` |

One appended `b` replaced **both** tokens in two encodings. The third encodes `abaa` as a single token, so the
last token *is* the whole string and the check has nothing left to protect. The witness is a property of a
(vocabulary, pre-tokenizer) pair, not of BPE in the abstract.

The mechanism is not mysterious and is not chaos. Standard BPE does not scan left to right: it collects every
adjacent pair in the chunk, merges the one with the lowest rank, and repeats. The choice set is global, so an
appended byte changes it. In `abaa` the pairs are `ab` (rank 397), `ba` (7012) and `aa` (7252); after `ab`
merges, `aa` beats `aba` (15498) and wins. In `abaab` the second `ab` binds the `a` that would have formed
`aa`, so `ab` + `a` -> `aba` wins instead. A byte at the end deleted a pair and promoted a different merge at
the front. Replaying the rule reproduces `tiktoken` on the witness exactly.

How far back it reaches, over 4180 appends to 44 words (35 printable bytes each):

| encoding | nothing lost | 1 token lost | 2 lost | 3 lost | worst witness |
| --- | --- | --- | --- | --- | --- |
| `gpt2` | 3278 (78%) | 761 (18%) | 139 (3%) | 2 (0.05%) | `thequickbrownfoxjumpsoverthelazydog` + `e`: last **3** tokens replaced |
| `cl100k_base` | 3420 (82%) | 548 (13%) | 212 (5%) | 0 | `abaaabaa…` + `b`: last 2 replaced |
| `o200k_base` | 3353 (80%) | 527 (13%) | 300 (7%) | 0 | two-token tail replaced |

So the honest invariant is a **recession depth**, and it is a small distribution, not an exponent. Most appends
cost nothing; about one in six costs one token; a few percent cost two.

The published prefix-consistency lemma (arXiv 2605.30813, 2026) is true and strictly weaker than the streaming
assumption. It says `T(s) = T(s minus its own last token) + [v]`. That is not `T(s + c)` extending `T(s)`: the
lemma permits the last token to change, and the 2- and 3-lost columns are where it does not stop there. Across
an exhaustive `{a, b, space}^4` grid, **2 of 243** appends (`gpt2`), **14** (`cl100k_base`) and **7**
(`o200k_base`) lose a token that is not the last.

## 🪞 three: the quotient it does not respect

Unicode says `é` (U+00E9) and `e` + U+0301 *are the same string*. All three encodings disagree, every time.
Token counts, composed / decomposed:

| pair | `gpt2` | `cl100k_base` | `o200k_base` |
| --- | --- | --- | --- |
| café | 3 / 4 | 2 / 3 | 2 / 3 |
| ṩ | 2 / 5 | 3 / 5 | 2 / 4 |
| 각 | 3 / 9 | 2 / 9 | 1 / 9 |
| Å | 2 / 3 | 2 / 3 | 1 / 2 |

This is the only place where "initial conditions" is the right metaphor: two inputs the standard identifies
land in different places. It is not continuity failing; it is the map failing to descend to the quotient. Worst
measured: `각` is one token composed and nine decomposed in `o200k_base`.

The two architectural answers are both refereed. ByT5 removes the ladder by removing the vocabulary — one token
per byte, at the cost of sequence length (`10.1162/tacl_a_00461`, TACL 2022). BLT trades it for a boundary
chosen by next-byte entropy, so the partition depends on the data it is partitioning
(`10.18653/v1/2025.acl-long.453`, ACL 2025). Neither is chaotic; both are design choices about where the steps
go.

## 🧮 where chaos is real, and how thin the LLM version is

The refereed chaotic-network results are about **random recurrent** networks: Sompolinsky, Crisanti and Sommers
(PRL 61, 259, 1988) and the transition at critical gain (Kadmon and Sompolinsky, PRX 5, 041030, 2015). Those
are genuine `X -> X` maps with positive Lyapunov exponents.

A transformer forward pass is fixed depth: bounded computation, no orbit. The only iteration is the decode loop,
and it is not the textbook object. Under sampling the next token is stochastic, so there is no deterministic map
to linearise. Under greedy decoding the state grows by one symbol per step, so the map is non-autonomous and
the state space changes dimension every step. That is why the LLM-chaos papers measure a *quasi*-Lyapunov
exponent across layers (arXiv 2503.13530) or intermittent finite-time divergence of hidden trajectories
(arXiv 2607.27805) rather than a Lyapunov spectrum. Both are **preprints**; the 1988 theorem does not port for
free.

The evidence for *sensitivity* is refereed and much duller. POSIX (Findings of EMNLP 2024,
`10.18653/v1/2024.findings-emnlp.852`) measures how far a log-likelihood moves under intent-preserving
paraphrase, and finds few-shot exemplars reduce it more than scale does. A 2025 EMNLP paper
(`10.18653/v1/2025.emnlp-main.1006`) argues much of the measured prompt sensitivity is an evaluation artefact.
Sensitivity: yes. Chaos: not yet, and possibly not ever.

## 🧭 the instrument that is already here: `forage`

A tokenizer is an oracle on a one-dimensional axis. `forage` is built for exactly that shape: give it `LO`,
`HI`, `BUDGET`, `STRIDE` and an `Oracle::observe(level)`, and it surveys, bisects the brackets it left open, and
returns `boundaries`, `unresolved` and `unproven` ([forage-probes](forage-probes.md)).

The ladders above are `forage` reports computed by brute force. The axis is `n`; the behaviour is the token
count; the report says where it steps and, crucially, which stretches were sampled without being proved. The
honesty rule transfers unchanged: **an empty sample is not a flat interval.** The digit ladder's period is
*declared* — the regex caps the chunk at three, and the vocabulary holds each three-digit chunk as one token.
The `a` ladder's steps are an order phenomenon of the rank table with no declared bound. So one is a
consequence of two constants a reader can check, and the other is a measurement, and beyond `n = 40` nothing
here has been looked at at all. That is `proven` versus `unproven`, in the vocabulary the probe already uses.

The `a` ladder is also why a single threshold is the wrong report shape: it goes 2, 1, 2 at `n = 7, 8, 9`. A
document with drops needs the report's three-way split, not a monotone bisection.

What would make this a rider, rather than an essay: a `#[maph(probe)]` over `n`, with the unit fixed in the
type, whose `Behaviour` is the token count — so `maph forage` prints the ladder above. It is **not built**, and
this page does not pretend it is.

## 🚧 what this refuses

- **"Tokenizers are chaotic."** Ungrammatical, as above. What is true is smaller and checkable: a period, a
  recession depth, and a quotient defect.
- **"A tokenizer discontinuity causes hallucination."** Unmeasured. What is measured is that 96–97% of
  single-character substitutions change the token count of a 25-character string, and 22–23% invalidate the
  tokenization of the text *before* the edit. That makes the causal chain testable; it does not make it true.
- **"Unicode normalisation fixes tokenizer robustness."** It removes one quotient defect. It does not move the
  ladder, the recession, or the boundary density.

## 🧾 reproduce

```python
import tiktoken
e = tiktoken.get_encoding("cl100k_base")
T = lambda s: e.encode(s)

# the ladder: piecewise constant, and not monotone
print([len(T("a" * n)) for n in range(10)])          # 0,1,1,1,1,2,2,2,1,2
print([len(T("1" * n)) for n in range(10)])          # 0,1,1,1,2,2,2,3,3,3

# the frontier: one append, both tokens replaced
print([e.decode([t]) for t in T("abaa")])            # ['ab', 'aa']
print([e.decode([t]) for t in T("abaab")])           # ['aba', 'ab']

# the quotient: canonically equivalent, different counts
print(len(T("caf\u00e9")), len(T("cafe\u0301")))     # 2 3
print(len(T("\uac01")), len(T("\u1100\u1161\u11a8")))  # 2 9
```

The census grid behind the table is `{a, b, " "}^4`: 81 strings, 648 single-substitution edges, 243 appends.
The recession table is 44 words × 95 printable bytes. The pre-tokenizer patterns are read from
`tiktoken_ext/openai_public.py` in the installed wheel, not from memory.
