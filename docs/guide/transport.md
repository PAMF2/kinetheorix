## Is the total energy current constant?

For a four-site Fermi–Pasta–Ulam–Tsingou (FPUT) ring, **the answer depends on the interaction**. With harmonic springs the sum of bond currents stays constant. Adding a quartic term to the potential permits this sum to change even at zero total momentum. We check the derivative and one exact initial state below.

Energy is what the system stores. Current measures how quickly energy crosses bonds. Conservation of the first does not require the second to stay fixed.

## Define the model

Index sites cyclically from 0 through 3. Let rᵢ be the extension of bond i and vᵢ the velocity of mass i. Write f(r) = k r + β r³ for force per unit mass. Both k and β are mass-normalized. The equations are

- rᵢ′ = vᵢ₊₁ − vᵢ
- vᵢ′ = f(rᵢ) − f(rᵢ₋₁)

Split each bond's potential energy equally between its endpoints. The resulting sum of directed bond currents is **J = −(m/2) Σᵢ (vᵢ + vᵢ₊₁) f(rᵢ)**. We use the sum, without dividing by four.

## Derive the rate

Differentiating J gives two sums. In the acceleration term, products of neighboring forces cancel in pairs around the ring. The remaining term uses f′(r) = k + 3βr². Its part proportional to k telescopes, leaving the exact law

> **J′ = −(3mβ/2) Σᵢ rᵢ² (vᵢ₊₁² − vᵢ²)**

Setting β to zero makes the derivative vanish at all times. For a nonlinear spring the remaining terms need not cancel.

## Verify the derivative

The declaration `balance Q == R` asks Lean to verify that the derivative of Q is R. It checks a rate of change, whereas `conserve Q` asks for equality at arbitrary times. R must have the dimensions of Q divided by time.

{{examples/fput_current.phy}}

```sh
cargo run -- derive examples/fput_current.phy
cargo run -- prove examples/fput_current.phy
```

The symbolic calculation ends with `balance residual = 0`. This is the difference between the calculated and proposed derivatives. The derivative itself can be nonzero. Lean verifies `balanceLaw` independently using the product and power rules.

## Evaluate a witness

Use extensions (1, −1, 0, 0) m and velocities (1, 0, 0, −1) m/s. Their sums vanish as required for zero net extension and momentum. Only the first bond contributes to the weighted difference of squared speeds. For m = 1 kg and β = 1 m⁻² s⁻², **J′(0) = 3/2 W/s**.

{{examples/fput_witness.phy}}

```sh
cargo run -- prove examples/fput_witness.phy
```

Lean checks the rate expression at this state. A regression test checks that the expression in the witness is identical to the right side of the balance law. The two checks are separate. They assume a differentiable solution passing through the specified state and do not construct that solution.

## Compare with simulation

```sh
cargo run -- simulate examples/fput_current.phy scenarios/fput.txt
```

Read the current from the candidate column. With step h = 0.0001 s, the initial current is −1 W. Use the first three samples to estimate the slope.

```text
J'(0) ≈ (−3 J(0) + 4 J(h) − J(2h)) / (2h)
```

The numerical benchmark checks the estimate against 1.5 W/s within 0.000001 W/s. For a negative control, `cargo run -- prove benchmarks/wrong_balance.phy` deliberately reverses a velocity sign in a simpler model. The units still match and Lean rejects the derivative.

## What remains open

The [research challenge](challenges.html#fput) asks how thermal conductivity scales with system size in a symmetric chain. The [transport review](https://arxiv.org/abs/2602.15512) discusses evidence for an exponent of 2/5. A finite ring and one instant do not control a large-system limit or the long-time decay of current correlations.
