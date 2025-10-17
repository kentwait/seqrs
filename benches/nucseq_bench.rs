use std::str::FromStr;

use criterion::{criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion};
use seqrs::{ByteChunk, NucSeq, VecSequence};

// NucSeq benchmarks for the following implementations:
// - NucSeq<u8> (ASCII bytes)
// - NucSeq<char>
// - NucSeq<usize> (alphabet indices)
// - NucSeq<ByteChunk>

// ----------------------
// Helpers: tiny deterministic PRNG and generators
// ----------------------

#[derive(Clone, Copy)]
struct Lcg(u64);

impl Lcg {
	#[inline]
	fn new(seed: u64) -> Self { Self(seed) }

	#[inline]
	fn next(&mut self) -> u32 {
		// Numerical Recipes constants
		self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
		(self.0 >> 32) as u32
	}

	#[inline]
	fn next_usize(&mut self, max: usize) -> usize {
		(self.next() as usize) % max
	}
}

#[inline]
fn rand_base_u8(r: &mut Lcg) -> u8 {
	match r.next() & 3 {
		0 => b'A',
		1 => b'C',
		2 => b'G',
		_ => b'T',
	}
}

#[inline]
fn rand_base_char(r: &mut Lcg) -> char {
	match r.next() & 3 {
		0 => 'A',
		1 => 'C',
		2 => 'G',
		_ => 'T',
	}
}

#[inline]
fn rand_base_index(r: &mut Lcg) -> usize { (r.next() & 3) as usize }

#[inline]
fn rand_bytechunk(r: &mut Lcg) -> ByteChunk {
	let len = 1 + (r.next() % 3) as usize; // 1..=3
	match len {
		1 => ByteChunk::try_from(&[rand_base_u8(r)][..]).unwrap(),
		2 => ByteChunk::try_from(&[rand_base_u8(r), rand_base_u8(r)][..]).unwrap(),
		_ => ByteChunk::try_from(&[rand_base_u8(r), rand_base_u8(r), rand_base_u8(r)][..]).unwrap(),
	}
}

fn gen_seq_u8(n: usize, seed: u64) -> NucSeq<u8> {
	let mut r = Lcg::new(seed);
	let v = (0..n).map(|_| rand_base_u8(&mut r)).collect();
	NucSeq::new(v)
}

fn gen_seq_char(n: usize, seed: u64) -> NucSeq<char> {
	let mut r = Lcg::new(seed);
	let v = (0..n).map(|_| rand_base_char(&mut r)).collect();
	NucSeq::new(v)
}

fn gen_seq_usize(n: usize, seed: u64) -> NucSeq<usize> {
	let mut r = Lcg::new(seed);
	let v = (0..n).map(|_| rand_base_index(&mut r)).collect();
	NucSeq::new(v)
}

fn gen_seq_bytechunk(n: usize, seed: u64) -> NucSeq<ByteChunk> {
	let mut r = Lcg::new(seed);
	let v = (0..n).map(|_| rand_bytechunk(&mut r)).collect();
	NucSeq::new(v)
}

// ----------------------
// Read benchmarks
//
// 1. Sequential read of vector by comparing two random NucSeq of the same type.
// 2. Random singleton reads of elements at random indices by comparing two random NucSeq of the same type.
// 3. Random slice reads of sub-sequences at random ranges by comparing two random NucSeq of the same type.
// ----------------------

