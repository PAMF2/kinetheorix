# Language syntax

Find declarations, supported operations and file conventions.

## File conventions

Write UTF-8 text with one declaration per line. `#` starts a comment. Identifiers begin with an ASCII letter and contain letters, digits or underscores. Unit names are reserved. Use explicit multiplication and parentheses for grouping.

## Program families

| Family | Declarations | Final operation |
|---|---|---|
| Numerical | `let` | `print NAME` |
| Single identity | optional `real`, `symbol`, `let`, `assume` | `prove` |
| Named theorem | `theorem`, `symbol`, `assume`, `use`, `have` | `prove` then `end` |
| Dynamics | `symbol`, `state`, `rate` | `observe`, `conserve`, `balance` or `lagrangian` |
| Experiment | `input`, `positive`, `count`, `let` | `measure` and optional `reference` |
| Challenge | theorem context | `goal RELATION` |
| Submission | optional `use` and `have` | `finish by TACTIC` |

A single symbolic identity defaults to integers. Put `real` before declarations for real arithmetic. Named theorem blocks use real values. See [theorems](theorems.html) for imports and assumptions.

## Units and operators

Base units are `kg`, `m`, `s`, `A`, `K`, `mol` and `cd`. Derived units are `Hz`, `N`, `Pa`, `J`, `W`, `C`, `V`, `ohm`, `T` and `F`. Use `1` for dimensionless inputs.

Use `+`, `-`, `*`, `/` and `^`. Numeric mode supports `sqrt`, `sin`, `cos` and `exp` subject to dimensional checks. In polynomial proofs use positive integer literal divisors. The expression parser enforces size limits.

Named theorem relations support `==`, `<`, `>`, `<=` and `>=`. Proof tactics are `ring`, `grind`, `linarith`, `nlinarith` and `positivity`. See [tactic selection](tactics.html).

## Dynamics extensions

- `balance Q == R` asserts that the time derivative of Q is R. R must have dimensions of Q divided by time. See [energy transport](transport.html).
- `vector2` and `vector3` represent Cartesian vectors. Use `dot` or planar `det`.
- `tensor2` and `tensor3` are square rank-two arrays. Use `contract` for a double contraction.
- `symmetry q = EXPR` supplies a generator component before `lagrangian q v, ... = EXPR`.
- `wave_ring N` is a complete standalone program with 3 to 8 sites.

## Scenario files

Set every input once with `set NAME = EXPR`. Supply a positive `step` in seconds and a `steps` count from 1 to 1,000,000.

[scenarios/spring.txt](https://github.com/PAMF2/kinetheorix/blob/main/scenarios/spring.txt)

```txt
set mass=2*kg
set omega=1*Hz
set x=1*m
set v=0*m/s
step 0.01*s
steps 1000
```
