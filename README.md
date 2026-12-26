# evo-rs

Evolutionary optimization in Rust. GA, DE, NSGA-II, GP. When gradient descent can't help you.

[![crates.io](https://img.shields.io/badge/crates.io-0.1.1-orange)](https://crates.io/crates/evo-rs)

[![docs](https://docs.rs/evo-rs/badge.svg)](https://docs.rs/evo-rs)

## What's inside

- **Genetic algorithms** — tournament, roulette and rank selection; single-point, two-point, uniform and blend crossover; gaussian and uniform mutation
- **Differential evolution** — DE/rand/1, DE/best/1 and DE/rand/2 with fixed F and CR
- **NSGA-II** — multi-objective optimization with crowding distance and non-dominated sorting
- **Genetic programming** — random trees, evaluation, subtree crossover and mutation (the operators, not a run loop)

All components are modular — mix and match operators to build the optimizer your problem needs.

Fitness and objectives are **maximized**.

## Install

```toml
[dependencies]
evo-rs = "0.1.1"
```

## Quick start

### Genetic Algorithm

```rust
use evo_rs::{rastrigin, run_ga, GAConfig};

// `rastrigin` here is negated, so bigger is better and 0 is the best.
let config = GAConfig {
    pop_size: 200,
    max_generations: 500,
    bounds: vec![(-5.12, 5.12)],
    ..Default::default()
};

let result = run_ga(&config, &rastrigin);
println!("Best fitness: {:?}", result.best_individual.fitness);
```

### NSGA-II (multi-objective)

```rust
use evo_rs::{run_nsga2, NSGA2Config};

let objectives: Vec<Box<dyn Fn(&[f64]) -> f64>> = vec![
    Box::new(|x| -x[0].powi(2)),
    Box::new(|x| -(x[0] - 1.0).powi(2)),
];
let result = run_nsga2(&NSGA2Config::default(), &objectives);
println!("{} solutions", result.final_population.len());
```

## Rules for bad input

- A list of bounds shorter than the genome repeats.
- `try_run_ga`, `try_run_de` and `try_run_nsga2` say why a configuration cannot run. The plain functions return an empty result.
- A NaN fitness counts as the worst.

These are stochastic searches. A result is the best point seen, not a proven optimum.

## Version history

| Version | Released | Changes |
|---|---|---|
| 0.1.1 | see crates.io | No hangs or panics on small runs. Genes stay in bounds. NSGA-II picks the better parent. MIT licence. |
| 0.1.0 | see crates.io | First release. |

## License

MIT