fn bench_read_sequential(c: &mut Criterion) {
	let mut group = c.benchmark_group("read_sequential");
	let n = 50_000; // elements

	// u8
	let a = gen_seq_u8(n, 1);
	let b = gen_seq_u8(n, 2);
	group.bench_with_input(BenchmarkId::new("NucSeq<u8>", n), &(&a, &b), |bencher, (a, b)| {
		bencher.iter(|| {
			let mut mismatches = 0usize;
			let ea = a.elems();
			let eb = b.elems();
			for i in 0..n { if ea[i] != eb[i] { mismatches += 1; } }
			std::hint::black_box(mismatches);
		})
	});

	// char
	let a = gen_seq_char(n, 3);
	let b = gen_seq_char(n, 4);
	group.bench_with_input(BenchmarkId::new("NucSeq<char>", n), &(&a, &b), |bencher, (a, b)| {
		bencher.iter(|| {
			let mut mismatches = 0usize;
			let ea = a.elems();
			let eb = b.elems();
			for i in 0..n { if ea[i] != eb[i] { mismatches += 1; } }
			std::hint::black_box(mismatches);
		})
	});

	// usize
	let a = gen_seq_usize(n, 5);
	let b = gen_seq_usize(n, 6);
	group.bench_with_input(BenchmarkId::new("NucSeq<usize>", n), &(&a, &b), |bencher, (a, b)| {
		bencher.iter(|| {
			let mut mismatches = 0usize;
			let ea = a.elems();
			let eb = b.elems();
			for i in 0..n { if ea[i] != eb[i] { mismatches += 1; } }
			std::hint::black_box(mismatches);
		})
	});

	// ByteChunk (operate at element/chunk granularity)
	let a = gen_seq_bytechunk(n, 7);
	let b = gen_seq_bytechunk(n, 8);
	group.bench_with_input(BenchmarkId::new("NucSeq<ByteChunk>", n), &(&a, &b), |bencher, (a, b)| {
		bencher.iter(|| {
			let mut mismatches = 0usize;
			let ea = a.elems();
			let eb = b.elems();
			for i in 0..n { if ea[i] != eb[i] { mismatches += 1; } }
			std::hint::black_box(mismatches);
		})
	});

	group.finish();
}

fn bench_read_random_singletons(c: &mut Criterion) {
	let mut group = c.benchmark_group("read_random_singletons");
	let n = 50_000;
	let probes = 50_000;

	// Pre-generate indices
	let mut r = Lcg::new(42);
	let idxs: Vec<usize> = (0..probes).map(|_| r.next_usize(n)).collect();

    let a_seed = 11;
    let b_seed = 12;
	// u8
	let a = gen_seq_u8(n, a_seed);
	let b = gen_seq_u8(n, b_seed);
	group.bench_with_input(BenchmarkId::new("NucSeq<u8>", probes), &(&a, &b, &idxs), |bencher, (a, b, idxs)| {
		bencher.iter(|| {
			let mut hits = 0usize;
			let ea = a.elems();
			let eb = b.elems();
			for &i in idxs.iter() { if ea[i] == eb[i] { hits += 1; } }
			std::hint::black_box(hits);
		})
	});

	// char
	let a = gen_seq_char(n, a_seed);
	let b = gen_seq_char(n, b_seed);
	group.bench_with_input(BenchmarkId::new("NucSeq<char>", probes), &(&a, &b, &idxs), |bencher, (a, b, idxs)| {
		bencher.iter(|| {
			let mut hits = 0usize;
			let ea = a.elems();
			let eb = b.elems();
			for &i in idxs.iter() { if ea[i] == eb[i] { hits += 1; } }
			std::hint::black_box(hits);
		})
	});

	// usize
	let a = gen_seq_usize(n, a_seed);
	let b = gen_seq_usize(n, b_seed);
	group.bench_with_input(BenchmarkId::new("NucSeq<usize>", probes), &(&a, &b, &idxs), |bencher, (a, b, idxs)| {
		bencher.iter(|| {
			let mut hits = 0usize;
			let ea = a.elems();
			let eb = b.elems();
			for &i in idxs.iter() { if ea[i] == eb[i] { hits += 1; } }
			std::hint::black_box(hits);
		})
	});

	// ByteChunk
	let a = gen_seq_bytechunk(n, a_seed);
	let b = gen_seq_bytechunk(n, b_seed);
	group.bench_with_input(BenchmarkId::new("NucSeq<ByteChunk>", probes), &(&a, &b, &idxs), |bencher, (a, b, idxs)| {
		bencher.iter(|| {
			let mut hits = 0usize;
			let ea = a.elems();
			let eb = b.elems();
			for &i in idxs.iter() { if ea[i] == eb[i] { hits += 1; } }
			std::hint::black_box(hits);
		})
	});

	group.finish();
}

