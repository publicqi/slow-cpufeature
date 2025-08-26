use solana_sha256_hasher::Hasher;

#[global_allocator]
static GLOBAL: jemallocator::Jemalloc = jemallocator::Jemalloc;

fn main() {
    let bytes = [0u8; 32];
    let mut hasher = Hasher::default();
    for _ in 0..100000 {
        hasher.hash(&bytes);
    }

    println!("Hello, world! {:?}", hasher.result());
}
