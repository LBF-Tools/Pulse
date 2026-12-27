# Pulse 0.20.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## CPU history in 0.20

Pulse uses the existing snapshots and timestamps. A single pass through the rows keeps five candidates and copies only the winners into the rolling history. It stores a process identity, a bounded name, CPU share and working set for each winner. Matching a point by its exact timestamp prevents a system-only probe from inheriting a nearby scan's ranking. There is no new background timer, process query or disk log.

Run `./tools/spikes.ps1 -Exe ./dist/Pulse.exe -Seconds 20 -Capture` to check navigation, keyboard controls, clearing, theme changes, resizing, restoration after minimizing and a jump into the live tree. The optional measurement includes full process scans while the chart is open. The hidden table retains its previous row count until you leave the chart.

### Local verification on 2026-12-19

This comparison alternated 50 warm launches per build. Two 20-second rounds measured the full process list at a fixed one-second refresh, with launch order reversed for the second round. Both builds ran together with 546–560 rows.

| Measurement | 0.19 | 0.20 |
| --- | ---: | ---: |
| Median time to populated list | 104.7 ms | 102.0 ms |
| 95th percentile time to populated list | 363.0 ms | 209.3 ms |
| Median time from launch through first search | 127.6 ms | 123.1 ms |
| Mean CPU time per second | 16.71 ms | 17.96 ms |
| Mean private memory | 4.11 MiB | 4.18 MiB |
| Executable size | 532.5 KiB | 555.5 KiB |

The paired CPU readings for 0.20 were 20.30 and 15.61 ms/s. The baseline measured 16.26 and 17.16 ms/s. The direction changed between rounds, and both builds exceeded the 5 ms/s goal. Load and scheduling varied during the comparison.

To separate the costs, run `cargo test --release --locked --offline profile_view -- --ignored --nocapture` for the synthetic model and `cargo test --release --locked --offline compare_collectors -- --ignored --nocapture` for the Windows providers. In this run the history update took 0.59 µs for 300 synthetic rows, 1.47 µs for 1,000 and 6.51 µs for 5,000. These are elapsed times per sample, measured separately from collection and painting.

On a desktop with roughly 600 processes, the native Windows query alone averaged 15.19 ms of calling-thread CPU per scan. The complete native read and parse averaged 15.34 ms. Parsing the same buffer took 0.021 ms of wall time. Each case ran 108 times in rotating batches. The query alone exceeded the one-second mode's CPU budget on this machine.

With CPU history open and full scans continuing every second, a separate 20-second run used 21.85 ms of CPU time per second and 4.22 MiB of private memory. The system was under variable load, so this figure cannot isolate the cost of drawing the chart.

All 60 regular tests passed. Windows checks covered CPU history, Recent exits, live graphs, themes, sorting, filters, process selection, Tree, Apps, System monitor and logical processors. All 952 immediate and 952 delayed resize comparisons matched.
