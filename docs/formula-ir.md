# The formula IR

One syntax graph for the meta-shapes. This is the write-up of what landed and the seam that is still open.

## The fracture, before

There were four trees that said the same kinds of thing:

| tree | where | renderer |
|---|---|---|
| `Term`/`Rel`/`Formula` | `logic/expr.rs` | hard-coded `lean()` |
| `Nat`/`Shape` | `logic/sheet.rs` | `ShapeRenderer` with `Canonical`, `LeanWriter`, `RustWriter` |
| proof steps | `logic/typed.rs` | `ProofView` + `Renderer` |
| proof tree | `pipeline/lean.rs` | `LeanVisitor` + `Lean` |

The first two are the **meta-shape**: a term is a number, a relation is a proposition, a shape is a proposition. They
now lower into one graph. The proof trees stay separate: a proof is evidence, not a formula. The algebra table stays
separate: its nodes are operations with shader spellings.

## The split

```text
  Term / Rel / Formula ── lower ──┐
                                  ├──► Graph ── render ──► Lean | TeX | Typst | Canonical | Rust
  Nat / Shape ────────── lower ──┘
```

The graph owns the traversal. A `GraphRenderer` owns the spelling. A dialect is a struct implementing that trait — the
same split `logic/spelling.rs` already argued for, one level up.

## The IR

`logic/formula.rs` holds:

- `Ty`: `Nat`, `Int`, `Bool`, `Prop`, `Rat`, `Real`, `Complex`, `Type`, `Named(&'static TypeData)`,
  `Fun(&'static [Ty])`. `Named` carries a type handle; the known types are variants. The IR does not store a loose
  type string.
- `Domain`: **which numbers a binder ranges over** — `Unbounded` (`Nat`), `Bounded(u128)` (`Nat` plus a generated
  `< bound` premise), `Finite(u128)` (`Fin q`, when the bound is the subject) and `Directed` (`Int`, which is what
  `Directed<NEG, N, D>` is). The crate spells this axis three ways and Lean spells it three ways; the domain is
  where the two are matched.
- `Kind`: the core arithmetic and relations (including `Div`, which is `Rat` field division when its node is a
  `Rat` and Lean's truncating `Nat` division otherwise),, plus `Call(&'static FunctionData)` and
  `Forall { name, domain }`. `Call` carries the marker's data, not a name string; the children are the arguments.
  `Pred` is gone. A binder carries a **domain**, so a `usize` is a natural below `2^64` rather than a natural.
- `Node`: `kind`, a fixed `[u32; 3]` edge list, `arity`, `ty`.
- `Graph<'a>`: a borrowed node slice and a root.
- `GraphBuf<'a>`: the runtime lowering buffer.

`Kind`, `Node` and `Graph` are `const`-constructible:

```rust
const ONE_PLUS_ONE: Graph<'static> = Graph::new(
    &[
        Node::new(Kind::Lit(1), Ty::Nat, &[]),
        Node::new(Kind::Lit(1), Ty::Nat, &[]),
        Node::new(Kind::Add, Ty::Nat, &[0, 1]),
    ],
    2,
);
```

`GraphBuf` is the only runtime part, because a `Vec` is not `const`. Renderers return `String`, so they are a runtime
surface by nature.

## The open function node

`Kind::Call` stores the marker's `FunctionData`, not a name string. The marker type implements `FunctionNode`:

```rust
pub trait FunctionNode: Sync {
    const DATA: &'static FunctionData;
}

pub struct FunctionData {
    pub name: &'static str,
    pub doc: &'static str,
    pub tex: &'static str,
    pub typst: &'static str,
    pub definition: &'static str,
    pub definition_typst: &'static str,
    pub arity: usize,
    pub return_ty: Ty,
    pub calls: &'static [&'static str],
    pub rules: &'static [Rule],
}
```

`#[maph]` implements it from the same data it already puts in `FunctionSpec`. Adding a new function node does not add a
`Kind` variant or a string; the graph calls it through the marker's data, and a dialect can read the docstring,
spellings, return type, and immediate callees.

`definition` is not only a field. `maph formula <phrase>` searches all four spellings and folds case, so an equation is
found by its own text rather than by the name someone gave it: `diag` finds `the_monomial`, `gl_3` finds `su3`. The
generated report prints the same `definition` in the function table and anchors every row by name, so
`report.html#the_reflection_formula` is the equation itself. That page is the one document that holds every formula.

