# Pulse 0.30.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Auto refresh and App history in 0.30

On this desktop with 494 processes, the Windows process query took about 6.67 ms of CPU time per scan. Parsing with row reuse took about 0.008 ms. Pulse now reduces the number of full queries during prolonged fluctuations. It still checks system counters every second in foreground Auto and maintains separate baselines for graphs and process averages.

### Local verification on 2026-12-21

Replaying the same recorded system counters through both scheduling policies gave the following full scan counts. This comparison holds desktop activity constant. Real CPU cost also depends on the number of processes and threads, and on how much the UI redraws.

| Trace | 0.29 | 0.30 |
| --- | ---: | ---: |
| 91 probes over 90 seconds of fluctuating load | 75 | 37 |
| 161 probes over 160 seconds of quieter activity | 42 | 40 |

Use `./tools/record-load.ps1 -Seconds 90` to capture aggregate idle time, total time and available memory. Run `cargo test --locked replay_load -- --ignored --nocapture` to compare both policies. For a separate trace, pass `-OutputFile` and set `PULSE_LOAD_TRACE` to that path before replaying.

With the default list open and history off, 50 alternating warm launches per build produced these local timings. The list timer ends at the first successful row count. The search timer includes launch, entering **p** and painting the filtered list.

| Measurement | 0.29 | 0.30 |
| --- | ---: | ---: |
| Median time to populated list | 81.9 ms | 83.1 ms |
| 95th percentile time to populated list | 132.8 ms | 153.3 ms |
| Median launch through first search | 95.7 ms | 96.9 ms |
| 95th percentile launch through first search | 151.8 ms | 173.3 ms |
| Executable size | 786 KiB | 811 KiB |

The packaged build was 1.2 ms slower at the median and 20.5 ms slower at the 95th percentile for the populated list. Launch times varied substantially with desktop load. The separate module probe found 33 modules in each build and none of the five optional DLLs it checks.

Two paired 40-second foreground Auto runs with 492–502 processes reversed launch order in the second round. The packaged build used 4.69 and 3.12 ms of CPU time per second. Version 0.29 used 5.46 and 2.34 ms/s. Both builds averaged about 3.9 ms/s, below the 5 ms/s goal on this workload. Mean private memory was 4.27 MiB for 0.30 and 4.40 MiB for 0.29.

An earlier pair with 492–518 processes and the same sampling policy averaged 7.23 ms/s for the development build and 8.01 ms/s for 0.29. Both exceeded the goal. The trace replay shows that the new policy can reduce scan counts substantially, while the live runs show how much results depend on workload. The App history panel was closed in all four rounds. Repeat with `./tools/profile.ps1 -Exe ./dist/Pulse.exe -Baseline ./artifacts/v0.29.0/Pulse.exe -Adaptive -Seconds 40` if you have the local baseline.

With recording enabled, updating the App history totals took 18.44 µs at 500 synthetic process rows, 34.83 µs at 1,000 rows and 188.23 µs at 5,000 rows. Each case used 150 executable names. These are medians of seven batches of 200 updates after warmup. They exclude process collection, sorting and paint. Repeat with `cargo test --release --locked profile_app_history -- --ignored --nocapture`.

The App history UI test starts three disposable processes sharing an executable name with spaces. It exercises search, navigation to the live group, exit, reset, minimize, restore and stop. The captured example showed a 16 MiB private memory increase and 343 ms of CPU time during a requested 16 MiB allocation and 350 ms of work. Screenshots include local process names. Omit `-Capture` to skip them.
