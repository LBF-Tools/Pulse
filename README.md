# Pulse 0.13.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Single-process sampling in 0.13

A local benchmark on 574 processes measured 9.06 ms of CPU time per full Windows query and 0.008 ms to parse the reused rows. A complete query every second would exceed the 5 ms/s goal before drawing starts. The fixed one-second list continues to scan every process on every tick.

Watch uses [GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes) to check creation time on each read. It obtains the [memory counters](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getprocessmemoryinfo) and checks liveness on the same process handle. Each read releases its handle and a late reply from a previous session is discarded. The action worker performs the reads. This mode adds no dependencies or permanent threads.

Run `./tools/watch.ps1 -Exe ./dist/Pulse.exe -Seconds 30 -Capture` to exercise the compact view. The test starts a temporary process, generates a brief CPU load and a memory allocation, then measures Pulse. It also checks theme switching, resizing, minimize and restore, process exit, and the return to normal and maximized windows.

### Local verification on 2026-12-17

The portable executable is 464 KiB. All 38 regular Rust tests passed. The Windows smoke and Explorer checks passed, along with 840 immediate resize comparisons and 840 after 95 ms. The compact view was tested in both themes, including exit and restoration of a maximized window.

Two separate 30-second runs on this desktop used a one-second refresh interval. Watch followed a single test process after its initial CPU and memory changes. List tracked 581 live processes.

| View | UI million cycles/s | Worker million cycles/s | Total million cycles/s | Private memory |
| --- | ---: | ---: | ---: | ---: |
| Watch | 4.58 | 0.28 | 4.86 | 4.03 MiB |
| List | 12.89 | 45.37 | 58.26 | 4.54 MiB |

The numbers describe two different workloads. The coarse CPU timer registered 0 ms/s for Watch even though cycle counters recorded work. List used 17.18 ms/s, still above the 5 ms/s target. The tests do not establish a general CPU or battery-life guarantee.
