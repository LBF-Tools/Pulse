# Pulse 0.32.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Shared navigation and process details in 0.32

The left sidebar uses 174 device-independent pixels when expanded and 56 when collapsed. Below 932 pixels of client width it switches to icons and leaves the full list of pages available through the menu. The active item stays highlighted. Performance, Disk and network and Logical processors share the main window and preserve maximization. Changing the sidebar width leaves the current page open.

Run `./tools/navigation.ps1 -Exe ./dist/Pulse.exe` in Windows PowerShell to check all 11 destinations. The test visits every page at three sizes, checks the active item and the absence of a Back button, then exercises keyboard focus, rapid switching, maximized charts and restoration of the process filter, selection and details. Add `-Capture` to save local screenshots in `artifacts`. They may contain process names, paths, services and user names.

The first process scan starts before Windows creates the main window. The UI collects any early result from the existing sample slot after attaching the window. Direct monitor launches still skip process enumeration.

### Local comparison on 2026-12-21

| Measurement | 0.31 | 0.32 |
| --- | ---: | ---: |
| Median time to populated list | 96.5 ms | 102.3 ms |
| 95th percentile time to populated list | 145.6 ms | 148.0 ms |
| Median launch through first filtered list | 111.3 ms | 114.6 ms |
| 95th percentile launch through first filtered list | 161.2 ms | 159.5 ms |
| Executable size | 853 KiB | 858 KiB |

Each build ran 40 alternating warm launches. The earlier scan did not produce a measurable launch speedup on this desktop. Both builds loaded 31 modules and none of the optional libraries checked by the probe. A separate experiment installing tooltips on first mouse movement produced inconsistent results. The packaged build sets them up immediately after the first window update.

In two paired 30-second Auto runs with 625–629 processes, 0.32 used 5.21 and 2.08 ms of CPU time per second and 4.39 and 4.18 MiB of private memory. The corresponding 0.31 results were 5.73 and 5.20 ms/s and 4.24 and 4.59 MiB. The launch order was reversed in the second round. These short measurements vary with desktop load.
