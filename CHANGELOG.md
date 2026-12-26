# Changelog

## 0.1.1

- `run_de` with too small a population looped forever.
- A genome longer than the bounds list was silently shortened.
- GA and NSGA-II mutation and crossover could leave the bounds.
- NSGA-II picked the worse of two parents.
- Roulette selection was uniform when all fitness was negative; fitness sharing rewarded crowding then.
- Tournament with all `-inf` fitness, one-gene single-point crossover and NaN fitness no longer panic.
- Added `try_run_ga`, `try_run_de`, `try_run_nsga2` and `EvoError`.
- README examples now use the real API. Removed claims of bit-flip mutation and adaptive DE/current-to-best.
- Licence is now MIT.
