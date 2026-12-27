# Pulse 0.19.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Logical processors in 0.19

[Windows Task Manager](https://learn.microsoft.com/en-us/troubleshoot/windows-server/support-tools/support-tools-task-manager) offers logical processor charts and kernel times. [Argus](https://github.com/Ray-lea/Argus) also presents individual CPU histories. Pulse uses the existing monitor window, worker and one-second timer for this view.

Only the grid requests the [Windows processor performance counters](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntquerysysteminformation). The worker reads every CPU in one call. Pulse supports a single processor group with up to 64 logical processors and rejects partial batches. It checks the interval and subtracts idle time from kernel time before drawing. The first reading establishes a baseline. Missing readings, counter resets and gaps of three seconds or more cannot produce a new percentage. The display retains up to 60 seconds of samples in memory.

### Local verification on 2026-12-19

On this 32-processor desktop, direct launch with kernel traces enabled used **1.56 ms of CPU per second** and **2.34 MiB of private memory** over 20 seconds. The hidden process list remained empty. These figures apply to the grid alone.

The process-list comparison alternated 50 warm launches per build. The CPU test ran both builds at a fixed one-second refresh, with two 15-second and two 30-second rounds. The second round of each pair reversed launch order. There were 582–603 rows.

| Measurement | 0.18 | 0.19 |
| --- | ---: | ---: |
| Median time to populated list | 135.0 ms | 135.8 ms |
| 95th percentile time to populated list | 210.9 ms | 217.9 ms |
| Median time from launch through first search | 152.4 ms | 153.1 ms |
| CPU time per second, weighted by duration | 22.37 ms | 21.69 ms |
| Private memory, mean of four end readings | 4.22 MiB | 4.20 MiB |
| Executable size | 506.5 KiB | 532.5 KiB |

The shorter pair averaged 13.52 ms/s in 0.18 and 18.22 ms/s in 0.19. The longer pair averaged 26.80 and 23.43 ms/s respectively. The direction changed between runs, so these results do not establish an improvement. The full list still exceeds the 5 ms/s CPU goal.

In a separate 25-second comparison, Auto used 25.61 ms/s and the fixed one-second mode used 28.08 ms/s. Auto stayed at one second throughout. There was no quiet interval in the following 30 seconds, so the wake-on-input check was inconclusive.

All 57 regular tests passed. One live check summed the processor counters and verified that the results fell between two aggregate Windows readings. The Windows UI checks covered chart updates, mouse and keyboard selection, kernel time, both themes, minimize and restore, and returning to the list. All 952 immediate and 952 delayed control image comparisons matched during resizing.
