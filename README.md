# Pulse 0.6.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Resize and refresh checks in 0.6

The window now moves child controls together and queues a repaint of the entire layout. Buttons, the refresh selector and the list header can use the current theme throughout a resize. The resize test compares actual control pixels after each change with the same controls before resizing. It covers horizontal drags and simultaneous width and height changes in both light and dark mode, with details closed and expanded. Keep the test window unobstructed.

The adaptive profile launches two instances of the same build 400 ms apart. It simulates an active Auto window and runs the other at a fixed one-second interval. Both measurements start together after startup and include Auto's initial fast period. The script checks the Auto footer once a second. These checks indicate the displayed interval and do not count scans. After timing, it looks for the slower interval and sends a Home key to verify that input restores the fast interval. The wake check is inconclusive if the desktop stays busy. The unit tests cover simulated load, memory pressure, missing counters and user input.

### Local verification on 2026-12-16

The initial resize test found 56 mismatches in 168 comparisons on 0.5. All 168 passed after the fix. Rapid horizontal resizing brought the test to 336 comparisons. Including the expanded Details panel and Copy path button brought the total to 728. All 728 passed on 0.6.

One smoke-test launch took 620 ms to return a populated list. The next 20 measured warm launches had a median of 130.6 ms and a 95th percentile of 183.6 ms. These timings exclude presentation latency.

The first adaptive run saw no quiet interval in 30 seconds. Early sequential comparisons produced inconsistent results as the desktop load changed. The revised test measured both modes simultaneously for 60.4 seconds. Both ended with 603 rows.

| Measurement | Auto | Fixed one second |
| --- | ---: | ---: |
| CPU time per second | 14.48 ms | 14.99 ms |
| UI thread, million cycles per second | 12.50 | 13.19 |
| Other threads, million cycles per second | 32.19 | 34.07 |
| Private memory at the end | 4.22 MiB | 4.38 MiB |

The slow interval appeared on 9 of 60 checks. A test keystroke restored the one-second footer in 108 ms. This single busy-desktop run showed a small difference, and both modes exceeded the 5 ms/s target. In the separate simulated test, a full quiet minute after settling scheduled 12 process scans, then a 12-point rise in CPU triggered a scan at the next one-second check. The portable binary is 422 KiB.
