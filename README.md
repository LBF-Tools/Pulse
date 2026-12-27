# Pulse 0.17.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Quick filters and tree navigation in 0.17

The six quick filters and typed comparisons use fields from the existing snapshot. Pulse parses conditions once per filter pass and evaluates them locally. Normal name and PID searches still narrow the previous results. Exact IDs and numeric comparisons scan all rows because adding a digit can introduce matches. Parent navigation checks the full snapshot only when opening the process menu or invoking the command.

### Local verification on 2026-12-18

The measurements below compare the portable builds on one Windows desktop. Startup used 25 alternating warm launches per build. The profiles ran both builds together at a fixed one-second refresh with 557–561 rows. Each result averages two 20-second runs with launch order reversed. Search costs average two round medians of 15 complete prefix sequences including clear and pending paints.

| Measurement | 0.16 | 0.17 |
| --- | ---: | ---: |
| Median time to populated list | 53.7 ms | 55.4 ms |
| Median time from launch through first search | 67.9 ms | 68.3 ms |
| CPU time per second | 13.67 ms | 12.11 ms |
| Private memory | 3.88 MiB | 3.88 MiB |
| UI thread cycles for `pulse.exe` | 42.60 million | 44.61 million |
| UI thread cycles for `12345` | 49.31 million | 48.79 million |
| Executable size | 478 KiB | 487 KiB |

Name search cost more in one round and less in the other. The full list remains above the 5 ms/s CPU goal. Background activity and timer precision can change these short measurements.

The release benchmark `cargo test --release --locked profile_view -- --ignored --nocapture` also measures a single pass of `worker.exe pid>=12345 mem<1MiB` on synthetic rows. It took 2.06 µs at 300 rows, 6.45 µs at 1,000 rows and 35.22 µs at 5,000 rows. These measurements exclude Windows collection and rendering.

Run `./tools/smoke.ps1 -Exe ./dist/Pulse.exe -CheckPaint` to test presets and navigation using a disposable process family. The test starts additional threads in the selected process and checks that it leaves the filtered list while remaining alive. Reversing the threshold must bring it back without restoring the old selection. The optional `-Capture` switch also records the filter menu and a compound search.

All 48 regular tests passed. Windows checks passed for live filtering, tree navigation, process Watch, System monitor and live repaints. The resize test matched all 952 control images immediately after resizing and all 952 after 95 ms, including the new filter control in both themes.
