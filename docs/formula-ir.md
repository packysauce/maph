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

- `Ty`: `Nat`, `Bool`, `Prop`.
- `Kind`: the union of the two front ends — `Lit`, `Free`, `Bound`, `Succ`, `Add`, `Mul`, `Sub`, `Mod`, `Pow`,
  `Pred`, `Eq`, `Lt`, `Le`, `Gt`, `And`, `Or`, `Not`, `Implies`, `Forall`, `True`, `Nodup`, `Residues`.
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

## Binders

`Forall(name, body)` pushes `name` onto the renderer's scope before the body is walked. A bound variable is
`Kind::Bound(index)`, a de Bruijn index: `0` is the innermost binder. The lowering resolves a source name to an index,
so the renderer only looks a name up in the scope the traversal handed it.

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

## What remains open

1. **The `syn` front end.** `maph-macros` already parses the `#[maph]` item and its attributes. The next step is a
   `formula = ...` attribute: parse the expression with `syn`, lower it to `Kind`/`Node` at expansion time against a
   small constructor schema, and put a `'static Graph` on `FunctionSpec`. The IR is ready for that; the macro is the
   parser.
2. **The `carry formula` verb.** It should print every dialect side by side, label each as `typed` or `derived`, and
   `--check` that every renderable node has a spelling and every cached string matches the rendered one.
3. **IR → IR passes.** The rewrite engine (`BodyGraph`, `Pattern`, `Rule`, `PassSpec`) is the transformation chain,
   but `BodyGraph`'s node is still `&'static OpSpec` and `Guard::holds` currently returns `true`. Before it can be the
   formula IR's pass engine, the node label needs to be general and the guards need to be real.
4. **Core.** `logic/formula.rs` is gated on `std` today because `GraphBuf` needs `Vec`. `Kind`/`Node`/`Graph` do not;
   they can move to core when a core consumer exists.
5. **Proofs.** `sheet::Proof`, `typed`'s proof steps, and `pipeline/render.rs`'s `Step` are not lowered into this IR.
   They are proof trees, not formulas; a shared checker is a separate layer, not a spelling.

## The rule

The data owns the traversal; the dialect owns the spelling; a visitor trait is per data type, never global.
