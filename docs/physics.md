# What does the conservation proof establish?

For the [isotropic oscillator](../examples/noether_rotation.phy), the generator is ξ = (−y, x). Its time derivative is (−vy, vx). The position and velocity terms in the first variation each cancel. Replacing the y stiffness by twice its original value leaves −mω²xy, which is nonzero as a polynomial. [That model](../benchmarks/broken_rotation.phy) fails before Lean runs. Particular trajectories may still have constant angular momentum.

## From a model to a theorem

1. Pair every coordinate with its velocity in the Lagrangian. Supply all rates, including accelerations. The compiler checks dimensions, q′ = v and each Euler–Lagrange identity along those rates.
2. The compiler differentiates the polynomial L to obtain p = ∂L/∂v and F = ∂L/∂q. With no generator it proposes energy Σ pv − L. With a position-dependent generator it checks Σ (Fξ + pξ′) = 0 and proposes Σ pξ. Omitted components are zero.
3. For explicit symmetries the generated Lean proof establishes the derivative and cancellation obligations and applies [Kinetheorix.noether](../PhysicsLib/Noether.lean). The library handles any finite index type and permits a boundary term B if the first variation equals B′. Then Σ pξ − B is constant. The compiler uses B = 0.
4. Lean checks equality at arbitrary real times for trajectories satisfying the hypotheses. Existence, the Rust translation and physical adequacy remain separate questions. The CLI supports autonomous polynomial mechanics. Field theories and general variations of an action are outside this fragment.

## Components and units

[Cartesian tensors](../examples/rotating_tensor.phy) use row-major components. The digits in `tensor2` and `tensor3` give the side length. Both have rank two. `contract S T` sums pairwise products over both indices. The [library](../PhysicsLib/Tensor.lean) also proves that a symmetric tensor contracts to zero with a skew-symmetric tensor.

The [units bridge](../PhysicsLib/Units.lean) expresses current as charge divided by time and preserves amount and luminous intensity separately. The `physlean` command exports dimensions and round-trip proofs. Only the [pinned dimension module](../vendor/README.md) is included. A round trip checks the representation of units and says nothing about a measured value.
