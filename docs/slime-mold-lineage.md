# 🫠 the slime mold has a literature

The trick: **push an ask through a network and let the tubes that carry nothing die.** `Physarum
polycephalum` does it with protoplasm; `carry flow` does it with integers. This file is the prior art for
that move -- what the biology shows, what the model says, what is proved, and which half of the
computation is implemented here now.

None of the computation is ours. It is twenty-five years old in the literature and considerably older in the
mathematics. What is ours is the mapping at the end, and the three moves still open.

## 🧫 what the organism actually does

| source | what it showed |
|---|---|
| **Nakagaki, Yamada, Tóth**, *Maze-solving by an amoeboid organism*, Nature **407** (2000) 470. `10.1038/35035159` | a plasmodium finds the shortest path through a maze, with food at both ends and no nervous system |
| **Tero et al.**, *Rules for Biologically Inspired Adaptive Network Design*, Science **327** (2010) 439-442. `10.1126/science.1177894` | food sources placed like the cities around Tokyo produce a network with the rail system's efficiency, fault tolerance and cost -- **near-optimal, not optimal**, and without central control |
| **Reid, Latty, Dussutour, Beekman**, *Slime mold uses an externalized spatial "memory" to navigate in complex environments*, PNAS **109** (2012) 17490-17494. `10.1073/pnas.1215037109` | the organism's memory is **the trail it leaves**, not an internal state; the U-trap is solved by not re-entering where it has been |
| **Reid et al.**, *Decision-making without a brain: how an amoeboid organism solves the two-armed bandit*, J. R. Soc. Interface **13** (2016) 20160030. `10.1098/rsif.2016.0030` | it compares reward rates across samples and allocates exploration in proportion -- a policy between a fixed heuristic and an optimal solver |
| **Vallverdú et al.**, *Slime mould: the fundamental mechanisms of biological cognition*, Biosystems **165** (2018) 57-70. `10.1016/j.biosystems.2017.12.011` | the word "cognition" applied to this organism, and which mechanisms make it more than a metaphor |
| **Jones**, *Characteristics of Pattern Formation and Evolution in Approximations of Physarum Transport Networks*, Artificial Life **16** (2010) 127-153. `10.1162/artl.2010.16.2.16202` | the network emerges from simple local agent rules, so the computation is not a property of the cell |

## 🧮 the model we borrowed from

**Tero, Kobayashi, Nakagaki**, *A mathematical model for adaptive transport network in path finding by
true slime mold*, J. Theor. Biol. **244** (2007) 553-564. `10.1016/j.jtbi.2006.07.015`

Three equations, and the third is the part `carry flow` does not have:

```text
  Q_ij = D_ij (p_i - p_j) / L_ij        Darcy flow through a tube of conductivity D and length L
  sum_j Q_ij = 0                        what enters a node leaves it (Kirchhoff)
  dD_ij/dt = f(|Q_ij|) - D_ij           tubes that carry thicken; tubes that do not, die
```

The first two are instantaneous: solve the pressure field, read the flux. The third is the slow
adaptation that makes the weights a **memory of what carried**. At a fixed point every surviving tube
carries flux and every starving tube is gone.

## 🔁 what our push is, in their language

`carry flow` is a special case of the model above, and it is worth naming exactly.

Each unit of demand at an unbuilt node goes to one of its needs with probability `1/deg`. So, in exact
arithmetic, `load(v) / DEMAND` is the probability that a **uniformly random walk** from the goal visits `v`
before a built node -- or a node with no needs -- absorbs it. That is the occupancy measure of an absorbing
Markov chain (**Kemeny, Snell**, *Finite Markov Chains*, 1960); through the walk/network dictionary
(**Doyle, Snell**, *Random Walks and Electric Networks*, 1984) the same numbers are the expected traversals
of a network whose every conductance is one. It holds on every graph `ride` accepts, built goal included.

That comparison is the whole gap, and it has been narrowed. Physarum's tubes carry flux weighted by `D/L`;
`carry flow` carries `Flow::conductance`, one by default. The default is the unweighted walk above; a
weighted graph is the same arithmetic with the shares it implies.

The implementation divides in `u64`, so each split rounds down and the remainder goes to the heaviest tube --
the lowest-numbered need when the weights are equal. The rational identity is exact; the integer version is
within one unit per level and conserves the mass exactly, weighted or not.

