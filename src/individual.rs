use serde::{Deserialize, Serialize};

/// A single individual in the population, represented as a real-valued genome.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Individual {
    pub genome: Vec<f64>,
    pub fitness: Option<f64>,
    pub objectives: Vec<f64>,
    pub rank: Option<usize>,
    pub crowding_distance: f64,
}

impl Individual {
    pub fn new(genome: Vec<f64>) -> Self {
        let len = genome.len();
        Self {
            genome,
            fitness: None,
            objectives: vec![0.0; len.min(1)],
            rank: None,
            crowding_distance: 0.0,
        }
    }

    pub fn random(len: usize, bounds: &[(f64, f64)], rng: &mut impl rand::Rng) -> Self {
        // A shorter list of bounds repeats. No bounds gives an empty genome.
        let genome: Vec<f64> = bounds
            .iter()
            .cycle()
            .take(len)
            .map(|&(lo, hi)| {
                if lo < hi && (hi - lo).is_finite() {
                    rng.gen_range(lo..=hi)
                } else {
                    lo
                }
            })
            .collect();
        Self::new(genome)
    }

    pub fn with_fitness(mut self, fitness: f64) -> Self {
        self.fitness = Some(fitness);
        self
    }

    pub fn with_objectives(mut self, objectives: Vec<f64>) -> Self {
        self.objectives = objectives;
        self
    }

    pub fn len(&self) -> usize {
        self.genome.len()
    }

    pub fn is_empty(&self) -> bool {
        self.genome.is_empty()
    }
}

/// A population of individuals.
pub type Population = Vec<Individual>;

/// Why a run cannot start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvoError(pub &'static str);

impl std::fmt::Display for EvoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for EvoError {}

pub(crate) fn check_shape(
    pop_size: usize,
    genome_len: usize,
    bounds: &[(f64, f64)],
) -> Result<(), EvoError> {
    if pop_size == 0 || genome_len == 0 {
        return Err(EvoError("pop_size and genome_len must be above zero"));
    }
    if bounds.is_empty()
        || !bounds
            .iter()
            .all(|&(lo, hi)| lo <= hi && (hi - lo).is_finite())
    {
        return Err(EvoError("bounds must be finite pairs with low <= high"));
    }
    Ok(())
}

/// Clip each gene to its bounds (the list repeats, as in [`Individual::random`]).
pub(crate) fn clip(genome: &mut [f64], bounds: &[(f64, f64)]) {
    for (gene, &(lo, hi)) in genome.iter_mut().zip(bounds.iter().cycle()) {
        *gene = gene.max(lo).min(hi);
    }
}

/// NaN fitness counts as the worst there is.
pub(crate) fn worst_if_nan(value: f64) -> f64 {
    if value.is_nan() {
        f64::NEG_INFINITY
    } else {
        value
    }
}

/// An individual's fitness for comparisons; none or NaN is the worst.
pub(crate) fn key(ind: &Individual) -> f64 {
    worst_if_nan(ind.fitness.unwrap_or(f64::NEG_INFINITY))
}

/// The result of a run that could not start.
pub(crate) fn no_individual() -> Individual {
    Individual::new(Vec::new())
}

/// Evaluate fitness for the entire population.
pub fn evaluate_population(pop: &mut Population, fitness_fn: &dyn Fn(&[f64]) -> f64) {
    for ind in pop.iter_mut() {
        if ind.fitness.is_none() {
            ind.fitness = Some(worst_if_nan(fitness_fn(&ind.genome)));
        }
    }
}
