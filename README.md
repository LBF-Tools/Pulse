# Pulse 0.28.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Responsiveness and signature checks in 0.28

In Apps and in live searches containing `is:hung`, the sampling worker asks Windows about each visible top-level window with [IsHungAppWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-ishungappwindow). Pulse skips ghost windows, checks the process creation time and rechecks window ownership before marking the row. The check sends no messages to the target. Other List and Tree searches skip window enumeration. The default sampling intervals are unchanged.

Opening **File information** runs [WinVerifyTrust](https://learn.microsoft.com/en-us/windows/win32/api/wintrust/nf-wintrust-winverifytrust) on the file worker with [cache-only retrieval](https://learn.microsoft.com/en-us/windows/win32/api/wintrust/ns-wintrust-wintrust_data). Only a zero return code shows **Verified**. The file handle denies writes and deletion while the check runs. Each refresh uses a new request identity so a late reply cannot replace newer information.

Pulse now requests [file drops through the window style](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles) when it creates the main window. The release delay-loads the disk counter, version resource, trust provider and certificate libraries. The ordinary table does no file verification.

Run `./tools/responsiveness.ps1 -Exe ./dist/Pulse.exe -Capture` in Windows PowerShell to test a disposable window with a blocked message loop. The check covers the filter preset, Apps, List and recovery. The optional screenshot of file information uses the script host by default. Pass `-InspectPid` to capture a different test process. Run `cargo test --locked verify_local_windows_binary -- --ignored --nocapture` to verify a local Microsoft-signed system file.

### Local verification on 2026-12-20

Pulse 0.27 and 0.28 each ran 50 warm launches in alternating order. The startup timer ends when the live list first reports rows. The search timer includes startup, typing the letter **p** and painting the filtered list.

| Measurement | 0.27 | 0.28 |
| --- | ---: | ---: |
| Median time to populated list | 76.9 ms | 73.1 ms |
| 95th percentile time to populated list | 107.8 ms | 100.9 ms |
| Median launch through first search | 97.6 ms | 93.3 ms |
| 95th percentile launch through first search | 128.5 ms | 115.5 ms |
| Mean CPU time per second in Auto | 2.60 ms | 3.30 ms |
| Mean private memory in Auto | 4.71 MiB | 4.49 MiB |
| Executable size | 753.5 KiB | 762 KiB |

Before the file-drop change, a separate 50-launch comparison showed a slower median in the development build (113.9 ms versus 104.7 ms). Desktop load varied between comparisons. In a separate check of the final builds, 0.28 loaded 31 modules in List and 0.27 loaded 36. Of the five optional libraries examined, 0.27 loaded PDH, Version and Shell32. None of the five appeared in the 0.28 list. To repeat the module check after timing, add `-Modules` to `tools/startup.ps1`.

The Auto measurements used two paired 45-second foreground runs with 556–558 processes in List. The second round reversed the launch order. Pulse 0.28 used 2.78 and 3.82 ms/s of CPU time. Pulse 0.27 used 2.08 and 3.12 ms/s. The new build used 0.70 ms/s more CPU time in this comparison and stayed below the 5 ms/s goal in both rounds. These figures exclude the extra work of monitoring windows in Apps and inspecting a file.

Formatting, Clippy and 99 Rust tests passed. Nine optional tests or fixtures were skipped by the standard suite. The separate signature check identified Microsoft Windows on ntdll.dll. The release showed Microsoft Corporation for PowerShell 7 and found no embedded signature on the unsigned test fixture. It detected a deliberately stalled window in about six seconds at one-second refresh and removed the warning after recovery.

All 1,904 immediate and settled resize comparisons passed. The packaged app also passed live repaint and navigation checks, GPU activity, suspension and release, disk and network monitoring, file lookup and the native file picker. The smoke test now selects the fixture by exact PID and waits for its standby threads before checking sort order.

[Not responding in Apps](artifacts/pulse.hung.png) · [Verified signer](artifacts/pulse.signature.png) · [File information at minimum size](artifacts/pulse.fileinfo.small.png)