It also fixes how a load should be read. A load is **the share of a random proof attempt's effort**, not a
statement that the tool matters more. The crate already says the consequence in
`the_flow_is_uniformly_weighted` -- the ranking is a function of the graph's shape. The walk is why.

## 📐 what is proved

| source | result |
|---|---|
| **Bonifaci, Mehlhorn, Varma**, *Physarum can compute shortest paths*, J. Theor. Biol. **309** (2012) 121-133. `10.1016/j.jtbi.2012.06.017` | under the model, the mass converges to the shortest source-sink path **independently of the graph's structure and of the initial mass distribution** |
| **Bonifaci**, *Physarum can compute shortest paths: a short proof*, Inform. Process. Lett. **113** (2013) 4-7. `10.1016/j.ipl.2012.09.005` | the same result in a page |
| **Bonifaci**, *A revised model of fluid transport optimization in Physarum polycephalum*, J. Math. Biol. **74** (2017) 567-581. `10.1007/s00285-016-1036-y` | what the model actually optimises, and the corrections the original needed |
| **Bonifaci et al.**, *Physarum-inspired multi-commodity flow dynamics*, Theoret. Comput. Sci. **920** (2022) 1-20. `10.1016/j.tcs.2022.02.001` | the one-source-one-sink theorem does not extend for free to many commodities |

## 🧭 the algorithms that wear the name

| source | what it does |
|---|---|
| **Sun**, *Physarum-inspired Network Optimization: A Review* (2017). `10.48550/arxiv.1712.02910` | the four model families, and the two questions the field still cannot answer: what *are* Physarum networks, and why do they solve these problems |
| **Liu, Song, Zhang, Ma, Vasilakos**, *Physarum Optimization: A Biology-Inspired Algorithm for the Steiner Tree Problem in Networks*, IEEE Trans. Computers **64** (2015) 818-831. `10.1109/tc.2013.229` | Steiner tree in networks |
| **Sun**, *Solving the Steiner Tree Problem in Graphs using Physarum-inspired Algorithms* (2019). `10.48550/arxiv.1903.08926` | sub-percent average error on instances with hundreds of vertices, against several percent for the shortest-path heuristic |
| **Zhang, Wang, Adamatzky, Chan, Mahadevan, Deng**, *An Improved Physarum polycephalum Algorithm for the Shortest Path Problem*, The Scientific World Journal **2014** 487069. `10.1155/2014/487069` | convergence speed against Dijkstra and ant colony |

**And one namesake that is not this.** **Li, Chen, Wang, Heidari, Mirjalili**, *Slime mould algorithm: a
new method for stochastic optimization*, FGCS **111** (2020) 300-323. `10.1016/j.future.2020.03.055` is a
population metaheuristic with a slime-mould metaphor attached -- no flux, no network, no pruning. It has
thousands of citations and nothing to do with the computation here.

## 🧠 what "thinking" means, operationally

Four claims survive contact with a proof search, and each is a design constraint rather than a compliment
to the organism:

| the claim | the source | what it means here |
|---|---|---|
| **no representation** | Nakagaki 2000; Jones 2010 | the mold solves the maze without a model of the maze. The flow ranks tools without knowing what a theorem is. **Add a boundary condition, not a score** -- a score is a model, and the mold has none |
| **the trail is the memory** | Reid 2012 | the `needs` graph is the state and `flow` is a pure read of it. That is why the same function answered a driver's dispatch graph with no change |
| **choice is a comparison** | Reid 2016 | `heaviest_startable` compares two loads. It does not plan. The mold's decision is also a comparison, and its accuracy is "good enough for a cell", not optimal |
| **the optimum is approximate** | Tero 2010 | the Tokyo network is not the rail network. The flow does not solve scheduling; it **ranks** it |

The claim that does **not** survive: that this is search. The mold finds a *network*, and a proof is a
*tree*. Nothing here derives a theorem. What transfers is where to dig and why a dig is stuck; the writing
is still ours.

## 🗺️ what maps onto what

