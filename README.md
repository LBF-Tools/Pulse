# Pulse 0.36.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Run new task in 0.36

The native dialog opens on demand. Pulse uses the existing action worker and passes a full application path and a separate argument line to [CreateProcessW](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessw). It reads the creation time from the returned process handle, closes both handles and requests a fresh process sample. Automatic selection waits up to two seconds for the PID and creation time to match. It leaves the previous selection alone if the instance cannot be verified.

Run `./tools/launch.ps1 -Exe ./dist/Pulse.exe -Capture` to test the dialog with a temporary executable. It records only its own arguments and working directory in the test folder. The test checks error recovery, cancel, browsing, quoted paths, Unicode, keyboard submission, process selection and staying on Services with automatic selection disabled.

### Local comparison on 2026-12-21

| Measurement | 0.35 | 0.36 |
| --- | ---: | ---: |
| Median time to populated list | 106.0 ms | 102.5 ms |
| 95th percentile time to populated list | 297.3 ms | 228.8 ms |
| Median launch through first search | 124.6 ms | 122.9 ms |
| 95th percentile launch through first search | 359.4 ms | 241.3 ms |
| Executable size | 894.5 KiB | 914 KiB |

The startup probe alternated 50 warm launches per build. Both builds had individual launches over one second. Timings stop when the controls respond and exclude desktop composition. Both builds loaded 33 modules and none of the optional libraries checked by the probe.

With 546–601 processes, four paired 20-second Auto runs averaged about 4.65 MiB private memory and 5.47 ms of CPU time per second for 0.36. The 0.35 averages were 4.46 MiB and 5.66 ms/s. CPU use changed direction between rounds. The launcher adds no polling to the ordinary process list.

The Rust suite passed 125 tests with 11 ignored. The launcher test passed twice after the test was updated to identify the native file picker independently of the launcher. Sidebar keyboard focus timed out on the first attempt and passed on rerun across all 13 pages. Both resize runs matched all 1,120 control images each. The process, window and live repaint smoke tests passed.
