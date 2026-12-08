//! Threshold-aware parallel execution helpers for RustLift.
//!
//! Avoids Rayon task-spawning overhead on small collections by falling back to
//! sequential iteration when `items.len() < threshold`.

use rayon::prelude::*;

/// Maps `items` using `f`, executing in parallel with Rayon only when
/// `items.len() >= threshold`.
pub fn map_with_threshold<T, R, F>(items: &[T], threshold: usize, f: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync + Send,
{
    if items.len() >= threshold {
        items.par_iter().map(f).collect()
    } else {
        items.iter().map(f).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequential_and_parallel_produce_identical_results() {
        let data: Vec<i32> = (0..2000).collect();
        let seq = map_with_threshold(&data, 5000, |x| x * 2);
        let par = map_with_threshold(&data, 100, |x| x * 2);
        assert_eq!(seq, par);
    }
}
