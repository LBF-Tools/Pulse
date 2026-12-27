# Pulse 0.18.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Recent exits in 0.18

The exit log compares consecutive process snapshots already delivered to the UI. If every process identity is unchanged and in the same position, the comparison stops there. Otherwise it indexes the new PIDs and creation times in reusable storage. It copies only departing rows into a bounded queue. No additional process enumeration, file access or background polling is required. The existing timer updates the Last seen column and expires old records.

Run `./tools/exits.ps1 -Exe ./dist/Pulse.exe -Capture` to exercise the history with disposable test processes. The test checks filtering, sorting, read-only selection, clearing the history, restoring a live selection and dropping an exited selection. The capture option saves normal and narrow views to `artifacts`.

### Local verification on 2026-12-19

These are paired measurements on the same desktop. Startup used 25 alternating warm launches per build. CPU and memory figures average two 20-second runs of both builds together at a fixed one-second refresh. The second run reversed the launch order. There were 676–715 live rows.

| Measurement | 0.17 | 0.18 |
| --- | ---: | ---: |
| Median time to populated list | 115.0 ms | 115.1 ms |
| 95th percentile time to populated list | 252.8 ms | 289.8 ms |
| Median time from launch through first search | 135.4 ms | 140.8 ms |
| CPU time per second | 25.26 ms | 24.20 ms |
| Private memory | 4.60 MiB | 4.66 MiB |
| Executable size | 487 KiB | 506.5 KiB |

Load varied substantially. In 0.18 the first CPU run measured 18.72 ms/s and the second measured 29.68 ms/s. Neither build met the 5 ms/s goal. These paired runs do not establish an overall CPU improvement.

The separate `tools/search.ps1` comparison typed each prefix and cleared the field. For `pulse.exe`, the two round medians were 78.01 and 70.04 million UI thread cycles in 0.17, and 62.57 and 67.90 million in 0.18. For `12345`, the medians were 80.03 and 68.36 million in 0.17, and 69.12 and 109.47 million in 0.18. The numeric search results varied in both directions. Each round used 15 sequences after warm-up.

Run `cargo test --release --locked profile_exits -- --ignored --nocapture` for the isolated comparison cost. The median of seven batches was 0.38 µs for 500 rows in unchanged order and 6.63 µs for reordered rows. At 5,000 rows it was 3.40 µs and 68.49 µs respectively. This test keeps membership constant, so it excludes cloning departed records, Windows collection and drawing.

All 52 regular tests passed. Windows checks passed for Recent exits, live filtering, tree navigation, repainting, process Watch and System monitor. All 952 immediate control comparisons and 952 comparisons after 95 ms matched during resizing.
