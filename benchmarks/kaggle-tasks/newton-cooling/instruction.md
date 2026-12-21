# Task: newton-cooling (sample)

Family: model. Field: thermodynamics.

## Instruction (what the agent sees)

Port `examples/cooling.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- simulate solution.phy scenarios/cooling.txt
```

Frozen tolerance: trajectory matches analytic exponential within 1e-9 K at 1000 steps.

## Hidden checks (private)

Variant scenarios/cooling-fast.txt (k=0.04) must match analytic exponential; observe column checked.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/cooling.phy` with parametric hidden conditions.
