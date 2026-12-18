## State a bound

A named theorem quantifies over real-valued symbols. State the mass assumption explicitly. Negative mass would invalidate this claim for a nonzero velocity.

{{examples/energy_bounds.phy}}

```sh
cargo run -- prove examples/energy_bounds.phy
```

## Import a lemma

An import names a sibling file without the .phy extension. Put imports before theorem declarations. Imports are deduplicated and cycles are rejected.

{{examples/total_energy.phy}}

```sh
cargo run -- prove examples/total_energy.phy
```

`use` supplies arguments in declaration order. The compiler checks their dimensions. Here the imported lemma still requires a nonnegative mass. The following `have` uses that assumption to obtain a bound, then `linarith` combines it with the potential energy floor.

## Discharge premises directly

To ask a tactic to check each premise at the call site, append `by` and its name to `use`. For the following fixed challenge the second assumption rearranges to the bound needed by the first lemma.

{{challenges/gap.phy}}

{{challenges/solutions/gap.phy}}

The final block in a challenge ends in `goal`. An ordinary theorem ends with `prove` followed by `end`. See [submit a solution](solutions.html) to run this example.