fn bench_read_random_slices(c: &mut Criterion) {
	let mut group = c.benchmark_group("read_random_slices");
	let n = 50_000;
	let probes = 10_000;
	let max_len = 32usize;

	// Pre-generate ranges
	let mut r = Lcg::new(99);
	let ranges: Vec<(usize, usize)> = (0..probes)
		.map(|_| {
			let start = r.next_usize(n);
			let len = 1 + r.next_usize(max_len);
			(start, len)
		})
		.collect();

    let a_seed = 21;
    let b_seed = 22;

	// u8
	let a = gen_seq_u8(n, a_seed);
	let b = gen_seq_u8(n, b_seed);
	group.bench_with_input(BenchmarkId::new("NucSeq<u8>", probes), &(&a, &b, &ranges), |bencher, (a, b, ranges)| {
		bencher.iter(|| {
			let mut eq_count = 0usize;
			for &(s, l) in ranges.iter() {
				let e = std::cmp::min(s + l, n);
				// Use .compare_range()
                if a.compare_range(&b, s..e, s..e).unwrap() {
					eq_count += 1;
				}
			}
			std::hint::black_box(eq_count);
		})
	});

	// char
	let a = gen_seq_char(n, a_seed);
	let b = gen_seq_char(n, b_seed);
	group.bench_with_input(BenchmarkId::new("NucSeq<char>", probes), &(&a, &b, &ranges), |bencher, (a, b, ranges)| {
		bencher.iter(|| {
			let mut eq_count = 0usize;
			for &(s, l) in ranges.iter() {
				let e = std::cmp::min(s + l, n);
				if a.compare_range(&b, s..e, s..e).unwrap() {
					eq_count += 1;
				}
			}
			std::hint::black_box(eq_count);
		})
	});

	// usize
	let a = gen_seq_usize(n, a_seed);
	let b = gen_seq_usize(n, b_seed);
	group.bench_with_input(BenchmarkId::new("NucSeq<usize>", probes), &(&a, &b, &ranges), |bencher, (a, b, ranges)| {
		bencher.iter(|| {
			let mut eq_count = 0usize;
			for &(s, l) in ranges.iter() {
				let e = std::cmp::min(s + l, n);
				if a.compare_range(&b, s..e, s..e).unwrap() {
					eq_count += 1;
				}
			}
			std::hint::black_box(eq_count);
		})
	});

	// ByteChunk
	let a = gen_seq_bytechunk(n, a_seed);
	let b = gen_seq_bytechunk(n, b_seed);
	group.bench_with_input(BenchmarkId::new("NucSeq<ByteChunk>", probes), &(&a, &b, &ranges), |bencher, (a, b, ranges)| {
		bencher.iter(|| {
			let mut eq_count = 0usize;
			for &(s, l) in ranges.iter() {
				let e = std::cmp::min(s + l, n);
				if a.compare_range(&b, s..e, s..e).unwrap() {
					eq_count += 1;
				}
			}
			std::hint::black_box(eq_count);
		})
	});

	group.finish();
}

// ----------------------
// Write benchmarks
//
// 1. Sequential write of vector by modifying NucSeq implementation in place.
// 2. Random singleton writes at random indices by modifying NucSeq implementation in place.
// 3. Random slice writes at random ranges by modifying NucSeq implementation in place.
// ----------------------

fn bench_write_sequential(c: &mut Criterion) {
	let mut group = c.benchmark_group("write_sequential");
	let n = 50_000;
	let chunk = 32usize;

	// u8
	group.bench_function("NucSeq<u8>", |bencher| {
		let mut seq = gen_seq_u8(n, 31);
		let mut r = Lcg::new(32);
		bencher.iter(|| {
			let mut pos = 0usize;
			while pos < n {
				let len = std::cmp::min(chunk, n - pos);
				let mut buf = Vec::with_capacity(len);
				for _ in 0..len { buf.push(rand_base_u8(&mut r)); }
				seq.set_elements(pos, buf).unwrap();
				pos += len;
			}
			std::hint::black_box(seq.elems()[0]);
		})
	});

	// char
	group.bench_function("NucSeq<char>", |bencher| {
		let mut seq = gen_seq_char(n, 33);
		let mut r = Lcg::new(34);
		bencher.iter(|| {
			let mut pos = 0usize;
			while pos < n {
				let len = std::cmp::min(chunk, n - pos);
				let mut buf = Vec::with_capacity(len);
				for _ in 0..len { buf.push(rand_base_char(&mut r)); }
				seq.set_elements(pos, buf).unwrap();
				pos += len;
			}
			std::hint::black_box(seq.elems()[0]);
		})
	});

	// usize
	group.bench_function("NucSeq<usize>", |bencher| {
		let mut seq = gen_seq_usize(n, 35);
		let mut r = Lcg::new(36);
		bencher.iter(|| {
			let mut pos = 0usize;
			while pos < n {
				let len = std::cmp::min(chunk, n - pos);
				let mut buf = Vec::with_capacity(len);
				for _ in 0..len { buf.push(rand_base_index(&mut r)); }
				seq.set_elements(pos, buf).unwrap();
				pos += len;
			}
			std::hint::black_box(seq.elems()[0]);
		})
	});

	// ByteChunk
	group.bench_function("NucSeq<ByteChunk>", |bencher| {
		let mut seq = gen_seq_bytechunk(n, 37);
		let mut r = Lcg::new(38);
		bencher.iter(|| {
			let mut pos = 0usize;
			while pos < n {
				let len = std::cmp::min(chunk, n - pos);
				let mut buf = Vec::with_capacity(len);
				for _ in 0..len { buf.push(rand_bytechunk(&mut r)); }
				seq.set_elements(pos, buf).unwrap();
				pos += len;
			}
			// Use first elem to avoid being optimized away
			std::hint::black_box(seq.elems()[0]);
		})
	});

	group.finish();
}

