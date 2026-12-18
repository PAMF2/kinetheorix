# Example library

Browse runnable programs by subject and inspect their source.

## Mechanics

Each row gives a complete command to run from the repository root.

| Source | Command |
|---|---|
| [spring](https://github.com/PAMF2/kinetheorix/blob/main/examples/spring.phy) | `cargo run -- derive examples/spring.phy` |
| [mechanics](https://github.com/PAMF2/kinetheorix/blob/main/examples/mechanics.phy) | `cargo run -- prove examples/mechanics.phy` |
| [noether_rotation](https://github.com/PAMF2/kinetheorix/blob/main/examples/noether_rotation.phy) | `cargo run -- derive examples/noether_rotation.phy` |
| [coupled_energy](https://github.com/PAMF2/kinetheorix/blob/main/examples/coupled_energy.phy) | `cargo run -- derive examples/coupled_energy.phy` |
| [projectile](https://github.com/PAMF2/kinetheorix/blob/main/examples/projectile.phy) | `cargo run -- simulate examples/projectile.phy scenarios/air.txt` |

## Waves and quantum systems

| Source | Command |
|---|---|
| [wave_ring](https://github.com/PAMF2/kinetheorix/blob/main/examples/wave_ring.phy) | `cargo run -- simulate examples/wave_ring.phy scenarios/wave_ring.txt` |
| [quantum](https://github.com/PAMF2/kinetheorix/blob/main/examples/quantum.phy) | `cargo run -- prove examples/quantum.phy` |
| [precession](https://github.com/PAMF2/kinetheorix/blob/main/examples/precession.phy) | `cargo run -- derive examples/precession.phy` |
| [rotating_tensor](https://github.com/PAMF2/kinetheorix/blob/main/examples/rotating_tensor.phy) | `cargo run -- derive examples/rotating_tensor.phy` |

## Nonlinear transport

| Source | Command |
|---|---|
| [fput_current](https://github.com/PAMF2/kinetheorix/blob/main/examples/fput_current.phy) | `cargo run -- derive examples/fput_current.phy` |
| [fput_witness](https://github.com/PAMF2/kinetheorix/blob/main/examples/fput_witness.phy) | `cargo run -- prove examples/fput_witness.phy` |

## Experiments

| Source | Command |
|---|---|
| [pendulum](https://github.com/PAMF2/kinetheorix/blob/main/examples/pendulum.phy) | `cargo run -- check examples/pendulum.phy` |
| [michelson](https://github.com/PAMF2/kinetheorix/blob/main/examples/michelson.phy) | `cargo run -- experiment examples/michelson.phy data/morley.csv` |

## Controlled failures

These examples are designed to fail. Check the diagnostic against the [troubleshooting guide](troubleshooting.html) before interpreting the result.

```sh
cargo run -- check examples/invalid.phy
cargo run -- derive benchmarks/broken_rotation.phy
cargo run -- prove examples/wrong_energy.phy
```
