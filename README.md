# Pulse 0.29.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Sessions, process arguments and catalog verification in 0.29

The Users page combines the existing process snapshot with [Windows session enumeration](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsenumeratesessionsw) and [session account information](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsquerysessioninformationw). It refreshes names about every five seconds while open. Resource totals follow the chosen process refresh interval. No additional process scan runs for each account.

The command-line worker verifies PID and creation time before requesting the current command line through [NtQueryInformationProcess](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntqueryinformationprocess). This native interface can change. Pulse bounds the returned text to the allocated buffer and ignores late replies after the view closes. The command line never enters the process history.

For files without embedded signatures, Pulse asks Windows to [find a matching catalog](https://learn.microsoft.com/en-us/windows/win32/api/mscat/nf-mscat-cryptcatadminenumcatalogfromhash) and verifies the [catalog member](https://learn.microsoft.com/en-us/windows/win32/api/wintrust/ns-wintrust-wintrust_catalog_info) with the same local trust policy and file handle. Catalog lookup errors are shown separately from absent signatures.

Run `./tools/users.ps1 -Exe ./dist/Pulse.exe -Capture` in Windows PowerShell to check session navigation and inspect a disposable process with quoted Unicode arguments. The Users captures include local account and process names. Omit `-Capture` to skip screenshots. Run `cargo test --locked signature:: -- --include-ignored --nocapture` to check a local embedded signature, a catalog-signed Windows binary and an unsigned test executable.

### Local verification on 2026-12-20

Pulse 0.28 and 0.29 each ran 50 warm launches in alternating order. Time to first search includes launch, entering **p**, filtering and paint. Both builds loaded 33 modules in the separate startup probe. None of the five optional DLLs monitored by the probe appeared in either default process list.

| Measurement | 0.28 | 0.29 |
| --- | ---: | ---: |
| Median time to populated list | 93.6 ms | 94.8 ms |
| 95th percentile time to populated list | 138.2 ms | 145.2 ms |
| Median launch through first search | 110.6 ms | 115.6 ms |
| 95th percentile launch through first search | 169.0 ms | 159.8 ms |
| Mean CPU time per second in Auto | 9.02 ms | 10.76 ms |
| Mean private memory in Auto | 4.36 MiB | 4.52 MiB |
| Executable size | 762 KiB | 786 KiB |

The new build was 1.2 ms slower at the median and 7.0 ms slower at the 95th percentile for the populated list. The 95th percentile time through the first search improved by 9.2 ms. The two versions were tested side by side on this desktop. Load changed between releases, so these numbers can differ from earlier comparisons.

Two paired 45-second Auto runs used the default List with 564–566 processes and reversed the launch order in the second round. The 0.29 CPU measurements were 9.37 and 12.15 ms/s, compared with 6.94 and 11.10 ms/s for 0.28. Both versions exceeded the 5 ms/s target on this workload. Auto reacts to changing desktop load. The new panels stayed closed throughout these runs.

A separate same-build comparison ran Auto alongside **Every 5 s** on 0.29 with 544 processes, reversing the launch order for a second 30-second round. Auto used 7.29 and 5.73 ms/s, averaging 6.51 ms/s. The fixed interval used 3.64 and 1.56 ms/s, averaging 2.60 ms/s. This reduced CPU time by about 60% on that workload. A five-second scan interval can miss brief spikes or short-lived processes. Repeat with `./tools/profile.ps1 -Exe ./dist/Pulse.exe -CompareEco -Seconds 30`.

Formatting, Clippy and 103 Rust tests passed. Ten optional tests or fixtures were skipped by the standard suite. Separate tests verified the embedded signature on ntdll.dll, the catalog signature on Windows PowerShell and the unsigned fixture. The release passed session drill-down, top-process navigation, quoted Unicode command inspection, automatic hiding on minimize, late reply handling, process repaint, GPU activity, suspension, recovery and 1,904 immediate and settled resize comparisons. The pointer position was unavailable during resize testing, so the harness used its default window location. Both themes passed a comparison of the live minimum-size file panel with an explicit redraw.

[Users](artifacts/pulse.users.png) · [Minimum size](artifacts/pulse.users.small.png) · [Command line](artifacts/pulse.command.png) · [Windows catalog verification](artifacts/pulse.signature.png)
