# Pulse 0.39.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Memory comparison in 0.39

The comparison stores a fixed set of working set and private commit readings keyed by PID and creation time. Each refresh compares the latest snapshot with that set before sorting. The baseline does not grow as new processes arrive. Pulse reuses the process readings from the regular scan. There are no additional polling timers or per-process handle requests. The default view allocates no baseline.

Run `./tools/memory.ps1 -Capture` in Windows PowerShell to launch a temporary parent and two child processes. The test allocates 16 MiB in the parent and checks the change column, sort order, selection, filter, navigation to Recent exits, narrow layout, reset and return to normal columns. The two previews are `artifacts/pulse.memory.png` and `artifacts/pulse.memory.small.png`.

### Local comparison on 2026-12-21

`./tools/profile.ps1 -CompareMemory -Seconds 20` ran both layouts at one-second refresh with 800–835 process rows. The second round reversed the launch order. This measures the whole layout including the different sort orders.

| Measurement | Default layout | Compare memory |
| --- | ---: | ---: |
| Private memory, round 1 | 5.01 MiB | 4.72 MiB |
| Private memory, round 2 | 4.67 MiB | 5.02 MiB |
| CPU time, round 1 | 20.03 ms/s | 17.10 ms/s |
| CPU time, round 2 | 20.22 ms/s | 21.86 ms/s |

The two layouts averaged 4.84 and 4.87 MiB private memory. Differences changed direction between runs, so these short samples cannot isolate the cost of the baseline.

In a separate comparison against 0.38, the first 15-second Auto round showed 826 rows in both windows and 17.70 ms/s CPU for 0.39 versus 12.46 ms/s for 0.38. The second round ended with 145 versus 822 rows. The cause was unclear, so the two rounds cannot support a comparison of Auto performance. The profiler now checks that both windows end on the unfiltered List view.

A repeat at fixed one-second refresh with 813–816 rows averaged 19.09 ms/s CPU time and 4.80 MiB private memory for 0.39 versus 19.07 ms/s and 4.92 MiB for 0.38. These are averages of two 15-second rounds with reversed launch order.

The portable build grew from 917.5 to 924.5 KiB. Formatting and Clippy passed. The Rust suite passed 134 tests with 11 ignored. The live comparison test, all 15 columns, switching layouts, light and dark themes, search, F3 navigation and repaint checks passed. All 1,120 immediate resize comparisons matched.