A typed binder is now explicit:

```rust
const TYPED: Graph<'static> = maph_macros::formula!(forall rho : Complex, Re(rho) = Re(rho));
```

`Re` is a marker implementing `FunctionNode`; `Complex` is a `Ty` variant. No arbitrary string is in the graph.

## The `formula!` front end

`maph_macros::formula!` parses a small ideal format and lowers it at expansion time:

```rust
const REFLEXIVE: Graph<'static> = maph_macros::formula!(forall n, n + 0 = n);
const PRIME: Graph<'static> = maph_macros::formula!(and(isPrime(7), 7 % 4 = 3));
```

`forall`, `and`, `or`, `not`, `implies` are words; calls are `name(args...)`; a bare name is a free variable. Binders
become de Bruijn indices in the builder. The output is const-usable.

## Binders

`Forall { name, domain }` pushes `name` onto the renderer's scope before the body is walked and carries the binder's
domain. A bound variable is `Kind::Bound(index)`, a de Bruijn index: `0` is the innermost binder. The lowering
resolves a source name to an index, so the renderer only looks a name up in the scope the traversal handed it.

The five domains, and what each one commits to:

| domain | Lean binder | what it costs |
|---|---|---|
| `Unbounded` | `n : Nat` | nothing — and the statement is stronger than any Rust integer |
| `Bounded(q)` | `n : Nat` with `n < q →` generated | a premise the author did not write and cannot omit |
| `Finite(q)` | `i : Fin q` | the bound is the subject, so no premise, at the price of `Fin` coercions |
| `Directed` | `w : Int` | the sign is in the term, which is what `Directed<NEG, N, D>` puts in the type |
| `Typed(ty)` | `rho : Complex` | any type the IR already names: the binder still says what it ranges over |

`Bounded` and `Finite` are separate cases because they are separate **statements**, not two spellings of one: "the
twelve discriminants" is about `Fin 12`, and "every `usize`" is a claim about naturals that happen to be below
`2^64`. Choosing backwards either strengthens what was checked or buries the proof in coercions.

## Positions

A number in a `SameNumber<..>` const generic and the same number inside an arithmetic expression are spelled
differently in Rust. `Position` carries that context:

- `Claim` — a proposition.
- `Number` — a const-generic position.
- `Expression` — an arithmetic expression.

Lean, TeX and Typst ignore it. The Rust dialect uses it to choose `{ x + 1 }` versus `x + 1`.

## The renderer trait

```rust
pub trait GraphRenderer {
    type Output;
    type Error;

    fn begin(&mut self, root: Ty) -> Result<(), Self::Error> { ... }

    fn node(
        &mut self,
        kind: &Kind<'_>,
        ty: Ty,
        position: Position,
        scope: &[&str],
        children: &[Self::Output],
    ) -> Result<Self::Output, Self::Error>;
}
```

`begin` is where a claim dialect refuses a bare `Nat`; `node` is where a node gets its spelling. A dialect that cannot
spell a node refuses it with its own error type, the same contract `ShapeRenderer` had.

The dialects now:

| dialect | where | error |
|---|---|---|
| `formula::Lean` | `logic/formula.rs` | `Refusal` |
| `formula::Tex` | `logic/formula.rs` | `Infallible` |
| `formula::Typst` | `logic/formula.rs` | `Infallible` |
| `spelling::Canonical` | `logic/spelling.rs` | `Infallible` |
| `RustWriter` | `pipeline/transcribe.rs` | `Refusal` |

`ShapeRenderer`, `LeanWriter`, `canonical_nat`, and `expr::Formula::lean`'s `match` are gone. `Shape::render` and
`Formula::lean` lower and call the graph.

## The declaration graph

`logic/declaration.rs` builds the reachability graph over the registry: claims and statements are roots; functions are
not. Edges are the `needs` and `FunctionSpec::calls` the registry already carries. The `math!` front end adds
`DeclSpec` rows from the ideal format:

```rust
maph_macros::math! {
    def math_helper_demo() : Nat;
    theorem math_main_demo() : Prop uses math_helper_demo;
    def math_orphan_demo() : Nat;
}
```