fn bench_write_random_singletons(c: &mut Criterion) {
	let mut group = c.benchmark_group("write_random_singletons");
	let n = 50_000;
	let ops = 50_000;

	// Pre-generate indices per type
	let mut r = Lcg::new(51);
	let idxs: Vec<usize> = (0..ops).map(|_| r.next_usize(n)).collect();

	// u8
	group.bench_function("NucSeq<u8>", |bencher| {
		let mut seq = gen_seq_u8(n, 41);
		let mut r = Lcg::new(42);
		bencher.iter(|| {
			for &i in idxs.iter() {
				let v = rand_base_u8(&mut r);
				seq.set_elements(i, vec![v]).unwrap();
			}
			std::hint::black_box(seq.elems()[n - 1]);
		})
	});

	// char
	group.bench_function("NucSeq<char>", |bencher| {
		let mut seq = gen_seq_char(n, 43);
		let mut r = Lcg::new(44);
		bencher.iter(|| {
			for &i in idxs.iter() {
				let v = rand_base_char(&mut r);
				seq.set_elements(i, vec![v]).unwrap();
			}
			std::hint::black_box(seq.elems()[n - 1]);
		})
	});

	// usize
	group.bench_function("NucSeq<usize>", |bencher| {
		let mut seq = gen_seq_usize(n, 45);
		let mut r = Lcg::new(46);
		bencher.iter(|| {
			for &i in idxs.iter() {
				let v = rand_base_index(&mut r);
				seq.set_elements(i, vec![v]).unwrap();
			}
			std::hint::black_box(seq.elems()[n - 1]);
		})
	});

	// ByteChunk
	group.bench_function("NucSeq<ByteChunk>", |bencher| {
		let mut seq = gen_seq_bytechunk(n, 47);
		let mut r = Lcg::new(48);
		bencher.iter(|| {
			for &i in idxs.iter() {
				let v = rand_bytechunk(&mut r);
				seq.set_elements(i, vec![v]).unwrap();
			}
			std::hint::black_box(seq.elems()[n - 1]);
		})
	});

	group.finish();
}

