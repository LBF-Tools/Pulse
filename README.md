# Pulse 0.16.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## System monitor in 0.16

The compact monitor uses the existing worker to read aggregate CPU times and physical memory. The process sampler sleeps until the list reopens. Starting with `--monitor` also avoids allocating the initial process snapshot. Switching from an open list keeps its rows in memory to restore the previous selection and layout.

Run `./tools/watch.ps1 -Exe ./dist/Pulse.exe -System -Seconds 40` on an interactive Windows desktop. The test measures a direct launch after a 1.5-second warm-up. It checks that the first process list populates on return. A second instance opens the monitor from the menu, verifies that its hidden list stays unchanged when a fixture exits, then checks that the exited row disappears on return. The test also exercises a graph click, a quick return with a live selection, resizing, theme switching, minimize and restore. Add `-Capture` to save the regular and minimum-size views in `artifacts`.

### Local verification on 2026-12-18

These are separate 40-second runs on the same desktop. Both views sampled once per second. The full list had 582 rows. The compact view sampled aggregate counters only, so it cannot identify which process caused a spike.

| View | CPU time per second | Private memory | UI thread, million cycles/s | Workers, million cycles/s |
| --- | ---: | ---: | ---: | ---: |
| Direct System monitor | 0.78 ms | 2.30 MiB | 2.93 | 0.18 |
| Full process list | 12.11 ms | 3.91 MiB | 5.94 | 28.02 |

The full list still exceeds the 5 ms/s CPU goal on this machine. Short local runs are sensitive to background load and Windows CPU timer resolution.

An initial run of 15 alternating warm launches per build included a 731 ms wait for the first populated list in 0.16. The median was 59.7 ms. In a repeat with the starting order reversed and 40 launches per build, the median was 67.6 ms for 0.16 and 69.2 ms for 0.15. The respective 95th percentiles were 98.2 ms and 89.5 ms. The longest wait in the repeat was 113.9 ms. The cause of the earlier delay remains unknown.

The executable is 478 KiB. All 43 regular tests passed. The system monitor and process Watch checks passed, as did the Windows smoke test with live pixel comparisons. All 840 immediate resize comparisons and all 840 comparisons after 95 ms matched.
