# Pulse 0.27.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Disk and network monitoring and efficiency mode in 0.27

The throughput view opens one [Windows performance counter query](https://learn.microsoft.com/en-us/windows/win32/api/pdh/nf-pdh-pdhaddenglishcounterw) on the existing worker. It samples the two PhysicalDisk total byte counters and reads [network interface counters](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/nf-netioapi-getiftable2ex). Rates use elapsed time and per-interface byte deltas. A reset on one network adapter invalidates that network interval. The process list, CPU overview and logical processor charts do no extra disk or network polling.

The scheduling panel follows [Windows Task Manager’s efficiency mode](https://devblogs.microsoft.com/performance-diagnostics/reduce-process-interference-with-task-manager-efficiency-mode/). Pulse reads the process power policy, preserves unrelated options and rechecks the original settings before applying changes. Windows applies affinity, priority and [power throttling](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation) separately. If the last operation fails, Pulse attempts to restore its earlier writes and checks the result. Use **Reload** if the final values could not be verified.

The normal process list now records the time of the most recent zero CPU reading separately. Idle processes no longer need a heap allocation for a queue of zero peaks. Once the last positive peak expires, Pulse releases that queue. A zero still expires after 60 seconds, preserving the distinction between an idle process and unavailable data.

Run `./tools/throughput.ps1 -Exe ./dist/Pulse.exe -Seconds 20 -Capture` to exercise direct startup, chart updates, resizing, theme changes and navigation. Run `./tools/performance.ps1 -Exe ./dist/Pulse.exe -Capture` to check efficiency mode on a disposable process. The test verifies cancellation, Low priority with EcoQoS, return to Normal priority with automatic power management, and unchanged processor affinity. To check the local counters directly, use `cargo test --locked live_traffic -- --ignored --nocapture`.

### Local verification on 2026-12-20

Pulse 0.26 and 0.27 ran 50 warm launches each in alternating order. CPU and memory figures are the means of two paired 45-second foreground Auto runs with 633–647 processes. The second round reversed the launch order. Both new features stayed closed.

| Measurement | 0.26 | 0.27 |
| --- | ---: | ---: |
| Median time to populated list | 80.8 ms | 81.4 ms |
| 95th percentile time to populated list | 116.1 ms | 136.8 ms |
| Median launch through first search | 98.1 ms | 97.1 ms |
| 95th percentile launch through first search | 155.6 ms | 160.2 ms |
| Mean CPU time per second in Auto | 8.68 ms | 6.77 ms |
| Mean private memory in Auto | 4.78 MiB | 4.77 MiB |
| Executable size | 727 KiB | 753.5 KiB |

The 0.27 median populated list took 0.6 ms longer. The 95th percentile increased by 20.7 ms. Pulse 0.27 used 6.94 and 6.60 ms/s of CPU time, compared with 11.10 and 6.25 ms/s for 0.26. The faster build varied by round. Both means exceeded the 5 ms/s goal. Private memory was nearly unchanged despite eliminating queue allocations for idle processes.

Two separate 20-second direct launches of the disk and network view used 1.56 and 3.12 ms of CPU time per second and 7.02 and 7.30 MiB of private memory. The test machine had one active hardware network adapter. Loading the Windows performance counters adds memory overhead to this view.

The release passed 96 Rust tests, formatting and Clippy. Eight optional tests and fixtures were skipped by the standard suite. The live counter probe ran separately. The packaged app passed all 1,904 immediate and settled resize comparisons, the process list and repaint checks, CPU and logical processor monitoring, GPU activity, file information, scheduling, suspension and automatic release. The throughput test now waits for the view transition after menu dismissal and verifies that the correct menu item is checked. Three consecutive runs passed after that test change.

[Disk and network](artifacts/pulse.throughput.png) · [Minimum size](artifacts/pulse.throughput.small.png) · [Efficiency mode review](artifacts/pulse.efficiency.png)
