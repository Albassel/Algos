
use std::time::Duration;
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use algos::{lev_distance, levenshtein_ascii_unsafe, levenshtein};

static  CASES: [(&str, &str); 16] = [
    ("", ""),
    ("abc", "abc"),

    // Empty
    ("", "abcdef"),
    ("abc", ""),

    // single character variation
    ("a", "b"),
    ("a", "ab"),
    ("ab", "a"),
    ("a", "ba"),

    // insert and delete
    ("abc", "ab"),
    ("ab", "abc"),
    ("abcd", "abc"),

    ("kitten", "sitting"),
    ("flaw", "lawn"),
    ("gumbo", "gambol"),
    ("book", "back"),
    ("distance", "instance")
  ];


fn basic(c: &mut Criterion) {
  c.benchmark_group("basic")
  .bench_function("basic", |b| b.iter(|| {
    for (a, b) in &CASES {
      black_box(lev_distance(a, b));
    }
  }));

  c.benchmark_group("basic")
  .bench_function("basic_large_input", |b| b.iter_batched_ref(|| {
      ("a".repeat(1024), "b".repeat(1024))
  },|(a, b)| {
    black_box(lev_distance(a, b));
  }, criterion::BatchSize::SmallInput));
}



fn memory_efficient(c: &mut Criterion) {
  c.benchmark_group("memory_efficient")
  .bench_function("basic", |b| b.iter(|| {
    for (a, b) in &CASES {
      black_box(levenshtein(a, b));
    }
  }));

  c.benchmark_group("basic")
  .bench_function("memory_efficient_large_input", |b| b.iter_batched_ref(|| {
      ("a".repeat(1024), "b".repeat(1024))
  },|(a, b)| {
    black_box(levenshtein(a, b));
  }, criterion::BatchSize::SmallInput));
}




fn byte_wise(c: &mut Criterion) {
  c.benchmark_group("byte_wise")
  .bench_function("basic", |b| b.iter(|| {
    for (a, b) in &CASES {
      black_box(unsafe {levenshtein_ascii_unsafe(a, b)});
    }
  }));
}





const WARMUP: Duration = Duration::from_millis(100);
const MTIME: Duration = Duration::from_millis(100);
const SAMPLES: usize = 200;
criterion_group!{
    name = benches;
    config = Criterion::default().sample_size(SAMPLES).warm_up_time(WARMUP).measurement_time(MTIME);
    targets = basic, memory_efficient, byte_wise
}
criterion_main!(benches);

