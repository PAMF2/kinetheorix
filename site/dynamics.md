# Dynamics and simulation

Turn a system of differential equations into a numerical trajectory.

## Specify the state

A `symbol` remains constant. A `state` evolves. Supply one `rate` per state, in units of that state divided by seconds. Use `observe` to record a quantity or `conserve` to propose a theorem.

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

## Choose initial conditions

Keep numerical inputs in a separate scenario. The following file starts the spring one meter from equilibrium and at rest.

[scenarios/spring.txt](https://github.com/PAMF2/kinetheorix/blob/main/scenarios/spring.txt)

```txt
set mass=2*kg
set omega=1*Hz
set x=1*m
set v=0*m/s
step 0.01*s
steps 1000
```

## Run the solver

```sh
cargo run -- simulate examples/spring.phy scenarios/spring.txt > spring.csv
```

The fixed-step fourth-order Runge–Kutta solver writes the initial sample and one row per step. Expect 1,001 samples over ten seconds. The first data row is shown below.

```text
time [s],x [m],v [m s^-1],candidate [kg m^2 s^-2],change
0,1,0,1,0
```

The fourth column starts at one joule. The last column is the signed change since time zero. State columns follow the order of rate declarations.

## Check convergence

Repeat the run with `step 0.005*s` and `steps 2000`. Compare both runs at the same physical times against `x(t) = cos(t)` in meters. A smaller step should reduce the error until rounding dominates. See [the benchmark methodology](https://github.com/PAMF2/kinetheorix/tree/main/benchmarks) for the automated check.
