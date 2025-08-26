#![feature(test)]

extern crate test;

use solana_sha256_hasher::Hasher;
use test::Bencher;

#[global_allocator]
static GLOBAL: jemallocator::Jemalloc = jemallocator::Jemalloc;

#[bench]
fn bench_sha256_hash(bencher: &mut Bencher) {
    let bytes = [0u8; 32];
    let mut hasher = Hasher::default();
    bencher.iter(|| {
        for _ in 0..100000 {
            hasher.hash(&bytes);
        }
    })
}