fn bench_write_random_slices(c: &mut Criterion) {
	let mut group = c.benchmark_group("write_random_slices");
	let n = 50_000;
	let ops = 5_000; // fewer operations, larger slices
	let max_len = 32usize;

	// Pre-generate ranges
	let mut r = Lcg::new(61);
	let ranges: Vec<(usize, usize)> = (0..ops)
		.map(|_| {
			let s = r.next_usize(n);
			let l = 1 + r.next_usize(max_len);
			(s, l)
		})
		.collect();

	// u8
	group.bench_function("NucSeq<u8>", |bencher| {
		let mut seq = gen_seq_u8(n, 71);
		let mut r = Lcg::new(72);
		bencher.iter(|| {
			for &(s, l) in ranges.iter() {
				let e = std::cmp::min(s + l, n);
				let len = e - s;
				let mut buf = Vec::with_capacity(len);
				for _ in 0..len { buf.push(rand_base_u8(&mut r)); }
				seq.set_elements(s, buf).unwrap();
			}
			std::hint::black_box(seq.elems()[0]);
		})
	});

	// char
	group.bench_function("NucSeq<char>", |bencher| {
		let mut seq = gen_seq_char(n, 73);
		let mut r = Lcg::new(74);
		bencher.iter(|| {
			for &(s, l) in ranges.iter() {
				let e = std::cmp::min(s + l, n);
				let len = e - s;
				let mut buf = Vec::with_capacity(len);
				for _ in 0..len { buf.push(rand_base_char(&mut r)); }
				seq.set_elements(s, buf).unwrap();
			}
			std::hint::black_box(seq.elems()[0]);
		})
	});

	// usize
	group.bench_function("NucSeq<usize>", |bencher| {
		let mut seq = gen_seq_usize(n, 75);
		let mut r = Lcg::new(76);
		bencher.iter(|| {
			for &(s, l) in ranges.iter() {
				let e = std::cmp::min(s + l, n);
				let len = e - s;
				let mut buf = Vec::with_capacity(len);
				for _ in 0..len { buf.push(rand_base_index(&mut r)); }
				seq.set_elements(s, buf).unwrap();
			}
			std::hint::black_box(seq.elems()[0]);
		})
	});

	// ByteChunk
	group.bench_function("NucSeq<ByteChunk>", |bencher| {
		let mut seq = gen_seq_bytechunk(n, 77);
		let mut r = Lcg::new(78);
		bencher.iter(|| {
			for &(s, l) in ranges.iter() {
				let e = std::cmp::min(s + l, n);
				let len = e - s;
				let mut buf = Vec::with_capacity(len);
				for _ in 0..len { buf.push(rand_bytechunk(&mut r)); }
				seq.set_elements(s, buf).unwrap();
			}
			std::hint::black_box(seq.elems()[0]);
		})
	});

	group.finish();
}

// ----------------------
// Conversion benchmarks
//
// 1. Construct from &str to all implementations (NucSeq<u8>, NucSeq<char>, NucSeq<usize>, NucSeq<ByteChunk>).
// 2. Convert one implementation to all other implementations (NucSeq<u8> to NucSeq<char>, NucSeq<usize>, NucSeq<ByteChunk>). Repeat for all implementations.
// ----------------------

fn bench_construct_from_str(c: &mut Criterion) {
	let mut group = c.benchmark_group("construct_from_str");
	// Build a large random sequence string
	let len = 200_000usize;
	let mut r = Lcg::new(101);
	let s: String = (0..len).map(|_| rand_base_char(&mut r)).collect();

	group.bench_with_input(BenchmarkId::new("NucSeq<u8>", len), &s, |b, s| {
		b.iter_batched(|| s.clone(), |input| {
			let seq = NucSeq::<u8>::from_str(&input).unwrap();
			std::hint::black_box(seq);
		}, BatchSize::SmallInput)
	});
	group.bench_with_input(BenchmarkId::new("NucSeq<char>", len), &s, |b, s| {
		b.iter_batched(|| s.clone(), |input| {
			let seq = NucSeq::<char>::from_str(&input).unwrap();
			std::hint::black_box(seq);
		}, BatchSize::SmallInput)
	});
	group.bench_with_input(BenchmarkId::new("NucSeq<usize>", len), &s, |b, s| {
		b.iter_batched(|| s.clone(), |input| {
			let seq = NucSeq::<usize>::from_str(&input).unwrap();
			std::hint::black_box(seq);
		}, BatchSize::SmallInput)
	});
	group.bench_with_input(BenchmarkId::new("NucSeq<ByteChunk>", len), &s, |b, s| {
		b.iter_batched(|| s.clone(), |input| {
			let seq = NucSeq::<ByteChunk>::from_str(&input).unwrap();
			std::hint::black_box(seq);
		}, BatchSize::SmallInput)
	});

	group.finish();
}

