# Recycle submission upload buffers by size class

Each submission can return a mapped upload buffer to a shared pool. The previous pool sorted every return, scanned every buffer for best fit, and summed retained sizes on each eviction, all while holding the pool mutex.

Upload allocations already round up to powers of two. This change keeps a bucket per size class, a mask of occupied classes, and a running byte total. Requests still get the smallest sufficient buffer. When the pool exceeds its cap, the largest buffers are evicted first. Evicted D3D12 resources are released after unlocking. The existing memory caps and allocation paths still apply.

## Validation

A standalone Rust check exercised the production pool logic with size-only buffers. Over 250,000 deterministic mixed operations, the selected sizes, eviction order by size, retained bytes, and occupied classes matched a simple reference implementation. The patch also applies cleanly to upstream commit `5d91fde`.

In-game Radeon measurements are pending. A useful comparison would use the same warm-cache route and launcher settings with frame generation off, recording native median FPS, frames over 100 ms, and CPU submission time.

Cross-target type checking passed on Linux with the pinned Rust toolchain using `cargo check --locked --target x86_64-pc-windows-msvc -p victory-gpu --features blake3/pure`. The portable BLAKE3 feature avoids the unavailable MSVC assembler. A native Windows release build remains to be verified.

`cargo xtask policy` passed (330 files). The xtask suite passed 10 of 11 tests. The remaining test, `switches::documented_switches_are_read`, also fails on the unmodified base because the README uses `VICTORY_NAME` as a placeholder.
