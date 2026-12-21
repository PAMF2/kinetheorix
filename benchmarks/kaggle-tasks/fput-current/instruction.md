# Task: fput-current (sample)

Family: prove. Field: statistical mechanics.

## Instruction (what the agent sees)

Port `examples/fput_current.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- simulate solution.phy scenarios/fput.txt; cargo run -- derive solution.phy; cargo run -- prove solution.phy
```

Frozen tolerance: initial slope 1.5 W/s within 1e-6 via forward difference on 3 RK4 samples.

## Hidden checks (private)

Mutated stiff/beta; nonzero total momentum variant.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/fput_current.phy` with parametric hidden conditions.