fn bench_conversions(c: &mut Criterion) {
	let mut group = c.benchmark_group("conversions");
	let len = 200_000usize;
	let mut r = Lcg::new(151);
	let s: String = (0..len).map(|_| rand_base_char(&mut r)).collect();

	// source sequences
	let s_u8 = NucSeq::<u8>::from_str(&s).unwrap();
	let s_ch = NucSeq::<char>::from_str(&s).unwrap();
	let s_ix = NucSeq::<usize>::from_str(&s).unwrap();
	let s_bc = NucSeq::<ByteChunk>::from_str(&s).unwrap();

	// For each, convert to the other three implementations by going through &str
	// 1) Start with u8
	group.bench_function("u8 -> char", |b| {
		b.iter(|| {
			let bytes = s_u8.as_ascii_bytes();
			let s = String::from_utf8(bytes).unwrap();
			let out = NucSeq::<char>::from_str(&s).unwrap();
			std::hint::black_box(out);
		})
	});
	group.bench_function("u8 -> usize", |b| {
		b.iter(|| {
			let idxs = s_u8.as_alphabet_indices();
			let s2: String = idxs.iter().map(|&i| match i {0=>'A',1=>'C',2=>'G',_=>'T'}).collect();
			let out = NucSeq::<usize>::from_str(&s2).unwrap();
			std::hint::black_box(out);
		})
	});
	group.bench_function("u8 -> ByteChunk", |b| {
		b.iter(|| {
			let bytes = s_u8.as_ascii_bytes();
			let s = String::from_utf8(bytes).unwrap();
			let out = NucSeq::<ByteChunk>::from_str(&s).unwrap();
			std::hint::black_box(out);
		})
	});

	// 2) Start with char
	group.bench_function("char -> u8", |b| {
		b.iter(|| {
			let s: String = s_ch.as_chars().into_iter().collect();
			let out = NucSeq::<u8>::from_str(&s).unwrap();
			std::hint::black_box(out);
		})
	});
	group.bench_function("char -> usize", |b| {
		b.iter(|| {
			let s: String = s_ch.as_chars().into_iter().collect();
			let out = NucSeq::<usize>::from_str(&s).unwrap();
			std::hint::black_box(out);
		})
	});
	group.bench_function("char -> ByteChunk", |b| {
		b.iter(|| {
			let s: String = s_ch.as_chars().into_iter().collect();
			let out = NucSeq::<ByteChunk>::from_str(&s).unwrap();
			std::hint::black_box(out);
		})
	});

	// 3) Start with usize
	group.bench_function("usize -> u8", |b| {
		b.iter(|| {
			// map indices back to chars, then construct
			let s: String = s_ix
				.as_alphabet_indices()
				.into_iter()
				.map(|i| match i {0=>'A',1=>'C',2=>'G',_=>'T'})
				.collect();
			let out = NucSeq::<u8>::from_str(&s).unwrap();
			std::hint::black_box(out);
		})
	});
	group.bench_function("usize -> char", |b| {
		b.iter(|| {
			let s: String = s_ix
				.as_alphabet_indices()
				.into_iter()
				.map(|i| match i {0=>'A',1=>'C',2=>'G',_=>'T'})
				.collect();
			let out = NucSeq::<char>::from_str(&s).unwrap();
			std::hint::black_box(out);
		})
	});
	group.bench_function("usize -> ByteChunk", |b| {
		b.iter(|| {
			let s: String = s_ix
				.as_alphabet_indices()
				.into_iter()
				.map(|i| match i {0=>'A',1=>'C',2=>'G',_=>'T'})
				.collect();
			let out = NucSeq::<ByteChunk>::from_str(&s).unwrap();
			std::hint::black_box(out);
		})
	});

	// 4) Start with ByteChunk
	group.bench_function("ByteChunk -> u8", |b| {
		b.iter(|| {
			let s: String = s_bc.as_chars().into_iter().collect();
			let out = NucSeq::<u8>::from_str(&s).unwrap();
			std::hint::black_box(out);
		})
	});
	group.bench_function("ByteChunk -> char", |b| {
		b.iter(|| {
			let s: String = s_bc.as_chars().into_iter().collect();
			let out = NucSeq::<char>::from_str(&s).unwrap();
			std::hint::black_box(out);
		})
	});
	group.bench_function("ByteChunk -> usize", |b| {
		b.iter(|| {
			let s: String = s_bc.as_chars().into_iter().collect();
			let out = NucSeq::<usize>::from_str(&s).unwrap();
			std::hint::black_box(out);
		})
	});

	group.finish();
}

fn criterion_benchmark(c: &mut Criterion) {
	bench_read_sequential(c);
	bench_read_random_singletons(c);
	bench_read_random_slices(c);
	bench_write_sequential(c);
	bench_write_random_singletons(c);
	bench_write_random_slices(c);
	bench_construct_from_str(c);
	bench_conversions(c);
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
