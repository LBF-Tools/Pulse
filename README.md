# Pulse 0.15.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Search and Freeze order in 0.15

In List, extending a search checks only the rows that matched the preceding text. Backspacing, replacing text, changing views and receiving a new sample all start from the full sorted list. If an extended search keeps exactly the same matches and the list is already at the top, only the edit field needs updating. Tree and Apps still check every process to preserve parent and group context. PID searches match decimal substrings such as `02` in `102` without allocating a string for every PID.

Freeze order reuses positions from the previous sample, including hidden rows. It removes gaps left by exited processes and sorts only new arrivals. Process identity includes creation time, so a new process with a reused PID gets a new position. Sampling intervals and counter precision are unchanged.

### Local verification on 2026-12-18

Run `cargo test --release --locked --offline profile_view -- --ignored --nocapture` to measure the view model in isolation. The same benchmark ran against both versions. It rotates the input rows before each rebuild and types every prefix of `worker.exe` or `12345` before clearing the search. The table shows microseconds per rebuild or complete search sequence, using the median of three runs of seven timed batches each. It excludes Windows process collection and drawing.

| Rows | Frozen rebuild, 0.14 → 0.15 | Name search, 0.14 → 0.15 | PID search, 0.14 → 0.15 |
| ---: | ---: | ---: | ---: |
| 300 | 57.75 → 6.38 | 24.71 → 3.60 | 52.43 → 13.71 |
| 1,000 | 231.27 → 22.44 | 74.97 → 11.36 | 177.94 → 40.55 |
| 5,000 | 1,541.85 → 130.97 | 455.46 → 71.02 | 1,021.87 → 213.69 |

Normal memory sorting at 5,000 rows took 227.20 µs in 0.14 and 224.88 µs in 0.15.

For a live Windows comparison, run `./tools/search.ps1 -Exe ./dist/Pulse.exe -Baseline ./artifacts/v0.14.0/Pulse.exe`. Omit `-Baseline` for a single build. This test sets each prefix in the search field, flushes pending paints and clears the field. It measures UI thread cycles for each full sequence, including control updates. It excludes keyboard input latency and final screen composition.

| Search | 0.14, million cycles | 0.15, million cycles | Reduction |
| --- | ---: | ---: | ---: |
| `pulse.exe` | 74.04 | 50.22 | 32% |
| `12345` | 60.37 | 52.10 | 14% |

Each result averages two round medians with 15 samples after two warm-ups. Launch order reversed for the second round. Results depend on which processes match on the test desktop.

Across 15 alternating warm launches per build, the first populated list responded in a median 67.0 ms in 0.15 and 66.9 ms in 0.14. Median time from launch through the first filtered list was 81.1 ms and 80.8 ms respectively. The slowest launch through the filtered list took 116.9 ms and 106.7 ms respectively.

At a fixed one-second refresh, a separate 15-second run of 0.15 with 564 rows used 3.95 MiB of private memory and 11.45 ms of CPU time per second. The 5 ms/s goal remains open. A separate collection profile on this desktop with 544 processes measured 7.71 ms of CPU time per Windows process query alone.

The portable build is 466 KiB. All 42 regular tests and the Windows smoke test passed. The resize test matched all 840 control images immediately after resizing and all 840 after a 95 ms delay.
