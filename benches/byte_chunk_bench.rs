use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};
use seqrs::{BitBase, ByteChunk};

// ----------------------
// Read/Write benchmarks
// ----------------------

/// Benchmark reading from ByteChunk, Vec<u8>, Vec<char>
/// into temporary Vec of appropriate type.
fn bench_read_bytechunk(c: &mut Criterion) {
    let mut group = c.benchmark_group("read_bytechunk");
    for &s in &["A", "AC", "ACG"] {
        let chunk = ByteChunk::try_from(s).expect("valid ByteChunk");
        group.bench_with_input(BenchmarkId::new("ByteChunk", s), &chunk, |b, ch| {
            b.iter(|| {
                // read all bases into a temporary Vec<BitBase>
                let v: Vec<BitBase> = ch.into_iter().collect();
                std::hint::black_box(v);
            })
        });
    }
    group.finish();
}

fn bench_read_vecu8(c: &mut Criterion) {
    let mut group = c.benchmark_group("read_vecu8");
    for &s in &["A", "AC", "ACG"] {
        let v: Vec<u8> = s.as_bytes().to_vec();
        group.bench_with_input(BenchmarkId::new("Vec<u8>", s), &v, |b, v| {
            b.iter(|| {
                // read bytes and convert to Vec<u8> (trivial clone in this case)
                let out: Vec<u8> = v.clone();
                std::hint::black_box(out);
            })
        });
    }
    group.finish();
}

fn bench_read_vecchar(c: &mut Criterion) {
    let mut group = c.benchmark_group("read_vecchar");
    for &s in &["A", "AC", "ACG"] {
        let v: Vec<char> = s.chars().collect();
        group.bench_with_input(BenchmarkId::new("Vec<char>", s), &v, |b, v| {
            b.iter(|| {
                // read chars and collect into a new Vec<char>
                let out: Vec<char> = v.clone();
                std::hint::black_box(out);
            })
        });
    }
    group.finish();
}

// Write benchmarks: construct ByteChunk, Vec<u8>, Vec<char> from &str
fn bench_write_bytechunk(c: &mut Criterion) {
    let mut group = c.benchmark_group("write_bytechunk");
    for &s in &["A", "AC", "ACG"] {
        group.bench_with_input(BenchmarkId::new("ByteChunk", s), &s, |b, s| {
            b.iter(|| {
                // construct ByteChunk from &str
                let ch = ByteChunk::try_from(*s).expect("valid chunk");
                std::hint::black_box(ch);
            })
        });
    }
    group.finish();
}

fn bench_write_vecu8(c: &mut Criterion) {
    let mut group = c.benchmark_group("write_vecu8");
    for &s in &["A", "AC", "ACG"] {
        group.bench_with_input(BenchmarkId::new("Vec<u8>", s), &s, |b, s| {
            b.iter(|| {
                let v: Vec<u8> = s.as_bytes().to_vec();
                std::hint::black_box(v);
            })
        });
    }
    group.finish();
}

fn bench_write_vecchar(c: &mut Criterion) {
    let mut group = c.benchmark_group("write_vecchar");
    for &s in &["A", "AC", "ACG"] {
        group.bench_with_input(BenchmarkId::new("Vec<char>", s), &s, |b, s| {
            b.iter(|| {
                let v: Vec<char> = s.chars().collect();
                std::hint::black_box(v);
            })
        });
    }
    group.finish();
}


// ----------------------
// Substitution benchmarks
// ----------------------

fn bench_substitute_bytechunk(c: &mut Criterion) {
    let mut group = c.benchmark_group("substitute_bytechunk");
    // replace 1 base, 2 bases, 3 bases in a ByteChunk
    let original = ByteChunk::try_from("ACG").unwrap();
    let replacements = ["T", "TG", "TGA"]; // 1,2,3 bases
    for (i, &rep) in replacements.iter().enumerate() {
        group.bench_with_input(BenchmarkId::new("ByteChunk_replace", i + 1), &rep, |b, &r| {
            b.iter(|| {
                // naive approach: convert to Vec<BitBase>, modify, pack back into ByteChunk
                let mut v: Vec<BitBase> = original.into();
                for (j, ch) in r.chars().enumerate() {
                    let bb = BitBase::try_from(ch).unwrap();
                    if j < v.len() { v[j] = bb; }
                }
                let _new = ByteChunk::try_from(v.as_slice()).unwrap();
                std::hint::black_box(_new);
            })
        });
    }
    group.finish();
}

