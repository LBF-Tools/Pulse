# Pulse 0.26.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Process GPU activity, suspension and executable details in 0.26

The process GPU page reuses the adapter view and its worker. It requests per-process engine time and committed bytes by segment for one selected process. The implementation uses [Windows graphics statistics](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/d3dkmthk/nf-d3dkmthk-d3dkmtquerystatistics) with [System Informer’s GPU queries](https://github.com/winsiderss/systeminformer/blob/master/plugins/ExtendedTools/gpumon.c) as a reference. There is no GPU scan across the process list.

File information uses [version resource translations](https://learn.microsoft.com/en-us/windows/win32/api/winver/nf-winver-verqueryvaluew) and [IsWow64Process2](https://learn.microsoft.com/en-us/windows/win32/api/wow64apiset/nf-wow64apiset-iswow64process2) on demand. Pulse skips version resources larger than 4 MiB. The normal list refresh does not open executable files to obtain this metadata.

Suspension uses a [Windows process state change object](https://windows-internals.com/thread-and-process-state-change/). Pulse resolves the [native functions](https://github.com/winsiderss/systeminformer/blob/master/phnt/include/ntpsapi.h) only when requested. Closing the state handle releases its suspension. Pulse disables this operation on systems where the native functions are unavailable.

Run `./tools/activity.ps1 -Exe ./dist/Pulse.exe -Capture -Seconds 15` to exercise these features on a disposable process. The fixture creates a Direct3D device when available and copies between two 4 MiB buffers for a few seconds. The profiler measures Pulse before that work starts. The test checks cancellation, verifies that the fixture stops answering a pipe while suspended and checks its response after each release. The test targets only its own fixture and Pulse instances.

### Local verification on 2026-12-20

Pulse 0.25 and 0.26 ran 50 warm launches each in alternating order. The new views stayed closed. CPU and memory figures below come from two paired 30-second foreground Auto runs with 514–532 processes. The second round reversed the launch order.

| Measurement | 0.25 | 0.26 |
| --- | ---: | ---: |
| Median time to populated list | 82.9 ms | 85.8 ms |
| 95th percentile time to populated list | 186.2 ms | 124.5 ms |
| Median launch through first search | 106.5 ms | 109.1 ms |
| 95th percentile launch through first search | 209.5 ms | 153.5 ms |
| Mean CPU time per second in Auto | 9.89 ms | 6.77 ms |
| Mean private memory in Auto | 4.73 MiB | 4.74 MiB |
| Executable size | 707.5 KiB | 727 KiB |

The median populated list took 2.9 ms longer in 0.26. The 95th percentile improved by 61.7 ms. Both builds had occasional long launches. The Auto tests yielded 7.81 and 5.73 ms/s in 0.26 and 6.76 and 13.01 ms/s in 0.25. Both builds exceeded the 5 ms/s goal in these runs.

Two additional paired 45-second Auto runs with 494–496 processes yielded 2.78 and 3.47 ms/s for 0.26, averaging about 3.1 ms/s, and 3.82 and 2.78 ms/s for 0.25, averaging 3.3 ms/s. Mean private memory was about 4.67 MiB and 4.64 MiB respectively. The 45-second runs met the CPU goal. Auto responds to system activity, so neither result is a fixed cost or a guarantee.

With the process GPU page open on an idle Direct3D fixture, the whole application used 3.12 ms of CPU time per second and 4.74 MiB of private memory over 15 seconds. The hidden table was filtered to the fixture. The Intel UHD Graphics 770 reported 0% load and 3 MiB of shared commitments at idle. Copying between two buffers raised the reading to 7.6% and 11 MiB in the captured run. This machine had one hardware GPU.

The release passed 92 Rust tests with seven optional tests and fixtures skipped, Clippy and formatting. The packaged app passed the process GPU and metadata checks, suspend cancellation, resume from a row, resume while filtered and automatic release on both normal and forced exit. The fixture answered a pipe request after each release. The other checks covered the main window, both themes, 1,904 live resize comparisons, CPU scheduling, adapter monitoring, Services, Startup apps, columns and Network.

[Process GPU activity](artifacts/pulse.activity.png) · [File information at minimum size](artifacts/pulse.fileinfo.small.png) · [Suspended process](artifacts/pulse.suspended.png)
