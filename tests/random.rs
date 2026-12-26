//! Operators against direct definitions, and runs on random configurations.
#![allow(clippy::type_complexity)]
use evo_rs::*;
use rand::{rngs::StdRng, Rng, SeedableRng};

fn individuals(rng: &mut StdRng, n: usize) -> Population {
    (0..n)
        .map(|_| {
            let objectives = vec![rng.gen_range(0..5) as f64, rng.gen_range(0..5) as f64];
            Individual::new(vec![0.0]).with_objectives(objectives)
        })
        .collect()
}

#[test]
fn non_dominated_sort_matches_peeling() {
    let mut rng = StdRng::seed_from_u64(31);
    for _ in 0..300 {
        let n = rng.gen_range(1..12);
        let mut pop = individuals(&mut rng, n);
        let mut left: Vec<usize> = (0..n).collect();
        for front in fast_non_dominated_sort(&mut pop) {
            let beaten = |i: usize| {
                left.iter()
                    .any(|&j| dominates(&pop[j].objectives, &pop[i].objectives))
            };
            let mut want: Vec<usize> = left.iter().copied().filter(|&i| !beaten(i)).collect();
            let mut got = front.clone();
            got.sort_unstable();
            want.sort_unstable();
            assert_eq!(got, want);
            left.retain(|i| !front.contains(i));
        }
        assert!(left.is_empty());
    }
}

#[test]
fn roulette_frequencies_match_shifted_fitness() {
    let mut rng = StdRng::seed_from_u64(32);
    for _ in 0..20 {
        let fitness: Vec<f64> = (0..4).map(|_| rng.gen_range(-10.0..10.0)).collect();
        let pop: Population = fitness
            .iter()
            .map(|&f| Individual::new(vec![]).with_fitness(f))
            .collect();
        let low = fitness.iter().copied().fold(0.0, f64::min);
        let total: f64 = fitness.iter().map(|f| f - low).sum();
        let mut counts = [0usize; 4];
        for _ in 0..20_000 {
            counts[roulette_wheel_selection(&pop, &mut rng)] += 1;
        }
        for i in 0..4 {
            let want = (fitness[i] - low) / total;
            assert!((counts[i] as f64 / 20_000.0 - want).abs() < 0.02);
        }
    }
}

#[test]
fn every_run_stays_inside_its_bounds() {
    let mut rng = StdRng::seed_from_u64(33);
    for _ in 0..40 {
        let genome_len = rng.gen_range(1..6);
        let low = rng.gen_range(-3.0..3.0);
        let bounds = vec![(low, low + rng.gen_range(0.0..2.0))];
        let inside = |g: &[f64]| {
            g.len() == genome_len && g.iter().all(|&v| v >= bounds[0].0 && v <= bounds[0].1)
        };
        let ga = try_run_ga(
            &GAConfig {
                pop_size: 10,
                genome_len,
                bounds: bounds.clone(),
                max_generations: 5,
                crossover: CrossoverMethod::Blend { alpha: 0.5 },
                ..Default::default()
            },
            &sphere,
        )
        .unwrap();
        assert!(inside(&ga.best_individual.genome));
        let de = try_run_de(
            &DEConfig {
                pop_size: 8,
                genome_len,
                bounds: bounds.clone(),
                max_generations: 5,
                ..Default::default()
            },
            &sphere,
        )
        .unwrap();
        assert!(inside(&de.best_individual.genome));
        let goals: Vec<Box<dyn Fn(&[f64]) -> f64>> =
            vec![Box::new(|x| x[0]), Box::new(|_| f64::NAN)];
        let nsga = try_run_nsga2(
            &NSGA2Config {
                pop_size: 8,
                genome_len,
                bounds: bounds.clone(),
                max_generations: 5,
                ..Default::default()
            },
            &goals,
        )
        .unwrap();
        assert!(nsga.final_population.iter().all(|i| inside(&i.genome)));
    }
}

#[test]
fn bad_configurations_are_errors() {
    let de = DEConfig {
        pop_size: 3,
        ..Default::default()
    };
    assert!(try_run_de(&de, &sphere).is_err());
    let ga = GAConfig {
        bounds: vec![],
        ..Default::default()
    };
    assert!(try_run_ga(&ga, &sphere).is_err());
    assert!(run_ga(&ga, &sphere).best_individual.genome.is_empty());
}
