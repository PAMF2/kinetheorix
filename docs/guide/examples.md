## Mechanics

Each row gives a complete command to run from the repository root.

{{examples-index}}

## Controlled failures

These examples are designed to fail. Check the diagnostic against the [troubleshooting guide](troubleshooting.html) before interpreting the result.

```sh
cargo run -- check examples/invalid.phy
cargo run -- derive benchmarks/broken_rotation.phy
cargo run -- prove examples/wrong_energy.phy
```
