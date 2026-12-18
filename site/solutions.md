# Submit a solution

Check a proof against a fixed goal and send it for review.

## Pick a fixed goal

Choose a practice exercise in [Challenges](challenges.html). The collision problem asks you to expand a kinetic energy identity.

[challenges/community/collision/goal.phy](https://github.com/PAMF2/kinetheorix/blob/main/challenges/community/collision/goal.phy)

```phy
theorem kineticSplit
symbol mass = kg
symbol u = m/s
symbol v = m/s
goal 2*mass*(u^2+v^2) == mass*(u+v)^2+mass*(u-v)^2
```

```sh
cargo run -- challenge challenges/community/collision/goal.phy --lean
```

The output defines a proposition. A successful compilation at this stage means the question is well formed.

## Write a solution

Save the following as `my.phy`. The submission contains only proof steps.

```phy
finish by ring
```

```sh
cargo run -- challenge challenges/community/collision/goal.phy my.phy
cargo run -- challenge challenges/community/collision/goal.phy my.phy --lean
```

Look for `Verified by Lean 4` in the first output. The second prints the complete Lean source. A solution may contain `have` and `use` before one final `finish by TACTIC`. Adding assumptions or replacing the goal is rejected.

## Submit a pull request

1. Fork the [repository](https://github.com/PAMF2/kinetheorix) and create a branch.
2. Place your proof at `challenges/community/SLUG/solutions/HANDLE.phy`. Keep the original statement unchanged.
3. Regenerate the catalogue and verify all community solutions.

```sh
cargo build --locked --release
python tools/catalog.py
python tools/catalog.py --verify
```

Commit your solution and `site/catalog.js`. Explain the argument, verification commands and any AI assistance in your pull request. Reviewers check whether assumptions and formalization make physical sense.

## Built-in examples

Use `cargo run -- challenge` to list the built-in IDs. They have shorter commands and their example solutions live in `challenges/solutions`.

```sh
cargo run -- challenge gap
cargo run -- challenge gap challenges/solutions/gap.phy
```
