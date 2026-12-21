# Task: free-fall (sample)

Family: model. Field: mechanics.

## Instruction (what the agent sees)

Port `examples/fall.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- emit solution.phy; three lines match reference
```

Frozen tolerance: speed 29.43 m/s, force 19.62 N, energy 866.1249 J exact.

## Hidden checks (private)

Mutated mass/gravity/time; hardcoded-output rejection.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/fall.phy` with parametric hidden conditions.
