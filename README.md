# Pulse 0.24.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Services and Startup apps in 0.24

Both views use the existing action worker. The process list does no service or startup enumeration until a page requests it. Services uses [EnumServicesStatusExW](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-enumservicesstatusexw) in bounded pages. The routine scan requests enumeration permission only. Navigation uses [QueryServiceStatusEx](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-queryservicestatusex) and compares the host PID and creation time across two process snapshots, including one started after the service check. This works even when Windows denies opening a process handle for the host. A service that is starting, stopping or stopped has no navigable PID.

Startup apps uses [RegEnumValueW](https://learn.microsoft.com/en-us/windows/win32/api/winreg/nf-winreg-regenumvaluew) and [SHGetKnownFolderPath](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shgetknownfolderpath). Pulse reads the inventory on demand. Only the Windows Settings action opens the fixed [Startup apps URI](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings). Show in folder selects the enumerated file in Explorer without launching it.

Unchanged service snapshots skip repainting. While a full-page panel hides the process table, Pulse defers sorting, filtering and tree construction until the table is needed again. The sampler still updates history, exit tracking and process identities. A frozen table continues tracking the order in which new processes arrive.

Run `./tools/catalog.ps1 -Exe ./dist/Pulse.exe -Capture -Seconds 15` to exercise live service enumeration, search, pause, minimum size, themes, minimize and restore, Startup apps, late replies, selection restoration and both directions of process navigation. The test filters Startup apps to SecurityHealth before capturing the image. It checks the Settings menu entry without launching Settings or changing sign-in behavior. Service names, PIDs and matching startup values can appear in screenshots.

### Local verification on 2026-12-20

Both portable builds ran 50 warm launches in alternating order. Two paired 20-second foreground Auto runs reversed launch order and observed 559–562 processes. Both new pages stayed closed during the comparison.

| Measurement | 0.23 | 0.24 |
| --- | ---: | ---: |
| Median time to populated list | 68.5 ms | 72.2 ms |
| 95th percentile time to populated list | 145.4 ms | 113.6 ms |
| Median launch through first search | 84.9 ms | 88.8 ms |
| 95th percentile launch through first search | 160.4 ms | 135.4 ms |
| Mean CPU time per second in Auto | 3.90 ms | 4.69 ms |
| Mean private memory in Auto | 4.71 MiB | 4.70 MiB |
| Executable size | 631 KiB | 674 KiB |

The populated list took 3.7 ms longer at the median and 31.8 ms less at the 95th percentile. Auto used 3.12 and 6.25 ms of CPU time per second in 0.24, compared with 1.56 and 6.24 ms/s in 0.23. The 0.24 average was below the 5 ms/s goal, though the second round exceeded it. These short measurements vary with desktop activity and Windows CPU-time accounting.

The Services view opened with 313 services. The whole application averaged 3.12 ms of CPU time per second and 4.79 MiB private memory over 15 seconds with that view open. The profiler's row count refers to the single filtered process in the hidden table.

The release passed 83 Rust tests. Six benchmarks and fixtures were skipped. Clippy and formatting passed. The packaged app passed the Services and Startup apps scenarios, process and column checks, both themes, 1,904 live resize comparisons, Network, file lookup, CPU history and recent exits. The service navigation check used the Windows RPC service. No real service or startup settings were changed.
