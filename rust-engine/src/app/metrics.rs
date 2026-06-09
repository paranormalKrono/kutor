// rust_engine/src/app/metrics.rs
use prometheus::{register_int_counter_vec, IntCounterVec};

lazy_static::lazy_static! {
    pub static ref CACHE_HITS: IntCounterVec = register_int_counter_vec!(
        "cache_hits_total", "Cache hits by key prefix", &["prefix"]
    ).unwrap();
    pub static ref CACHE_MISSES: IntCounterVec = register_int_counter_vec!(
        "cache_misses_total", "Cache misses by key prefix", &["prefix"]
    ).unwrap();
}
