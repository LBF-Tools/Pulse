# Pulse 0.25.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## GPU monitoring and CPU scheduling in 0.25

The GPU page uses the existing action worker. It [enumerates adapters](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/d3dkmthk/nf-d3dkmthk-d3dkmtenumadapters2), skips software devices and closes enumeration handles. Once per second it reads the selected adapter's engine running times and segment residency. Its headline follows [Microsoft’s busiest-engine approach](https://devblogs.microsoft.com/directx/gpus-in-the-task-manager/). [D3DKMTQueryStatistics](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/d3dkmthk/nf-d3dkmthk-d3dkmtquerystatistics) has limited public documentation. Driver support and individual readings can vary. [System Informer’s GPU monitor](https://github.com/winsiderss/systeminformer/blob/master/plugins/ExtendedTools/gpumon.c) was a useful implementation reference.

The chart retains at most 64 readings spanning up to one minute. Closing the page drops that history. Pausing, minimizing or locking stops further requests. The first reading after resuming establishes a new baseline. The process list does no GPU sampling on its own.

The scheduling page uses [SetPriorityClass](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setpriorityclass) and [SetProcessAffinityMask](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-setprocessaffinitymask). These are separate Windows operations. A failure between them can leave a partial change. If Pulse cannot confirm the result, press **F5** to reload it. Pulse requests write access only after **Apply**.

Each new native process buffer counts record headers once and reserves 16 spare rows. Reused buffers grow by 128 rows when full and shrink when more than 512 slots go unused. A regression test covers growth from 640 to 641 processes and a subsequent drop to one process.

Run `./tools/performance.ps1 -Exe ./dist/Pulse.exe -Capture -Seconds 20` to test both panels. The script changes priority and affinity only on its own disposable fixture and closes the fixture afterward. Run `cargo test --locked gpu::tests::live_adapters -- --ignored --nocapture` to inspect the local adapters and counter timings.

### Local verification on 2026-12-20

Pulse 0.24 and 0.25 ran 50 warm launches each in alternating order. Times include the first populated process list, and the search measurement includes launch time. Both new panels were closed.

| Measurement | 0.24 | 0.25 |
| --- | ---: | ---: |
| Median time to populated list | 101.8 ms | 98.3 ms |
| 95th percentile time to populated list | 182.3 ms | 190.4 ms |
| Median launch through first search | 122.2 ms | 116.6 ms |
| 95th percentile launch through first search | 198.3 ms | 217.7 ms |
| Executable size | 674 KiB | 707.5 KiB |

Median startup was 3.5 ms faster and the 95th percentile was 8.1 ms slower. Both measures vary with other activity on this PC. Use the paired 0.24 figures here when comparing these builds.

In two paired 20-second foreground Auto runs with 556–565 processes, 0.25 used 9.37 and 3.12 ms of CPU time per second. The matching 0.24 values were 8.58 and 2.34 ms/s. Mean private memory was 4.84 MiB in 0.25 and 4.82 MiB in 0.24. At this process count the new allocation policy had little effect on total private memory.

Two longer foreground Auto comparisons ran for 45 seconds each, reversing launch order with 534–546 processes. Both versions averaged about **2.6 ms of CPU time per second**, below the 5 ms/s goal. Pulse 0.25 used 2.78 and 2.43 ms/s, and 0.24 used 2.43 and 2.78 ms/s. Private memory averaged 4.71 MiB for 0.25 and 4.68 MiB for 0.24. Greater desktop activity can keep Auto at its one-second interval and raise CPU usage, as seen in the shorter runs.

The GPU panel displayed 13 engines on an Intel UHD Graphics 770. A software adapter was excluded. With the panel open for 20 seconds the full app used 4.68 ms of CPU time per second and 4.80 MiB of private memory. The test covered one hardware GPU and one processor group.

The release passed 90 Rust tests, formatting and Clippy. Seven optional tests and fixtures were skipped by the standard suite. The live GPU probe ran separately. The packaged app passed the CPU scheduling and GPU scenarios, both themes, all 1,904 immediate and settled resize comparisons, process-list repaint checks, tree navigation, Services, Startup apps, column selection and Network. The resize harness now positions its test window away from the mouse pointer so a moving button's hover highlight does not contaminate the comparison.

[GPU monitor](artifacts/pulse.gpu.png) · [CPU scheduling review at minimum size](artifacts/pulse.scheduling.small.png)
