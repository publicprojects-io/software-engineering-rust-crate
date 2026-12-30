# Benchmarks

Most formulas in this crate are small, allocation-free scalar calculations.
The explicit exceptions that allocate on the heap are:

- APIs that intentionally return a `Vec` (such as
  `space_framework::missing_dimensions`), and
- `documentation_and_knowledge_metrics::bus_factor`, which returns
  `Option<usize>` but allocates an `O(n)` temporary `Vec<f64>` copy of the
  caller's slice (preserving caller input immutability) and sorts it in
  `O(n log n)` worst-case time before scanning to the critical threshold.

Performance is normally dominated by the caller's data acquisition, so
benchmarks are diagnostic rather than an API promise. For collection scaling,
`benches/metrics.rs` includes a dedicated size-parameterized Criterion group
(`bus_factor`) measuring representative contributor counts with inputs
prepared outside the timed loop and hidden behind `std::hint::black_box`.

Run all benchmark harnesses with:

```sh
bin/test-benchmarks
```

Record the toolchain, CPU, operating system, power mode, and command with any
published result. Compare results from the same machine and toolchain; timings
from unlike environments are not directly comparable. Generated reports belong
under `target/` and are not committed.
