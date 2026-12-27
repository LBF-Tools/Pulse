# Pulse 0.11.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Process actions in 0.11

The process menu checks the selected process instance again after the menu closes. Ending a process still requires confirmation. The new Details values are drawn from the existing snapshot, with no extra per-process calls. The file-location action uses [MSVC delay loading](https://learn.microsoft.com/en-us/cpp/build/reference/linker-support-for-delay-loaded-dlls?view=msvc-170) for its shell and COM imports. Refresh, search and sorting can run without invoking those APIs.

The smoke test opens menus by mouse and keyboard context requests, changes the selection while a menu is open, checks protection of Pulse itself and verifies that group headers offer no process actions. With `-CheckPaint` it checks the live buttons and changes a test process's memory allocation to verify updates in both the table and Details.

Run `./tools/location.ps1 -Exe ./dist/Pulse.exe` to test the [File Explorer selection API](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shopenfolderandselectitems). This opens Explorer for a temporary test copy with spaces and a comma in its filename. The script verifies the selected file, closes that test window and removes the temporary copy.

### Local comparison on 2026-12-16

The portable executable grew from 428 KiB to 440.5 KiB. In 30 alternating warm launches per build on this desktop, the new version took slightly longer to respond. The times include Windows control queries and polling. They exclude physical display latency.

| Time from launch | 0.10 median | 0.11 median | 0.10 p95 | 0.11 p95 |
| --- | ---: | ---: | ---: | ---: |
| First nonempty list query | 82.0 ms | 86.9 ms | 118.0 ms | 127.7 ms |
| First search settled | 97.7 ms | 103.0 ms | 132.5 ms | 147.0 ms |

All 36 regular tests passed. The Explorer check selected the exact file. Both live resize runs matched all 784 comparisons, with zero and 95 ms settling delays. In a short smoke test the visible app used 4.59 MiB of private memory. List at one-second refresh used 9.36 ms of CPU time per second over five seconds, above the 5 ms/s target. The tests checked the copy commands' availability without overwriting the desktop clipboard.
