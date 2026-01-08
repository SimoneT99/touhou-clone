use parameter_function::*;

fn main() {
    // Run registered benchmarks.
    divan::main();
}

#[cfg(feature = "benchmarking")]
#[cfg(not(feature = "f64"))]
mod math_baselines_f64 {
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

    #[divan::bench]
    fn power_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                (
                    rng.random_range(0.0..10.0) as f32,
                    rng.random_range(0.0..5.0) as f32,
                )
            })
            .bench_values(|(base, exponent)| base.powf(exponent));
    }

    #[divan::bench]
    fn sqrt_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.0..1000.0) as f32
            })
            .bench_values(|value| value.sqrt());
    }

    #[divan::bench]
    fn log_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(1.0..1000.0) as f32 // avoid log(0)
            })
            .bench_values(|value| value.ln());
    }

    #[divan::bench]
    fn sin_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.0..1000.0) as f32
            })
            .bench_values(|value| value.sin());
    }

    #[divan::bench]
    fn cos_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.0..1000.0) as f32
            })
            .bench_values(|value| value.cos());
    }

    #[divan::bench]
    fn tan_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.0..1000.0) as f32
            })
            .bench_values(|value| value.tan());
    }
}


#[cfg(feature = "benchmarking")]
#[cfg(feature = "f64")]
mod math_baselines_f64 {
    use super::*;
    use rand::Rng;


    #[divan::bench]
    fn addition_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                (
                    rng.random_range(0.0..1000.0) as f64,
                    rng.random_range(0.0..1000.0) as f64,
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
                    rng.random_range(0.0..1000.0) as f64,
                    rng.random_range(0.0..1000.0) as f64,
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
                    rng.random_range(0.0..1000.0) as f64,
                    rng.random_range(0.0..1000.0) as f64,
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
                    rng.random_range(1.0..1000.0) as f64, // avoid division by zero
                    rng.random_range(1.0..1000.0) as f64,
                )
            })
            .bench_values(|(a, b)| a / b);
    }

    #[divan::bench]
    fn power_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                (
                    rng.random_range(0.0..10.0) as f64,
                    rng.random_range(0.0..5.0) as f64,
                )
            })
            .bench_values(|(base, exponent)| base.powf(exponent));
    }

    #[divan::bench]
    fn sqrt_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.0..1000.0) as f64
            })
            .bench_values(|value| value.sqrt());
    }

    #[divan::bench]
    fn log_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(1.0..1000.0) as f64 // avoid log(0)
            })
            .bench_values(|value| value.ln());
    }


    #[divan::bench]
    fn sin_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.0..1000.0) as f64
            })
            .bench_values(|value| value.sin());
    }

    #[divan::bench]
    fn cos_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.0..1000.0) as f64
            })
            .bench_values(|value| value.cos());
    }

    #[divan::bench]
    fn tan_benchmark(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.0..1000.0) as f64
            })
            .bench_values(|value| value.tan());
    }
}
