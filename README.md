# Pulse 0.34.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Window search in 0.34

The Windows page shares the existing action worker and timer. It requests titles only while the page is open and slows the hidden process list to a five-second interval. Leaving the page invalidates outstanding replies. No new service, permanent thread or external library is required.

Run `./tools/windows.ps1 -Exe ./dist/Pulse.exe -Capture -Seconds 20` to open two temporary documents in one process. The test filters by title, PID and executable, verifies both window actions, restores the minimized document, removes a closed window and checks the selected process's executable path in Tree. The captures use only the filtered test documents. The general navigation test skips screenshots of the unfiltered Windows page.

### Local comparison on 2026-12-21

| Measurement | 0.33 | 0.34 |
| --- | ---: | ---: |
| Median time to populated list | 84.5 ms | 83.9 ms |
| 95th percentile time to populated list | 124.5 ms | 117.0 ms |
| Median launch through first filtered list | 97.3 ms | 96.0 ms |
| 95th percentile launch through first filtered list | 141.4 ms | 153.6 ms |
| Executable size | 867.5 KiB | 889 KiB |

The startup probe alternated 40 warm launches per version on the same machine. The medians were close. The slower filtered launches took longer in 0.34. Both builds loaded 31 modules and none of the optional libraries checked by the probe. These timings end when the controls respond and exclude desktop composition.

With 603–612 processes, two paired 20-second Auto runs averaged 4.17 MiB private memory and 3.52 ms of CPU time per second for 0.34. The 0.33 averages were 4.31 MiB and 4.68 ms/s. CPU use was nearly identical in the first round and varied in the second. In a separate 20-second run on the Windows page with two filtered documents, Pulse used 4.23 MiB private memory and 3.90 ms/s.

The Rust suite passed 121 tests with 11 ignored. Navigation passed at expanded, collapsed and minimum width on all 13 pages. An initial rapid resize run caught Copy path, Open location and Inspect threads switching to their disabled colors. The saved images showed intact icons and labels. Both immediate and 95 ms resize checks subsequently matched all 1,120 reference images per run.
