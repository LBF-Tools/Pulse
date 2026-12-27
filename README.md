# Pulse 0.22.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Process columns and startup in 0.22

The default live table keeps its six columns. Optional columns reuse the existing snapshot and add no polling timer. Enabling either I/O column starts rate tracking. Disabling both discards the previous counters. A new process, a reused PID, a counter decrease or a gap of eight seconds or more breaks the interval. A group shows a rate only if every member has a reading.

The native x64 snapshot exposes transfer counts in a region reserved by the public SDK. When first enabled, Pulse brackets a native scan with [GetProcessIoCounters](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getprocessiocounters) calls on itself. If either transfer count falls outside those bounds, native rates stay unavailable for the session. The compatibility collector reads the documented counters on the handles it already uses.

The first verified icon request now queues the icon loader through the sampler. The loader runs on its own thread, so file and icon extraction stay separate from sampling and painting. A direct System monitor launch needs no icon thread until a live row asks for an icon.

Run `./tools/columns.ps1 -Capture -Seconds 15` to exercise the header menu, I/O preset, a real file write and cell repaint, sorting, all available columns, Recent exits, restoration of the search and selection, horizontal scrolling at minimum size, theme switching and a reset through the More menu. The images go to `artifacts/pulse.columns.png` and `artifacts/pulse.columns.small.png`.

### Local verification on 2026-12-20

In 12 diagnostic launches, the collector finished before control creation every time. Delaying the first buffer resize did not improve startup in the initial comparison, so the release keeps immediate trimming. The measurements below use the final portable build with on-demand icon loading.

| Measurement | 0.21 | 0.22 |
| --- | ---: | ---: |
| Median time to populated list | 73.8 ms | 74.2 ms |
| 95th percentile time to populated list | 104.0 ms | 89.0 ms |
| Median launch through first search | 85.3 ms | 87.6 ms |
| 95th percentile launch through first search | 127.6 ms | 103.1 ms |
| Mean CPU time per second in Auto | 6.24 ms | 5.08 ms |
| Mean private memory in Auto | 4.29 MiB | 4.35 MiB |
| Executable size | 588 KiB | 598.5 KiB |

Startup used 50 alternating warm launches per build. The median stayed close, and the 95th percentile fell in this run. Desktop load varied considerably between comparisons. These measurements do not establish a consistent launch speedup.

Auto used two paired 20-second rounds with launch order reversed and 613–616 processes. Pulse 0.22 used 4.69 and 5.46 ms of CPU time per second, compared with 3.90 and 8.58 for 0.21. The result changed direction between rounds and the 0.22 average was just over the 5 ms/s target.

Run `./tools/profile.ps1 -CompareIO -Seconds 20` to compare two copies of the same release. Both refresh every second and sort by working set. One uses the default columns and the other replaces Threads and Peak CPU with Read I/O and Write I/O.

Across two 20-second rounds with 613–619 rows and reversed launch order, the default layout averaged 13.66 ms of CPU time per second and 4.33 MiB private memory. The I/O layout averaged 14.84 ms/s and 4.35 MiB. This comparison includes repainting the new readings. It measures the fixed one-second setting separately from Auto.

The release passed 73 Rust tests with six opt-in benchmarks and fixtures skipped, the live I/O and process smoke checks, direct System monitor checks and all 1,904 immediate and settled resize comparisons.
