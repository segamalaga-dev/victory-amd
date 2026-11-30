struct Memory {
    size: u64,
}
struct SparePool {
    buckets: [Vec<Memory>; u64::BITS as usize],
    occupied: u64,
    bytes: u64,
}

impl SparePool {
    const fn new() -> Self {
        Self {
            buckets: [const { Vec::new() }; u64::BITS as usize],
            occupied: 0,
            bytes: 0,
        }
    }

    fn put(&mut self, memory: Memory) {
        debug_assert!(memory.size.is_power_of_two());
        let class = memory.size.ilog2();
        self.bytes += memory.size;
        self.occupied |= 1 << class;
        self.buckets[class as usize].push(memory);
    }

    fn pop(&mut self, class: u32) -> Memory {
        let bucket = &mut self.buckets[class as usize];
        let memory = bucket.pop().expect("occupied spare bucket");
        self.bytes -= memory.size;
        if bucket.is_empty() {
            self.occupied &= !(1 << class);
        }
        memory
    }

    fn take(&mut self, size: u64) -> Option<Memory> {
        let minimum = size.checked_next_power_of_two()?;
        let fits = self.occupied & !(minimum - 1);
        // Each bit represents a size in bytes, so masking by minimum - 1
        // excludes every smaller class.
        (fits != 0).then(|| self.pop(fits.trailing_zeros()))
    }

    fn trim_to(&mut self, cap: u64) -> Vec<Memory> {
        let mut dropped = Vec::new();
        while self.bytes > cap {
            dropped.push(self.pop(self.occupied.ilog2()));
        }
        dropped
    }
}

fn main() {
    let mut pool = SparePool::new();
    let mut baseline = Vec::new();
    let mut seed = 0x4210ab1du64;
    for _ in 0..250000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let class = 1u64 << (20 + (seed >> 40) % 12);
        match seed >> 62 {
            0 | 1 => {
                pool.put(Memory { size: class });
                baseline.push(class);
            }
            2 => {
                let request = match seed % 5 {
                    0 => 0,
                    1 => u64::MAX,
                    2 => class - 1,
                    3 => class + 1,
                    _ => class,
                };
                let got = pool.take(request).map(|m| m.size);
                let best = baseline
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| **s >= request)
                    .min_by_key(|(_, s)| **s)
                    .map(|(i, _)| i);
                assert_eq!(got, best.map(|i| baseline.swap_remove(i)));
            }
            _ => {
                let cap = if seed % 3 == 0 { 0 } else { class };
                let actual = pool
                    .trim_to(cap)
                    .into_iter()
                    .map(|m| m.size)
                    .collect::<Vec<_>>();
                let mut expected = Vec::new();
                baseline.sort_unstable();
                while baseline.iter().sum::<u64>() > cap {
                    expected.push(baseline.pop().unwrap());
                }
                assert_eq!(actual, expected);
            }
        }
        assert_eq!(pool.bytes, baseline.iter().sum());
        assert_eq!(pool.occupied, baseline.iter().fold(0, |mask, s| mask | s));
    }
    println!("250000 pool operations matched");
}
