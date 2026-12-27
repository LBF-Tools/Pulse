# Pulse 0.42.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Startup and process collection in 0.42

Pulse now creates **Actions** and **Inspect threads** when a selection first needs them. Opening **Details** creates its four controls. Pulse keeps these controls for later use, applies the current display scale and theme, and registers the tooltips once. This saves six native child windows on launch and shifts some work to the first selection and inspection.

In 16 diagnostic launches of 0.41, the median first scan took 7.3 ms and overlapped window creation. Setting up the controls after the main window was created took 22.6 ms at the median. These measurements start inside the app and exclude the time Windows spends loading the executable.

When processes exit, their positions in the recycled snapshot can shift. If the current slot belongs to a different process, the collector checks up to eight later slots for a matching PID and creation time. It compares the full name before keeping the old search text. It reads all counters from the new snapshot. Larger changes fall back to decoding the incoming name. The collector adds no persistent index, queries or timers.

### Local comparison on 2026-12-22

A replay used 512 synthetic process records. Each entry below is the median of nine batches of 500 parses, excluding the setup for each parse. The baseline uses the original 0.41 parser in the same benchmark harness.

| Missing rows at the start of the new snapshot | 0.41 parser | 0.42 parser |
| --- | ---: | ---: |
| None | 6.75 µs | 6.66 µs |
| One | 28.06 µs | 7.60 µs |
| Four | 28.58 µs | 8.18 µs |

The separate live collector benchmark with 454 processes measured 5.15 ms of wall time for the Windows query alone and 0.006 ms to parse reused rows. The query still dominates full scans. These parser savings do not establish a reduction in Windows query cost.

The startup test alternated 60 warm launches per build. It checked the first search, selected the test instance by exact PID and verified its full executable path in Details. Times are milliseconds. Tail measurements use the 95th percentile.

| Checkpoint | 0.41 median | 0.42 median | 0.41 p95 | 0.42 p95 |
| --- | ---: | ---: | ---: | ---: |
| Launch to populated list | 71.4 | 66.9 | 93.9 | 104.8 |
| Launch through first search | 85.0 | 81.6 | 110.2 | 124.8 |
| First search after list ready | 14.6 | 13.4 | 21.7 | 22.5 |
| First selection | 2.5 | 3.2 | 3.6 | 6.4 |
| First Details including path | 10.7 | 12.3 | 14.8 | 25.5 |

The executable grew from 927 to 928.5 KiB. Both builds loaded 32 modules with none of the optional libraries checked.

A second test alternated 100 warm launches per build using the packaged 0.42 executable. The median populated list improved again, from 73.0 to 69.7 ms. The 95th percentile changed direction, from 100.3 to 98.4 ms. Median launch through first search fell from 87.7 to 81.9 ms, although the 95th percentile rose from 115.7 to 123.6 ms. First selection took 3.2 ms versus 2.5 ms, and opening Details took 12.4 ms versus 10.6 ms at the median. These runs show a consistent tradeoff in median timings. They do not establish better worst-case launch latency.

At fixed one-second refresh with 445 rows, two 20-second rounds averaged 8.59 ms/s CPU for 0.42 and 8.20 ms/s for 0.41. Worker cycles were nearly identical at 18.72 and 18.71 million/s respectively. Both builds exceeded the 5 ms/s target in this mode. The launch order reversed between rounds.

At the default Auto refresh setting with 443–446 rows, two 25-second rounds averaged 0.94 ms/s CPU and 4.14 MiB private memory for 0.42, compared with 1.87 ms/s and 4.28 MiB for 0.41. Both were below the CPU target. The coarse Windows CPU timer and changes in system activity make these short runs unsuitable for estimating a percentage improvement.

Formatting and Clippy passed. The Rust suite passed 139 tests with 12 ignored. The new test covers an exit, a name change, PID reuse and fresh counters in one batch. The live checks covered all 13 sidebar pages, first selection, Details reuse, tooltip counts, both themes, growth filters, I/O, Recent exits and all 1,120 immediate resize comparisons.

To repeat the measurements in Windows PowerShell, use a saved 0.41 executable and a release build of this version.

```powershell
$previous = '.\artifacts\v0.41.0\Pulse.exe'
.\tools\startup.ps1 -Baseline $previous -Runs 60 -Inspect -Modules
.\tools\startup.ps1 -Exe .\dist\Pulse.exe -Baseline $previous -Runs 100 -Inspect -ShowSamples
.\tools\profile.ps1 -Baseline $previous -Seconds 20
.\tools\profile.ps1 -Baseline $previous -Adaptive -Seconds 25
cargo test --release --locked profile_row_reuse -- --ignored --nocapture
```
