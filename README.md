# Pulse 0.33.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Pinned processes and keyboard navigation in 0.33

Pinning uses the existing snapshots and adds no worker, timer, process handle or disk storage. With no pins the sampler skips the membership check. The List view keeps pinned rows together after applying the normal sort. The sidebar updates its count on pin, unpin and exit.

Run `./tools/workspace.ps1 -Exe ./dist/Pulse.exe -Capture` to check pinning a disposable process, clearing search, unpinning, restoring the selection after inspection and finding the exited process in Recent exits. The navigation test in 0.33 covered all 12 pages and checked that moving keyboard focus leaves the active page unchanged until Enter.

### Local comparison on 2026-12-21

| Measurement | 0.32 | 0.33 |
| --- | ---: | ---: |
| Median time to populated list | 93.2 ms | 90.9 ms |
| 95th percentile time to populated list | 114.6 ms | 139.1 ms |
| Median launch through first filtered list | 112.7 ms | 112.1 ms |
| 95th percentile launch through first filtered list | 132.1 ms | 152.3 ms |
| Executable size | 858 KiB | 867.5 KiB |

Across 40 alternating warm launches per build, the median changed little and the slowest launches were less consistent. Neither build loaded any optional libraries checked by the startup probe. With no pins and 557–567 processes, two paired 20-second Auto runs averaged 4.30 ms of CPU time per second and 4.38 MiB private memory for 0.33, compared with 3.90 ms/s and 4.49 MiB for 0.32. The CPU result changed direction between rounds.

The Rust suite passed 118 tests with 11 optional tests ignored. Windows denied TCP connections to IPv6 loopback on this host. The test verified both connected endpoints on IPv4 and checked IPv6 listening and UDP sockets. The network UI test passed using a separate IPv4 fixture. Both resize runs passed all 1,120 control comparisons per run.
