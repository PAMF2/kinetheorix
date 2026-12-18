# Noether symmetries

Derive angular momentum from rotational symmetry, then break that symmetry.

## Describe a rotation

The two coordinates share one angular frequency. A small rotation changes x by −y and y by x per unit angle. Declare those changes before the Lagrangian.

[examples/noether_rotation.phy](https://github.com/PAMF2/kinetheorix/blob/main/examples/noether_rotation.phy)

```phy
# Infinitesimal rotation in the plane.
symbol mass = kg
symbol omega = Hz
state x = m
state y = m
state vx = m/s
state vy = m/s
rate x = vx
rate y = vy
rate vx = -omega^2*x
rate vy = -omega^2*y
symmetry x = -y
symmetry y = x
lagrangian x vx, y vy = mass*(vx^2 + vy^2 - omega^2*(x^2+y^2))/2
```

## Derive the charge

```sh
cargo run -- derive examples/noether_rotation.phy
```

The compiler differentiates the Lagrangian with respect to each velocity, checks the Euler–Lagrange equations against your rates and computes the first variation. Look for these lines.

```text
Euler-Lagrange residual = 0
delta L = 0
Noether charge = -mass*vx*y + mass*vy*x
```

The charge is angular momentum about the origin. Omit the symmetry lines to derive energy instead. This mode handles autonomous polynomial mechanics with position-dependent generators.

## Apply Noether’s theorem

```sh
cargo run -- prove examples/noether_rotation.phy
```

The emitted proof applies [Kinetheorix.noether](https://github.com/PAMF2/kinetheorix/blob/main/PhysicsLib/Noether.lean). The CLI uses zero boundary term. The underlying theorem also allows variations that are total derivatives.

## Break rotational symmetry

```sh
cargo run -- derive benchmarks/broken_rotation.phy
```

Doubling the stiffness along one axis leaves `delta L = -mass*omega^2*x*y`. The compiler rejects this proposed symmetry before calling Lean.
