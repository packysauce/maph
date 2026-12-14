# The language, such as it is

A small grammar, arrived at by accident and worth saying out loud: a **noun** (the
claim), a **verb** (how it gets checked), and a **reason** (what the receipt stands
on). Everything else in the repo is vocabulary for those three.

## 🗣 what you can say today

Six shapes. The **shape of the item** says which one you are writing, and the macro writes the rest — the `const`
that makes the compiler evaluate it, the test, the registry row, the Lean mirror.

| you want to say | the shape you write | who checks it |
| --- | --- | --- |
| "this statement is true" | `#[maph] fn name() { assert!(…) }` | the compiler, on every build |
| "this holds for every input" | `#[maph] fn name(x: T) -> bool`, with a `fault("…", other)` sibling | the compiler, and the fault must fail |
| "this function *is* the equation" | `#[maph] fn name(…) -> NameAt` | the compiler, and the node prints its `definition` |
| "this claim is a type" | `#[maph] struct TheClaim;` with a `witness()` | the compiler, wherever a witness is called |
| "these two are one product" | an `impl` from one type to another | the compiler, one impl per edge |
| "this technique is a tool" | `#[maph(tool(name = "…", have = "…", needs = "…"))]` | `maph toolbox` |

The **inventory** — every sentence the crate can form right now, with the item that spells it — is the registry, and
these read it:

| run | what it gives |
| --- | --- |
| `maph claims [phrase]` | every registered claim, filtered |
| `maph function <name>` | one node: signature, its `definition`, and each rule with the claim that checks it |
| `maph formula <phrase>` | the equations, searched by their **text** — `maph formula diag` finds `the_monomial` |
| `maph search <family> --n --target` | a decision: exhaust a space for a target, in parallel, with a census of why each node died |
| [`report.html`](report.html) | the whole inventory as a generated page, which `maph report --check` keeps current |

This page is the grammar, not the list. The grammar changes when the language does; the list changes every day, and
a page that copied it would be wrong by the next commit.

## 🧩 the three verbs

- 🧱 **Prove it here** — `typing`, `numbers`, or `bounded N`. The receipt is a type,
  and the compiler is the judge
- 📚 **Cite it** — a leaf that names its source and stops. The wiring is still
  checked; the entailment is not
- 🕳 **Leave it blank** — a type with a status and a note saying exactly what has
  to exist. Never silence, never a guess. In the runtime experiment a blank is a
  third answer, `Unknown`, the way `Poll` has `Pending`: not a pass, not a
  failure, and impossible to mistake for either. The two dimensions stay apart —
  `Poll` outside (is there an answer yet?), `Result` inside (and does it stand?)
  — because "not yet" and "no" are different questions

## 📏 the rules of the dialect

- 🗣 **Plain names, credited sources.** `SharesOnlyOne`, with Stein's algorithm in
  the docstring rather than the identifier
- 🔤 **Two kinds of letter, two rules.** A *famous* symbol gets spelled out —
  `zeta`, `pi`, `gamma` — because it is the thing being discussed. An *argument*
  gets an ordinary programmer name — `x`, `y`, `n`, `d`, `i` — because it is
  plumbing. No `rho`, no `sigma`, no `delta`: those are shorthands for
  "the point", "the real part", "the margin", and the plain words are shorter to
  read than the letters are to decode
- 🧨 **A receipt must be breakable.** Its broken variants have to fail, or it is
  reported toothless
- 🎚 **Every rule of speech is a type.** If you cannot say it in the grammar, the
  claim is refused *by name*
- 🔒 **A gate belongs in a `const fn` body, not in a type.** `At<K + 1>` in a type
  is `E0747`; the same arithmetic inside a `const fn` is fine, and a false case
  becomes `E0080` with your own message. That is what makes a search able to
  refuse at compile time — `examples/bertrand_bounded` is one

## 🚧 where the grammar stops

- ⚠️ `∀` over an **arbitrary** type is still out of reach, but the bounded form is
  sayable: `ForAll<N, F, P>` holds a proof per index, so the tuple can only be
  built when every one exists. Unbounded `∀` remains the sweep or the citation
  here — and in Lean it is a binder, which is why the second kernel is where the
  generics and `where` premises in a declaration become a statement
  ([lean-coverage.md](lean-coverage.md#the-shape-match-binders-premises-subjects))
- ⚠️ `∃` is now sayable — `Exists<WITNESS, P>` — and discoverable, through `Find`:
  the witness comes out of a `const fn` rather than being declared. What is still
  missing is the tie between witness and property; the compiler checks that a
  proof was handed over, not that it is *about* that number
- ⚠️ Bounds compose through **rules**, not derivations — `assert_at_most_transitive`
  and `assert_at_most_plus_preserved` are checks over one triple, because a
  blanket impl would overlap every structural one. The sweep in
  `tests/order_rules.rs` is what makes the impls agree
- ⛔ induction — the engine of most real proofs, and there is no word for it
- ⛔ numbers other than `Nat`, claims about types, and anything computed by
  recursion

## 🧭 the shape of an addition

Every extension so far has been one of three moves, and the next one will be too:

1. **a new noun** — a claim type, so a whole class of statements becomes sayable
   (`Exists`, `ForAll`)
2. **a new verb** — another way to be checked, with its own broken variants
   (`bounded`, the tactic's mirror)
3. **a new reason** — a leaf kind, so the ledger can say what a receipt stands on
   without pretending it stands on nothing

When the three dialects converge on one surface, that will be the DSL. Until then
this card is the honest description of what a person can say.
