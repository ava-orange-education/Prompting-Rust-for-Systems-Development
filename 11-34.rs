use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_parse(c: &mut Criterion) {
    let json = r#"{
        "name": "example",
        "values": [1, 2, 3, 4, 5],
        "nested": {
            "active": true,
            "count": 42
        }
    }"#;

    c.bench_function("parse_json", |b| {
        b.iter(|| parse(black_box(json)))
    });
}

criterion_group!(benches, benchmark_parse);
criterion_main!(benches);
