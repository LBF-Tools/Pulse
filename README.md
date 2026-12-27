# Pulse 0.12.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Interface in 0.12

The header and collapsed status bar together use 150 logical pixels, down from 219 in 0.11. This gives the process table room for roughly two additional rows at the same window size. The compact graphs still use elapsed time and the existing sample history.

The view tabs use native Windows controls with custom drawing. The **Actions** menu and right-click menu share the same selection checks. The **…** menu shows the current theme, frozen order and always-on-top state. All controls keep native rendering in high contrast. The update adds no dependencies.

### Local verification on 2026-12-17

The portable x64 executable is 451 KiB. All 36 regular Rust tests passed. The Windows smoke test exercised light and dark themes, keyboard and mouse navigation, action availability, selection changes during a popup, search clearing and live updates. The resize test matched 840 of 840 control images immediately and 840 of 840 after a 95 ms delay. Explorer selected the exact test file. Windows high contrast was not exercised on this desktop.

| Time from launch | 0.11 median | 0.12 median | 0.11 p95 | 0.12 p95 |
| --- | ---: | ---: | ---: | ---: |
| First nonempty list query | 102.7 ms | 94.1 ms | 168.9 ms | 119.9 ms |
| First search settled | 116.8 ms | 111.9 ms | 189.3 ms | 140.3 ms |

These are 20 alternating warm launches per build on this machine. Timings vary with desktop load. Visible private memory ranged from 4.57 to 4.64 MiB in the smoke test. List used 18.74 ms/s of CPU time at one-second refresh and 3.12 ms/s at five-second refresh in short samples. Fixed one-second refresh remains above the 5 ms/s goal.
