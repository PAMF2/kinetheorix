# Write a theorem

State exactly what follows from your assumptions and reuse the result.

## State a bound

A named theorem quantifies over real-valued symbols. State the mass assumption explicitly. Negative mass would invalidate this claim for a nonzero velocity.

[examples/energy_bounds.phy](https://github.com/PAMF2/kinetheorix/blob/main/examples/energy_bounds.phy)

```phy
# This bound holds for every real velocity and nonnegative mass.
theorem kineticNonnegative
symbol mass = kg
symbol velocity = m/s
assume mass >= 0*kg
prove mass*velocity^2/2 >= 0*J by positivity
end
```

```sh
cargo run -- prove examples/energy_bounds.phy
```

## Import a lemma

An import names a sibling file without the .phy extension. Put imports before theorem declarations. Imports are deduplicated and cycles are rejected.

[examples/total_energy.phy](https://github.com/PAMF2/kinetheorix/blob/main/examples/total_energy.phy)

```phy
import energy_bounds

# Use the imported inequality and a measured lower bound for potential energy.
theorem totalEnergyFloor
symbol mass = kg
symbol velocity = m/s
symbol potential = J
symbol floorEnergy = J
assume mass >= 0*kg
assume potential >= floorEnergy
use kineticNonnegative mass velocity
have mass*velocity^2/2 >= 0*J by grind
prove mass*velocity^2/2 + potential >= floorEnergy by linarith
end
```

```sh
cargo run -- prove examples/total_energy.phy
```

`use` supplies arguments in declaration order. The compiler checks their dimensions. Here the imported lemma still requires a nonnegative mass. The following `have` uses that assumption to obtain a bound, then `linarith` combines it with the potential energy floor.

## Discharge premises directly

To ask a tactic to check each premise at the call site, append `by` and its name to `use`. For the following fixed challenge the second assumption rearranges to the bound needed by the first lemma.

[challenges/gap.phy](https://github.com/PAMF2/kinetheorix/blob/main/challenges/gap.phy)

```phy
theorem lowerBound
symbol ground = J
symbol excited = J
symbol delta = J
assume delta > 0*J
assume excited >= ground+delta
prove excited > ground by linarith
end

theorem separated
symbol vacuum = J
symbol first = J
symbol bound = J
assume bound > 0*J
assume first-vacuum >= bound
goal first-vacuum > 0*J
```

[challenges/solutions/gap.phy](https://github.com/PAMF2/kinetheorix/blob/main/challenges/solutions/gap.phy)

```phy
use lowerBound vacuum first bound by linarith
finish by linarith
```

The final block in a challenge ends in `goal`. An ordinary theorem ends with `prove` followed by `end`. See [submit a solution](solutions.html) to run this example.