fn bench_substitute_vecu8(c: &mut Criterion) {
    let mut group = c.benchmark_group("substitute_vecu8");
    let original: Vec<u8> = b"ACG".to_vec();
    let replacements = [b"T".as_ref(), b"TG".as_ref(), b"TGA".as_ref()];
    for (i, &rep) in replacements.iter().enumerate() {
        group.bench_with_input(BenchmarkId::new("Vec<u8>_replace", i + 1), &rep, |b, &r| {
            b.iter(|| {
                let mut v = original.clone();
                for (j, &bb) in r.iter().enumerate() {
                    if j < v.len() { v[j] = bb; }
                }
                std::hint::black_box(v);
            })
        });
    }
    group.finish();
}

fn bench_substitute_vecchar(c: &mut Criterion) {
    let mut group = c.benchmark_group("substitute_vecchar");
    let original: Vec<char> = "ACG".chars().collect();
    let replacements = ["T", "TG", "TGA"];
    for (i, &rep) in replacements.iter().enumerate() {
        group.bench_with_input(BenchmarkId::new("Vec<char>_replace", i + 1), &rep, |b, &r| {
            b.iter(|| {
                let mut v = original.clone();
                for (j, ch) in r.chars().enumerate() {
                    if j < v.len() { v[j] = ch; }
                }
                std::hint::black_box(v);
            })
        });
    }
    group.finish();
}


// ----------------------
// Insertion benchmarks
// ----------------------

fn bench_insertions(c: &mut Criterion) {
    let mut group = c.benchmark_group("insertions");
    // positions: before 1st (0), between 1 and 2 (1), after 3rd (3)
    let positions = [0usize, 1usize, 3usize];
    let sequences = ["A", "AC", "ACG"]; // sizes to insert: 1,2,3

    // Vec<ByteChunk> case: start with a single ByteChunk("ACG") and insert 1/2/3 bases as new ByteChunk(s)
    for &pos in &positions {
        for &ins in &sequences {
            let id = format!("Vec<ByteChunk>_ins_pos{}_len{}", pos, ins.len());
            group.bench_with_input(BenchmarkId::new("Vec<ByteChunk>", id), &(&pos, &ins), |b, &(p, s)| {
                b.iter(|| {
                    let mut v: Vec<ByteChunk> = vec![ByteChunk::try_from("ACG").unwrap()];
                    // convert insertion string into chunks (could be 1..3 bases)
                    let inserts: Vec<ByteChunk> = s.chars().collect::<Vec<char>>()
                        .chunks(3)
                        .map(|chunk| ByteChunk::try_from(chunk).unwrap())
                        .collect();
                    // insertion: determine into which chunk/position to insert for Vec<ByteChunk>
                    // For simplicity, we'll insert new chunk(s) at v index equal to position (clamped)
                    let idx = std::cmp::min(*p, v.len());
                    v.splice(idx..idx, inserts.into_iter());
                    std::hint::black_box(v);
                })
            });
        }
    }

    // Vec<u8> and Vec<char> insertion: start with bytes/chars of "ACG"
    for &pos in &positions {
        for &ins in &sequences {
            // Vec<u8>
            let idb = format!("Vec<u8>_ins_pos{}_len{}", pos, ins.len());
            group.bench_with_input(BenchmarkId::new("Vec<u8>", idb), &(&pos, &ins), |b, &(p, s)| {
                b.iter(|| {
                    let mut v: Vec<u8> = b"ACG".to_vec();
                    let to_insert: Vec<u8> = s.as_bytes().to_vec();
                    let idx = std::cmp::min(*p, v.len());
                    v.splice(idx..idx, to_insert.into_iter());
                    std::hint::black_box(v);
                })
            });

            // Vec<char>
            let idc = format!("Vec<char>_ins_pos{}_len{}", pos, ins.len());
            group.bench_with_input(BenchmarkId::new("Vec<char>", idc), &(&pos, &ins), |b, &(p, s)| {
                b.iter(|| {
                    let mut v: Vec<char> = "ACG".chars().collect();
                    let to_insert: Vec<char> = s.chars().collect();
                    let idx = std::cmp::min(*p, v.len());
                    v.splice(idx..idx, to_insert.into_iter());
                    std::hint::black_box(v);
                })
            });
        }
    }

    group.finish();
}

fn criterion_benchmark(c: &mut Criterion) {
    bench_read_bytechunk(c);
    bench_read_vecu8(c);
    bench_read_vecchar(c);
    bench_write_bytechunk(c);
    bench_write_vecu8(c);
    bench_write_vecchar(c);
    bench_substitute_bytechunk(c);
    bench_substitute_vecu8(c);
    bench_substitute_vecchar(c);
    bench_insertions(c);
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
