# The slime mold as a driver-flow tracer

A worked case for [`structure::flow`](../crates/maph/src/structure/flow.rs): the same
demand push the toolbox uses, pointed at a live driver bug instead of a proof. The prior art behind the
computation -- and the half of the model that is not implemented -- is in
[slime-mold-lineage](slime-mold-lineage.md).

> i dont suppose you could use a const eval'ed slime-mold-based flow tracer do you?
> i've been having a blast with it

Physarum solves a network problem by pushing fluid through it and letting tubes that
carry nothing die. `flow::ride` is that computation: demand starts at a goal, a built
node absorbs the ask, an unbuilt node splits it among its needs, and a tube carrying
zero is a dependency the goal does not use. The graph here was the driver's dispatch
path, not the proof toolbox:

```
escape → execute_kernel_rmapi_op → interceptor arms → classes.events
       → kcb ring → msgq drain → NVKMS callback
```

Each node's `have` was set **strictly from measured evidence** (`Whole`, `Part`,
`Nothing`), and `needs` were the dispatch edges. The goal was "flip works".

## The run

The mold was fed the graph with MSI = 0, the pump fired 1978 times, the engine
executing, and posts alive. Its verdict:

```
 1 kcb ring dispatch ..................... 0.50  Whole   ← absorbs half the ask (emulator shortcut)
 2 GSP posts EVENT_POST_EVENT ........... 0.50  Nothing ← the other half has ONE road
 6 host MSI delivered ................... 0.33  Nothing ← HEAVIEST starved tube
11 irq prepare + request_threaded_irq ... 0.33  Part    ← infra exists, never wired for desktop boot
 9 display IRQ armed on GSP ............. 0.08  Nothing
dead tubes: emu GET/PUT edge, engine-exec edge (upstream of things already Whole)
```

It pruned the event-registry and completion theories — those feed already-built
conduits — and concentrated demand exactly where the measurement said the corpse is:
half of "flip works" rides on the stock GSP path, and its widest missing slab is MSI
delivery. `irq prepare + request_threaded_irq` is already `Part`: the machinery
(`irq_adapter.c`) exists, it just never gets armed on the KMS boot path.

## The next move

A stock cold boot gives the missing `Whole` reference: stock's MSI counter ticks,
ours never did. The stock trace contains the register/mailbox sequence that makes GSP
signal the host; diffing it against the nvidia_rs boot→open→modeset access set leaves
a short list of writes we never make.

1. MMIOTrace re-capture with the repo's `capture_original_mmiotrace.py` while stock is
   live, as the reference flow.
2. Wire the real graph from `control_table.rs` plus the modeset escape branches, bake
   the mold table, and hook counters into the existing `diag_dump`.
3. Wire `ga10x_events::setup()` into the desktop/modeset bring-up path and watch the
   MSI counter tick under nvidia_rs.

The sketch that started it:

```rust
const fn physarum(edges: &[Edge], src: Node, sinks: &[Node], iters: u32) -> FlowTable {
    // fixed-point attractant diffusion (no floats in const):
    // A[e] = decay*A[e] + inject(e in path(s)); prune A < theta
    // → ranked conduit table baked into the binary
}
```

The 1-D bracket search in [`forage`](../crates/maph/src/structure/forage.rs) is the
complementary question: flow answers *where a change propagates through a graph*, and
forage answers *which levels inside one axis change behaviour*. Both come from the
same slime-mold instinct — push an ask, keep what carries, record what you did not
prove.
