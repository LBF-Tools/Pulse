# Pulse 0.35.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Managing individual windows in 0.35

The old process action asked the first visible, unowned window to close. Pulse now lets you choose the document. The row menu offers **Switch to window**, **Show in tree** and **Close window**. The last action is unavailable for unresponsive windows, unverifiable owners and titles at the capture limit.

Pulse checks the selection when a menu or confirmation closes. The action worker checks the process, creation time, window handle, thread, title and responsiveness again before sending `WM_CLOSE`. A changed title cancels the request, even if the same window is still open. The worker waits up to 1.5 seconds for a response. A timeout does not guarantee that the application will ignore the request.

Run `./tools/windows.ps1 -Exe ./dist/Pulse.exe -Capture -Seconds 20` to test two windows on the same thread. The test verifies cancellation, a title change during confirmation, a successful close of one window, survival of its sibling, and the remaining window’s owner in Tree.

### Local comparison on 2026-12-21

| Warm launch measurement | 0.34 | 0.35 |
| --- | ---: | ---: |
| 40 launches, median to populated list | 138.5 ms | 129.1 ms |
| 40 launches, 95th percentile | 383.7 ms | 492.1 ms |
| 40 launches, median through first search | 168.7 ms | 164.2 ms |
| 40 launches, first search 95th percentile | 415.4 ms | 519.3 ms |
| 50 launches, median to populated list | 126.3 ms | 115.9 ms |
| 50 launches, 95th percentile | 419.1 ms | 252.4 ms |
| 50 launches, median through first search | 150.5 ms | 140.9 ms |
| 50 launches, first search 95th percentile | 452.2 ms | 267.7 ms |

Each round alternated the two executables with equal launch counts per version. Pulse 0.35 had lower medians in both rounds. The 95th percentile changed direction between runs, and individual launches exceeded a second for both versions. These measurements reflect control readiness on this machine and exclude presentation time. Neither version loaded any of the optional libraries checked by the probe.

In four paired 20-second Auto runs with 585–602 processes, 0.35 averaged 4.53 MiB private memory and 8.59 ms of CPU time per second. The 0.34 averages were 4.66 MiB and 8.00 ms/s. CPU use varied between rounds, with 0.35 higher twice, lower once and tied once.

The portable executable grew from 889 to 894.5 KiB. No new dependencies, timers or persistent background tasks were added. The Windows page reads CPU and working set from the existing process snapshot. With two filtered documents during a 20-second check, it used 4.58 MiB private memory and 3.90 ms of CPU time per second.

The Rust suite passed 122 tests with 11 ignored. The two-document test passed with both mouse and keyboard menus, including its confirmation text and default Cancel button. All 13 main pages passed navigation checks. Both immediate and delayed resize runs matched all 1,120 control images each. The smoke test passed live repaint checks, theme switching and process navigation.
