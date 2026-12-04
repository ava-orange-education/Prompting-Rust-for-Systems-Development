use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn parse_benchmark(c: &mut Criterion) {
    let input = load_test_data();
    c.bench_function("parse_records", |b| {
        b.iter(|| parse_records(black_box(&input)))
    });
}

criterion_group!(benches, parse_benchmark);
criterion_main!(benches);
