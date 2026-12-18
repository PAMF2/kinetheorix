# Inspect a Lean proof

Read the generated proposition and understand what the checker guarantees.

## Inspect the generated theorem

```sh
cargo run -- lean examples/spring.phy
```

The first binders are compiler-generated names. Read the declarations in source order.

| Lean name | Meaning |
|---|---|
| `x1`, `x2` | Constant mass and angular frequency |
| `x3`, `x4` | Position and velocity as functions of real time |
| `h5` | The derivative of position equals velocity |
| `h6` | The derivative of velocity equals the restoring acceleration |
| `a`, `b` | Arbitrary real times |

The conclusion equates energy at `a` and `b`. The theorem assumes trajectories with the given derivatives. It does not construct the trajectories.

## Check the proof

```sh
cargo run -- prove examples/spring.phy
```

The CLI runs Lean and inspects the axiom report. Accepted declarations use no axioms or a subset of `propext`, `Classical.choice` and `Quot.sound`. A placeholder proof using `sorryAx` fails the audit.

## Separate the trust boundaries

The Rust compiler checks dimensions, translates the model and selects a claim. Lean checks the emitted claim. Review the translation and the relationship between the assumptions and a physical system separately.

```sh
cargo run -- physlean examples/noether_rotation.phy
```

The PhysLean bridge exports dimensions and round-trip obligations. It does not validate the measured values or import an entire physical theory.

## Read research statements

A declaration of type `Prop` names a question. A theorem supplies evidence for a proposition. [Frontiers.lean](https://github.com/PAMF2/kinetheorix/blob/main/PhysicsLib/Frontiers.lean) contains both. Building it checks the definitions and auxiliary lemmas without claiming the open targets.
