# Pulse 0.40.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Memory change filters in 0.40

**Ctrl+K** now offers **Private memory growth**, **RAM growth** and **New since baseline**. The first two use an editable 10 MiB threshold. Pulse compares signed byte counts before rounding. Filters use the same per-instance changes as the comparison columns. They add no new collection calls or timers. An unknown change and a process missing from the baseline both fail numeric comparisons, including equality to zero.

Run `./tools/growth.ps1 -Capture` in Windows PowerShell to check typed activation, all three presets, live matching after a 16 MiB allocation, selection clearing on reset, switching to Recent exits and back, and a process launched after the baseline. The test saves [the initial prompt](artifacts/pulse.growth.start.png), [waiting for growth](artifacts/pulse.growth.watch.png), [a matching process](artifacts/pulse.growth.png) and [a new process at narrow width](artifacts/pulse.growth.new.png).

### Local comparison on 2026-12-21

| Measurement | 0.39 | 0.40 |
| --- | ---: | ---: |
| Median time to populated list | 80.4 ms | 81.3 ms |
| 95th percentile time to populated list | 126.3 ms | 124.7 ms |
| Median launch through first search | 97.8 ms | 96.7 ms |
| 95th percentile launch through first search | 139.3 ms | 139.0 ms |
| Median time from list ready to first search | 16.0 ms | 15.1 ms |
| 95th percentile time from list ready to first search | 23.3 ms | 25.1 ms |
| Executable size | 924.5 KiB | 926 KiB |

The startup probe alternated 35 warm launches per build and typed `p`. It stops when the filtered list responds and excludes desktop composition. These results are close and the sample is small for estimating tail latency. Both builds loaded 33 modules and none of the optional libraries checked.

At one-second refresh, the unfiltered default view used more CPU time in all four paired runs with 555–577 processes. Two 15-second rounds averaged 13.54 ms/s for 0.40 and 11.45 ms/s for 0.39. Two 30-second rounds averaged 13.54 ms/s versus 11.71 ms/s. Private memory in the longer runs averaged 4.31 MiB versus 4.29 MiB. Launch order reversed within each pair. The cause of the CPU difference is unresolved. The default table had no active comparison or growth query.

For a separate measurement of just the new filter, run `cargo test --release --locked profile_view -- --ignored --nocapture`. The benchmark increases private commit by 16 MiB for one in four synthetic processes, then checks that `privatedelta>=10MiB` finds exactly those rows. The median time for one filtering pass was 1.79 µs at 300 rows, 5.98 µs at 1,000 and 33.75 µs at 5,000. These figures exclude collection, baseline capture, change calculation, sorting and painting.

Formatting and Clippy passed. The Rust suite passed 137 tests with 11 ignored. All 1,120 immediate resize checks matched. An initial smoke test timed out waiting for a thread-count reorder. The fixture now accounts for different initial thread counts and acknowledges thread creation before Pulse refreshes. The updated smoke test passed on both the candidate and the packaged release.
