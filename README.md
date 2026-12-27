# Pulse 0.7.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Refresh comparison in 0.7

The scheduler now separates a brief spike from user interaction. A short spike used to trigger six seconds of follow-up scans. Two seconds give Pulse another measurement of the spike and a check for continuing activity. A spike never shortens the six seconds reserved for user input. The sampler also reuses each check's system counters on a full scan.

On a 90-second local recording, the previous policy requested 39 full scans and the new policy requested 33, including the initial scan. Three seconds of follow-up requested 34 scans and one second requested 30. These counts describe the same replayed workload. They do not measure CPU time.

On 2026-12-16 two copies of the 0.7 build ran together for one minute, before the final resize change below. Auto displayed the five-second interval on 34 of 60 checks. A test key press restored the one-second footer in 71 ms.

| 0.7 on the same desktop | Auto | Fixed one second |
| --- | ---: | ---: |
| CPU time per second | 17.70 ms | 26.27 ms |
| Private memory at the end | 5.81 MiB | 5.79 MiB |
| Process rows at the end | 667 | 662 |

Auto used about 33% less CPU time in this single comparison. Both modes exceeded the 5 ms/s target. This test compares the two modes in 0.7. Desktop activity differed from earlier tests, so these numbers cannot establish a CPU improvement over 0.6.

An earlier one-minute run failed its wake check. The original test treated any footer change as a five-second interval. The revised test accepts only a change confined to the interval digit and reports unrecognized states. The table shows the rerun with zero unrecognized checks. The original failure was not reproduced.

### Resize and launch checks

Seven controls still showed old pixels during a rapid-resize test under load. Pulse now finishes painting the new layout before returning from the resize handler. All 728 checks passed twice on the final 424 KiB executable, first with the usual 95 ms delay and again with no delay (`./tools/resize.ps1 -SettleMs 0`). The Windows smoke test also passed.

On the busy desktop, the median time to query the first populated list was 286.9 ms for 0.7 and 266.7 ms for 0.6 across 15 alternating warm launches per version. A separate 15-launch run of 0.7 had a median of 244.8 ms. These short runs do not establish a startup improvement.

To compare policies on another workload, run `./tools/record-load.ps1 -Seconds 90` followed by `cargo test --locked replay_load -- --ignored --nocapture`. The optional recorder overwrites `artifacts/system-load.txt` with aggregate CPU counters and available memory. It captures no process names or IDs. Pulse itself keeps its history in memory.
