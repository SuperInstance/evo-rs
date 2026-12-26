#![allow(clippy::type_complexity)]
use evo_rs::*;
use rand::{rngs::StdRng, SeedableRng};

fn pop(fitness: &[f64]) -> Population {
    fitness
        .iter()
        .map(|&f| Individual::new(vec![0.0]).with_fitness(f))
        .collect()
}

/// Run on a thread, so that an endless loop fails instead of hanging.
#[test]
fn de_with_three_members_ends() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        run_de(
            &DEConfig {
                pop_size: 3,
                max_generations: 1,
                ..Default::default()
            },
            &sphere,
        );
        tx.send(()).unwrap();
    });
    assert!(rx.recv_timeout(std::time::Duration::from_secs(5)).is_ok());
}

#[test]
fn genome_has_the_length_asked_for() {
    let config = GAConfig {
        genome_len: 30,
        max_generations: 1,
        ..Default::default()
    };
    assert_eq!(run_ga(&config, &sphere).best_individual.genome.len(), 30);
}

#[test]
fn mutation_stays_in_bounds() {
    let config = GAConfig {
        bounds: vec![(0.0, 1.0); 10],
        max_generations: 50,
        ..Default::default()
    };
    let r = run_ga(&config, &|x| x.iter().sum());
    assert!(r
        .best_individual
        .genome
        .iter()
        .all(|g| (0.0..=1.0).contains(g)));
}

#[test]
fn tournament_of_hopeless_individuals() {
    let mut rng = StdRng::seed_from_u64(1);
    let p = pop(&[f64::NEG_INFINITY; 3]);
    assert!(tournament_selection(&p, 3, &mut rng) < 3);
}

#[test]
fn single_point_on_one_gene() {
    let mut rng = StdRng::seed_from_u64(1);
    let a = Individual::new(vec![1.0]);
    let (c, _) = single_point_crossover(&a, &a, &mut rng);
    assert_eq!(c.genome, [1.0]);
}

#[test]
fn roulette_prefers_the_better_negative_fitness() {
    let mut rng = StdRng::seed_from_u64(1);
    let p = pop(&[-100.0, -1.0]);
    let better = (0..1000)
        .filter(|_| roulette_wheel_selection(&p, &mut rng) == 1)
        .count();
    assert!(better > 900, "{better}");
}

#[test]
fn sharing_penalises_crowding_with_negative_fitness() {
    let mut p = pop(&[-1.0, -1.0, -1.0]);
    p[2].genome = vec![10.0];
    fitness_sharing(&mut p, 1.0);
    assert!(p[0].fitness < p[2].fitness);
}

/// With one objective, choosing the better parent climbs fast.
#[test]
fn nsga2_selects_the_better_parent() {
    let config = NSGA2Config {
        pop_size: 200,
        genome_len: 40,
        bounds: vec![(0.0, 1.0); 40],
        max_generations: 8,
        mutation_rate: 0.02,
        ..Default::default()
    };
    let goals: Vec<Box<dyn Fn(&[f64]) -> f64>> = vec![Box::new(|x| x.iter().sum())];
    let r = run_nsga2(&config, &goals);
    let best = r.final_population.iter().map(|i| i.objectives[0]);
    let best = best.fold(f64::NEG_INFINITY, f64::max);
    assert!(best > 39.4, "{best}");
}
