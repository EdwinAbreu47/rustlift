use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rustlift_json::{dumps_value, loads_str};

fn bench_json(c: &mut Criterion) {
    let sample = r#"{"id":42,"name":"RustLift","active":true,"scores":[1.5,2.5,3.5,4.5],"meta":{"env":"prod","region":"us-east-1"}}"#;
    let parsed = loads_str(sample).unwrap();

    c.bench_function("rustlift_json_loads_small", |b| {
        b.iter(|| loads_str(black_box(sample)).unwrap())
    });

    c.bench_function("rustlift_json_dumps_small", |b| {
        b.iter(|| dumps_value(black_box(&parsed)).unwrap())
    });
}

criterion_group!(benches, bench_json);
criterion_main!(benches);
