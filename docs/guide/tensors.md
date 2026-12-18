## Cartesian vectors

Declare a two- or three-component state with `vector2` or `vector3`. The rate supplies comma-separated components. Here a complex amplitude is encoded by its real and imaginary parts.

{{examples/quantum.phy}}

```sh
cargo run -- prove examples/quantum.phy
```

The dot product of the vector with itself is its squared norm. Use `det` for two planar vectors.

## Tensor contraction

Both `tensor2` and `tensor3` describe rank-two tensors. The digit is the side length. Components appear in row-major order.

{{examples/rotating_tensor.phy}}

`contract stress stress` sums the squared components. In an orthonormal Cartesian frame this gives the squared Frobenius norm.

## Periodic chains

{{examples/wave_ring.phy}}

The declaration expands to four masses with springs between nearest neighbors, including the last and first sites. Use 3 to 8 sites. Each site has displacement `q0`, `q1`, … and velocity `v0`, `v1`, … .

```sh
cargo run -- simulate examples/wave_ring.phy scenarios/wave_ring.txt
cargo run -- prove examples/wave_ring.phy
```

The proof concerns a discrete set of masses in continuous time. The [continuous string theorem](https://github.com/PAMF2/kinetheorix/blob/main/PhysicsLib/Wave.lean) separately proves a local energy balance. Convergence between the models remains a separate question.
