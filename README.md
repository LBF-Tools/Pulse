# Pulse 0.10.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Process collection in 0.10

The sampler starts with 2 MiB of aligned storage to avoid a separate sizing query on typical launches. It can grow to 64 MiB. After reading the names and counters, Pulse trims substantial excess space, leaving 128 KiB for growth. It waits for 30 consecutive smaller snapshots before shrinking again. A fallback immediately releases the native buffer.

### Local comparison on 2026-12-16

Run `cargo test --release --locked compare_collectors -- --ignored --nocapture` on a Windows x64 desktop to compare the available methods. The benchmark rotates the order of 12-read batches. It prints aggregate timings and counts only. The experimental providers are compiled into tests only.

On Windows 11 build 26100.4351, 84 reads per method gave the following averages. Timings cover collection and parsing before sorting, delta calculation or drawing. Thread CPU time uses coarse Windows accounting, which can give slightly higher values than elapsed time over short batches.

| Method | Calling thread CPU | Elapsed per read |
| --- | ---: | ---: |
| Native, reused storage | 14.32 ms | 13.87 ms |
| Native, fresh rows and empty buffer | 18.97 ms | 19.06 ms |
| Native, fresh rows and 2 MiB initial buffer including trimming | 14.51 ms | 15.01 ms |
| Windows session enumeration, level 1 | 25.11 ms | 25.70 ms |
| Tool Help and per-process queries | 32.18 ms | 32.91 ms |
| Process V2, six raw counters | 79.24 ms | 80.25 ms |

The initial native check returned timing and memory data for 631 of 631 rows. Tool Help returned both for 470 of 632. [Windows session enumeration](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsenumerateprocessesexw) returned 475 rows on its last call. Its [record format](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/ns-wtsapi32-wts_process_info_exw) also lacks creation time and uses a 32-bit working set. The [Process V2](https://learn.microsoft.com/en-us/windows/win32/perfctrs/collecting-performance-data) measurement reads raw arrays before matching individual instances. Neither alternative includes the extra work needed to verify process identity for actions.

The newer [Windows basic process query](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntquerysysteminformation) requires build 26100.4770 or later and omits the live resource counters. Querying aggregate process and thread counts just to estimate buffer size also cost 31.36 ms here. Pulse retains the native full snapshot. The first-read improvement does not reduce the cost of subsequent full queries.

### Launch and UI checks

Two runs of 40 warm launches per version alternated the launch order and reversed which build started first. The table combines all 80 samples per build. The first scan runs concurrently with window creation. The small differences in control response do not establish a consistent startup improvement.

| Time from launch | 0.9 median | 0.10 median | 0.9 p95 | 0.10 p95 |
| --- | ---: | ---: | ---: | ---: |
| First nonempty list query | 101.8 ms | 100.0 ms | 144.8 ms | 145.2 ms |
| First search settled | 117.3 ms | 118.1 ms | 166.5 ms | 164.7 ms |

All 35 regular tests passed, including buffer growth, trimming, recovery and rejection of an incorrect process identity. The Windows smoke test passed in both themes. Resize checks matched all 728 comparisons with no delay and all 728 after 95 ms. The 428 KiB executable used 4.30–4.50 MiB of private memory while visible during this short run. Fixed one-second List refresh used 15.59 ms/s of CPU time over six seconds, still above the 5 ms/s goal.
