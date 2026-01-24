# Parameter Function
This crate enables dynamic parameters calculated analytically.
For any constructed function, it is possible to calculate:
- The value of the function at a given point
- The integral of the function at that point

Features:
- Abstraction over basic functions and transformations
- Multiple base functions (polynomial, trigonometric, etc.)
- Scaling and shifting operators
- Clamping support
- Dynamic extension via trait objects (*beta feature*)
- Serialization and deserialization with Serde [^1]
- Built-in error handling
- Support for both f32 and f64 data types
- Feature to disable input validation (to boost performance)

[^1]: Only for supported functions (all except dynamic ones)

## Quality of Life
- Benchmarks: run with **cargo bench --features benchmarking**
- Builder: a builder is avaiable in order to make simpler the build of the functions
- 
## Use Cases
- Time-dependent parameters or parameters based on runtime values
    - The integral is especially useful for calculating time-dependent parameters, such as an entity's position after movement with changing speed
- Runtime switching of function calculation

## Limitations
- Reflection not implemented

## Future Plans
- Reflection support for Bevy
- Optimization
- Additional functions
- Support for derivatives
- Keep working on usability

## Benchmark
To run the benchmark:
- f32: *cargo bench --features benchmarking*
- f64: *cargo bench --features benchmarking,f64*
