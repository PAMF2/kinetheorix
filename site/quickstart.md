# Quickstart

Derive a conservation law for an ideal spring and check it with Lean.

## 1. Read the model

Open `examples/spring.phy`. The mass and angular frequency stay fixed. Position changes at velocity `v` and the restoring acceleration points toward the origin.

[examples/spring.phy](https://github.com/PAMF2/kinetheorix/blob/main/examples/spring.phy)

```phy
# Isolated linear spring, angular frequency omega
symbol mass=kg
symbol omega=Hz
state x=m
state v=m/s
rate x=v
rate v=-omega^2*x
conserve mass*(v^2+omega^2*x^2)/2
```

The final line proposes the sum of kinetic and potential energy. The model assumes an ideal linear spring without damping or external forces.

## 2. Check the derivative

After [installation](install.html), run these commands in the project root.

```sh
cargo run -- check examples/spring.phy
cargo run -- derive examples/spring.phy
```

```text
partial Q / partial x = mass*omega^2*x
partial Q / partial v = mass*v
dQ/dt = 0 [kg m^2 s^-3]
```

The compiler multiplies the first partial derivative by velocity and the second by acceleration. The two terms cancel. The derivative has units of power.

## 3. Verify the claim

```sh
cargo run -- lean examples/spring.phy
cargo run -- prove examples/spring.phy
```

The first command prints the generated source. The second runs Lean. A successful check ends with the following report.

```text
'conserved' depends on axioms: [propext, Classical.choice, Quot.sound]
Verified by Lean 4
```

## 4. Try to break it

Copy the model into `scratch.phy` and change only the last line.

```phy
conserve mass*(2*v^2+omega^2*x^2)/2
```

```sh
cargo run -- check scratch.phy
cargo run -- derive scratch.phy
```

The units still agree, but the derivative now contains a nonzero term. Restore the original coefficient, then [run a simulation](dynamics.html) or [inspect the proof](verification.html).
