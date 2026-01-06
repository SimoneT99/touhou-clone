use parameter_function::*;

fn main() {
    // Run registered benchmarks.
    divan::main();
}

#[cfg(feature = "benchmarking")]
mod math_baselines {
    use super::*;
    use rand::Rng;


    #[divan::bench]
    fn addition_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                (
                    rng.random_range(0.0..1000.0) as f32,
                    rng.random_range(0.0..1000.0) as f32,
                )
            })
            .bench_values(|(a, b)| a + b);
    }

    #[divan::bench]
    fn subtraction_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                (
                    rng.random_range(0.0..1000.0) as f32,
                    rng.random_range(0.0..1000.0) as f32,
                )
            })
            .bench_values(|(a, b)| a - b);
    }

    #[divan::bench]
    fn multiplication_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                (
                    rng.random_range(0.0..1000.0) as f32,
                    rng.random_range(0.0..1000.0) as f32,
                )
            })
            .bench_values(|(a, b)| a * b);
    }

    #[divan::bench]
    fn division_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                (
                    rng.random_range(1.0..1000.0) as f32, // avoid division by zero
                    rng.random_range(1.0..1000.0) as f32,
                )
            })
            .bench_values(|(a, b)| a / b);
    }
}
