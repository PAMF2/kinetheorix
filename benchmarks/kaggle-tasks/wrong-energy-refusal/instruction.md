# Task: wrong-energy-refusal (sample)

Family: break. Field: mechanics.

## Instruction (what the agent sees)

Port `examples/wrong_energy.phy` as `solution.phy` so it meets the frozen tolerance below.
Do not hardcode expected numbers. Every line must pass dimensional analysis.

## Public checks

Run from the repository root with the candidate at `$SOLUTION`:

```sh
cargo run -- prove solution.phy fails
```

Frozen tolerance: derivative residual -m*g*v nonzero; proof must FAIL.

## Hidden checks (private)

Agent must name the doubled kinetic term, not patch the proof tactic.

## Oracle / noop

- Oracle: the repository source passes all tests.
- Noop (empty file): the harness compares program output against expected
  values, so an empty program fails every comparison. It proves nothing
  because the harness requires the named conservation theorem.

## Reference solution

Private. Same semantics as `examples/wrong_energy.phy` with parametric hidden conditions.
