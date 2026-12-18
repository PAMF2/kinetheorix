# Choose a tactic

Pick a proof strategy from the shape of the goal.

## Match the tactic to the goal

| Tactic | Use it for | Example |
|---|---|---|
| `ring` | Polynomial identities without premises | Expand a squared sum |
| `linarith` | Linear consequences of equalities and inequalities | Combine two lower bounds |
| `nlinarith` | Polynomial inequalities | Use nonnegative squares |
| `positivity` | Signs determined by expression structure | Prove a squared speed is nonnegative |
| `grind` | Equalities and arithmetic with hypotheses | Substitute the equations of motion |

## Build intermediate steps

[examples/mechanics.phy](https://github.com/PAMF2/kinetheorix/blob/main/examples/mechanics.phy)

```phy
# A lemma about displacement and the difference of squared speeds.
theorem difference
symbol u = m/s
symbol v = m/s
prove (v-u)*(v+u) == v^2-u^2 by ring
end

# Constant acceleration. The two kinematic equations are assumptions.
theorem workEnergy
symbol mass = kg
symbol initial = m/s
symbol final = m/s
symbol acceleration = m/s^2
symbol duration = s
symbol displacement = m
assume final-initial == acceleration*duration
assume 2*displacement == (initial+final)*duration
use difference initial final
have final^2-initial^2 == 2*acceleration*displacement by grind
prove mass*(final^2-initial^2) == 2*mass*acceleration*displacement by grind
end
```

`difference` is independent of the motion model. The work–energy proof uses it to factor a difference of squares and then substitutes the kinematic hypotheses. Give an intermediate fact with `have` when the final tactic cannot see the needed identity.

## Diagnose a failure

1. Print the Lean source with `cargo run -- lean examples/mechanics.phy`.
2. Identify which premise, intermediate step or final claim failed.
3. Check the order of arguments and whether you need a sign assumption.
4. Add an intermediate result or change the tactic. Keep the goal fixed when submitting a solution.

A tactic failure alone does not disprove a proposition. See [common diagnostics](troubleshooting.html).
