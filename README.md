# Pulse 0.21.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## File users and Auto refresh in 0.21

The file lookup takes inspiration from [Argus](https://github.com/Ray-lea/Argus). It uses the existing background worker. The release executable delay-loads the common file dialog and Restart Manager libraries. Each check starts a separate [Restart Manager session](https://learn.microsoft.com/en-us/windows/win32/rstmgr/using-restart-manager-with-a-primary-installer), registers one file, reads the affected applications and ends the session. A result from a previous request cannot replace a newer lookup or reopen a dismissed view.

Run `./tools/files.ps1 -Exe ./dist/Pulse.exe -Capture` to test an exclusively held file with spaces and Unicode in the path. This exercises direct launch, Tree navigation, the native file picker, minimum sizing, theme switching, release, refresh and selection restoration. The second test opens one file in six test processes to exercise the growing result buffer and pagination.

### Local verification on 2026-12-20

The startup comparison used 50 alternating warm launches per build. Auto ran twice for 20 seconds with both builds open and launch order reversed. Both builds used foreground Auto with 608–623 processes. The fixed one-second comparison used two 15-second rounds with 618–623 processes. No file lookup was active during these measurements.

| Measurement | 0.20 | 0.21 |
| --- | ---: | ---: |
| Median time to populated list | 79.1 ms | 79.6 ms |
| 95th percentile time to populated list | 133.2 ms | 185.4 ms |
| Median launch through first search | 97.4 ms | 97.4 ms |
| Mean CPU time per second in Auto | 8.58 ms | 8.59 ms |
| Mean private memory in Auto | 4.10 MiB | 4.32 MiB |
| Mean CPU time per second at fixed 1 s | 20.79 ms | 21.34 ms |
| Mean private memory at fixed 1 s | 4.42 MiB | 4.57 MiB |
| Executable size | 555.5 KiB | 588 KiB |

The CPU difference between the two Auto runs changed direction. Both averages exceeded the 5 ms/s target. The final build had a similar median and a higher 95th percentile. A separate 50-launch run before the last file-label fix also showed a higher 95th percentile (117.9 vs 97.8 ms), with medians of 66.6 and 67.4 ms respectively. The cause of the slower tail remains unverified.

A deterministic simulation of steady 70% CPU with no input or memory pressure triggered 21 full scans in 61 probes, including the initial baseline. The 0.20 policy would scan on all 61. Replaying a variable workload recorded on this desktop produced 75 scans from 91 probes in both versions. User interaction and changes in load still take priority. Run `cargo test --locked --offline replay_load -- --ignored --nocapture` with a trace from `./tools/record-load.ps1` to compare policies on the same input.

All 68 regular tests passed, including a real exclusive-file check and a Windows shell drop test with Unicode and multiple paths. The packaged app passed the native picker, six shared owners, paging, refresh, Tree jump and return checks. When an application has a blank file description, Pulse substitutes a label based on the Windows application type. The CPU and memory measurements preceded this final display adjustment.

The Windows regression checks covered the main list, Tree, Apps, CPU history, Recent exits, process Watch, System monitor and logical processors. All 952 immediate and 952 delayed control image comparisons matched during resizing.
