# Pulse 0.23.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Network and Auto refresh in 0.23

The release delay-loads IP Helper and uses the existing background action worker for [TCP](https://learn.microsoft.com/en-us/windows/win32/api/iphlpapi/nf-iphlpapi-getextendedtcptable) and [UDP](https://learn.microsoft.com/en-us/windows/win32/api/iphlpapi/nf-iphlpapi-getextendedudptable) owner tables. Pulse verifies PID and creation time, keeps the process handle open and checks that it is still running after all four reads. A single reusable buffer handles table growth up to 16 MiB per table. Rows from other processes are discarded. Only one check is pending at a time for the current page. Late replies cannot replace a newer snapshot. Unchanged automatic replies skip repainting.

Run `./tools/network.ps1 -Exe ./dist/Pulse.exe -Capture -Seconds 20` to launch a disposable fixture with loopback-only sockets. The test pauses the view, closes a UDP endpoint, checks the paused snapshot, refreshes manually, restores a socket and resumes. It checks both themes, minimum size, minimization, process exit and selection restoration. The Startup apps check verifies the menu entry without launching Settings or changing sign-in behavior. The screenshots are `artifacts/pulse.network.png` and `artifacts/pulse.network.small.png`.

The new Auto policy preserves one-second system checks and a maximum five-second interval between full scans. In a simulated quiet start with one probe per second, it ran four full scans in the first seven probes, down from seven. Replaying a busier 91-probe recording requested 75 scans under both policies. User input cancels the shorter warm-up.

### Local verification on 2026-12-20

These measurements compare the packaged x64 builds on one desktop. Startup used 50 alternating warm launches per build. Auto ran in two paired 20-second rounds with launch order reversed and 572–595 processes. Network was closed in both comparisons.

| Measurement | 0.22 | 0.23 |
| --- | ---: | ---: |
| Median time to populated list | 82.0 ms | 85.5 ms |
| 95th percentile time to populated list | 211.1 ms | 129.3 ms |
| Median launch through first search | 101.6 ms | 105.8 ms |
| 95th percentile launch through first search | 240.2 ms | 157.0 ms |
| Mean CPU time per second in Auto | 7.42 ms | 3.90 ms |
| Mean private memory in Auto | 4.74 MiB | 4.73 MiB |
| Executable size | 598.5 KiB | 631 KiB |

The new build was 3.5 ms slower at the median and 81.8 ms faster at the 95th percentile for the populated list. Load varies between runs. Pulse 0.23 used 3.90 ms of CPU time per second in both Auto rounds, below the 5 ms/s target on this workload. The earlier build used 7.81 and 7.02 ms/s. These short measurements include Windows CPU accounting granularity.

With Network open on a process with four loopback endpoints, the entire app averaged 10.16 ms of CPU time per second and 4.79 MiB private memory over 20 seconds. The cost of querying the four owner tables depends on all sockets on the machine.

A separate 15-second wake check saw the slower interval after 3.8 seconds and the fast interval 28 ms after a keystroke. Auto used 6.25 ms/s in this run, above the 5 ms/s goal, alongside a fixed one-second copy at 9.36 ms/s. The target is workload-dependent.

The packaged release passed 78 Rust tests, with six opt-in benchmarks and fixtures skipped. The network fixture, live process and column checks, file lookup, CPU history, recent exits and 1,904 immediate and settled resize comparisons passed. Formatting and Clippy checks passed.
