# Pulse 0.31.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Navigation and thread inspection in 0.31

The sidebar uses native Windows buttons with text labels and [Segoe Fluent Icons](https://learn.microsoft.com/en-us/windows/apps/design/style/segoe-fluent-icons-font). In 0.31, windows narrower than 932 device-independent pixels moved the destinations into a menu beside **Processes**. The sidebar, table and inspector share the same window and process sampler.

The thread inspector checks the process ID and creation time, enumerates threads and validates each thread's owning PID. It uses [GetThreadWaitChain](https://learn.microsoft.com/en-us/windows/win32/api/wct/nf-wct-getthreadwaitchain) on a dedicated worker created on demand. Pulse does not enable debug privileges. It ignores late results after leaving the view and uses thread IDs together with creation times to preserve selection when refreshing. The main process list does no thread inspection at startup or on a timer.

### Local verification on 2026-12-21

| Measurement | 0.30 | 0.31 |
| --- | ---: | ---: |
| Median time to populated list | 75.9 ms | 91.7 ms |
| 95th percentile time to populated list | 100.8 ms | 163.5 ms |
| Median launch through first search | 97.6 ms | 111.3 ms |
| 95th percentile launch through first search | 128.6 ms | 190.6 ms |
| Mean CPU time per second in Auto | 3.64 ms | 3.39 ms |
| Mean private memory in Auto | 4.56 MiB | 4.43 MiB |
| Executable size | 811 KiB | 853 KiB |

Each build ran 50 alternating warm launches. The populated list took 15.8 ms longer at the median and 62.7 ms longer at the 95th percentile in this comparison. Both builds loaded 33 modules, with none of the five optional DLLs checked by the startup probe. Across 12 separate instrumented launches, creating the new navigation and inspector controls alone took about 4 ms at the median. That measurement excludes drawing and cannot explain the entire change.

The two paired 30-second Auto runs had 545–547 processes. Version 0.31 used 4.17 and 2.60 ms/s of CPU time. Version 0.30 used 4.68 and 2.60 ms/s. The launch order was reversed in the second round. Both means were below the 5 ms/s goal on this desktop. The difference is small and varies with the workload.

Run `./tools/workspace.ps1 -Exe ./dist/Pulse.exe -Capture` in Windows PowerShell to check the sidebar, compact navigation, filters and wait inspector. The fixture creates a worker waiting for a mutex. The captured chain identified the mutex and owning thread and disappeared after release. The separate responsiveness test detected the stalled window in about six seconds, identified its window thread and checked recovery. Omit `-Capture` to skip screenshots containing local process information.

The 0.31 checks passed 114 Rust tests, formatting and Clippy. Eleven optional tests were skipped. The resize harness compared 2,240 live control images across both themes, with and without a settling delay. It also checked sidebar visibility and table overlap. One smoke run timed out waiting for a private memory repaint. The complete rerun passed, including live private memory changes. The cause of the timeout was not isolated.