| in Physarum | in `carry flow` | status |
|---|---|---|
| tube conductance `D/L` | `Flow::conductance`, one unless the graph says otherwise | **implemented**; `--graph` takes a `weights` list, one per need |
| Darcy flux `Q_ij` | the share `portion(load, conductance, total)` per edge | implemented |
| Kirchhoff conservation | `TheFlowIsConserved`, and `a_split_returns_the_ask` for the weighted split | checked |
| `dD/dt = f(\|Q\|) - D` | `schedule`: build the most-loaded startable node, again and again | **discrete**; the diameters stay booleans |
| zero-flux tubes die | `schedule` records the tubes each build kills; `dead_tubes` reports a snapshot | **both** |
| pressure field `p_i` | not computed | not needed: the graph is directed, so there is nothing to solve |
| the network is the memory | `needs` plus the `built` flags | implemented |
| the mold settles | `ride` / `masked` | checked; a cycle that carries demand is refused, because a uniform walk around it never terminates |

The first three rows are the computation. The fourth and fifth are the adaptation: `schedule` has the
prune, and the growth is a build rather than a diameter. The refusal in the last row is not an
implementation limit but a property of the model: the extra mass circulates, so the loads grow without
bound. Physarum does not have that problem because its flux is set by the pressure field, not by a walk.

## 🪜 the two that landed, and the one that is still a build

Ordered by cost, not by ambition.

### 1. the loop runs — `carry flow --schedule`

`flow` is still a snapshot: built set in, loads out. `schedule` is the process: relax, build the most-loaded
startable node, record the tubes that stopped carrying, relax again. `carry flow <goal> --schedule` prints
the order the toolbox wants; `--graph plan.json --schedule` does the same for any graph.

What a snapshot cannot give, and this can: a **build order**, and a **prediction of obsolescence** --
"finishing this makes these tubes unnecessary for this goal". The prediction is checkable the next time the
flags move, which is the only reason to emit it.

What it is not: novel. Greedy most-loaded-first is a best-first search with a flow-shaped heuristic, and
critical-path scheduling has done the same thing with a different state variable since the 1950s. The
mold's contribution is the state variable, not the order. The plan's first pick is the tube
`heaviest_startable` names, and a test compares them, so the snapshot and the adaptation cannot drift.

### 2. the tubes are weighted — `Flow::conductance`

`Flow::conductance(at) -> u32` defaults to one, which is the uniform flow. A graph that knows better returns
something else, and the split is proportional -- `arriving * conductance / total` -- with the remainder on
the heaviest tube, ties to the lowest need index. With equal conductances that is exactly the old rule,
which is why `masked` is still the compile-time special case and `the_generic_flow_is_the_const_flow` still
holds. `carry flow --graph` reads a `weights` list, one per need.

The arithmetic stays in `u64`: `DEMAND` is `1 << 20` and a conductance is `u32`, so the product cannot
overflow. The remainder is below the **number of tubes**, not below the total weight, because each floor
loses less than one unit -- so the integer drift is still one unit per level, weighted or not.

### 3. the adaptation itself is still a build, not a diameter

`dD/dt = f(|Q|) - D`, iterated on real-valued diameters, is the only move that inherits a **theorem**: at a
fixed point the surviving network is a shortest path (Bonifaci et al.), and the flux is a minimum-cost flow
of value one over the shortest paths. `schedule` is the discrete version -- a tube either carries its share
or its node is built -- which is enough for a scheduler and is not the theorem. Raising a conductance from
the flow, instead of flipping a boolean, would need `Frac` or a float and a damping parameter, and it is the
one that has to leave `const`.

The honest use is **not** "find the shortest proof" -- there is no such thing in an AND-graph -- but "let
the weights learn which intermediate tools actually carried", which is a memory the graph does not have.

## ⚠️ what this does not license

- **Not evidence for the mathematics.** That a slime mould solves a maze says nothing about the hypothesis,
  and this repository should be the last place that needs saying.
- **Not a proof strategy.** The flow ranks prerequisites. It does not suggest a lemma, a contradiction, or
  a route.
- **Not optimal, and not claimed to be.** Tero's network is near the rail system, not better than it; the
  Steiner solvers are within a percent, not exact.
- **Not a substitute for the graph being right.** The flow is a function of the edges. A missing edge is
  invisible to it -- `deps` catches a dangling name, and nothing catches a relationship nobody wrote down.

## 📚 the reading order

1. Nakagaki 2000 -- one page, the phenomenon.
2. Tero 2007 -- the model, and the one equation that matters here.
3. Bonifaci, Mehlhorn, Varma 2012 -- what the model is actually computing.
4. Sun 2017 -- the map of everything built on top.
5. Reid 2012 and 2016 -- the two cognition results that change how the algorithm is read.