The theorem is a root, the helper is reached through its `uses` edge, and `math_orphan_demo` is reported as an orphan.
`maph graph` reports:

```text
declarations: 437 · roots: 393 · edges: 106
components: 360 · disconnected: 12 · orphans: 31 · dangling: 0
claim graph acyclic: true
call graph acyclic: false (a call cycle is not a proof cycle) · ...
```

`--components` prints the components with no root; `--orphans` prints the unreachable declarations; `--check` fails on
dangling edges or a claim/statement cycle; `--strict` also fails on orphans. A call cycle is reported separately, because
mutual function calls are not a circular proof.

The registry cannot see inside a `struct` claim's `witness()` body, so a function called only from such a witness is
reported as an orphan until the macro records those calls. The `#[maph] fn` statements already record their calls. That
is the gap the declaration/proof front end closes.

## The Lean `Expr` graph

`pipeline/lean_expr.rs` lowers a formula graph to Lean's kernel term shape:

```json
{
  "tag": "forall_e",
  "name": "n",
  "ty": 7,
  "body": 6,
  "binder_info": "default"
}
```

The nodes are `const` (name and universe levels), `app`, `bvar`, `sort`, `lit` and `forall_e`. The serializer is
explicit: `Nat.add`, `Eq`, `And`, `Or`, `Not`, and `forallE` are constants and applications, not notation. A fixed Lean
shim can read the JSON, build `Lean.Expr` values, and call `addDecl`; the theorem content never becomes Lean source.

`lean/sources/ExprShim.lean` is the fixed shim. It reads the JSON, builds `Lean.Expr` values, and calls
`Environment.addDeclCore`; a malformed type is refused by the kernel. `tests/lean_shim.rs` runs the real
`lean --run` when the toolchain is available and checks `checked: Statement`. `tests/lean_expr.rs` checks the graph
shape on the Rust side even when Lean is absent.

## The proof graph

`logic/proof_graph.rs` makes the written-form `Proof` explicit: `Refl`, `Lemma`, `Decide`, `Hole`, `Var`, `Maker`,
`Take`. `ProofBuf` owns the tree; `ProofRenderer` owns the spelling; the `Lean` renderer is now the one path from
`sheet::Proof` to Lean. A `Hole` is refused by name, never printed as `sorry`. The proof graph is separate from the
formula graph on purpose: evidence is not a formula.

## What remains open

1. **Proof graphs behind `math!`.** The declaration half landed: `math!` emits `DeclSpec` rows, a theorem or lemma
   is a root and a `def` is not, and the declaration graph reports dangling edges, orphans and disconnected
   components over them. What is missing is the **proof**: a `lemma` has a statement and no steps, so the calls a
   `struct` claim's `witness()` hides from the registry are still not recorded.
2. **The `maph formula` verb.** The search landed: it reads `definition`, `definition_typst`, `tex` and `typst`, and
   the report prints and anchors every `definition`. What is still open is the *rendering*: every dialect side by
   side, each labelled `typed` or `derived`, and `--check` that every renderable node has a spelling and every cached
   string matches the rendered one.
3. **IR → IR passes.** The rewrite engine (`BodyGraph`, `Pattern`, `Rule`, `PassSpec`) is the transformation chain,
   but `BodyGraph`'s node is still `&'static OpSpec` and `Guard::holds` currently returns `true`. Before it can be the
   formula IR's pass engine, the node label needs to be general and the guards need to be real.
4. **Lean `Expr` shim / `lean4export`.** `pipeline/lean_expr.rs` emits the `Expr` graph and
   `lean/sources/ExprShim.lean` calls `Environment.addDeclCore`; `tests/lean_shim.rs` checks it with `lean --run`.
   `lean4export`/`lean4checker` and the proof terms remain. The syntax renderer is one dialect; `Expr`/`Declaration`
   is another backend.
5. **One proof shape, not five.** `sheet::Proof` is in `proof_graph`, but `derive::Derivation::lean_theorem` and
   `typed`'s `Lean` trait are two more spellings of a proof rather than lowerings into that graph, so there are now
   four ways a proof reaches Lean source and none of them share a traversal. The proof checker is separate from every
   renderer; a shared checker is a layer of its own, not a spelling.

## The rule

The data owns the traversal; the dialect owns the spelling; a visitor trait is per data type, never global.
