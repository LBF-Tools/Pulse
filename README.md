# Pulse 0.8.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Faster startup in 0.8

Startup traces of 0.7 showed the first scan often finished while Windows was creating controls. Pulse still showed the empty table before it handled the queued snapshot. Pulse now checks for that snapshot just before showing the window. A slow scan can finish later while the user types. The UI also skips duplicate theme and layout work, and creates the worker for paths and process actions on first use.

As icons load, Pulse redraws affected visible name cells. A failed lookup leaves its placeholder alone. If a fast scroll filled the request queue, visible rows that missed a request get another chance as slots open.

### Local comparison on 2026-12-16

The two portable builds alternated launch order on one Windows desktop for 50 warm launches each. System CPU usage averaged 37.2% over the comparison, including the benchmark itself. The desktop had 637 processes at the start and 674 at the end.

| Elapsed time from launch | 0.7 median | 0.8 median | 0.7 p95 | 0.8 p95 |
| --- | ---: | ---: | ---: | ---: |
| First nonempty list query | 138.3 ms | 121.2 ms | 221.1 ms | 193.5 ms |
| First search settled | 163.1 ms | 137.7 ms | 251.6 ms | 207.9 ms |

The median search time fell by 15.6%. One 0.8 search took 585.3 ms, above the slowest 0.7 result of 339.0 ms. The load varied during the run. This comparison measures response through Windows controls and leaves cold launch, physical presentation and repeatability under controlled load unverified. The portable executable is 424.5 KiB.

```powershell
.\tools\startup.ps1 -Exe .\dist\Pulse.exe -Baseline .\artifacts\v0.7.0\Pulse.exe -Runs 50 -Search -ShowSamples
```

Both live resize passes matched all 728 reference checks, one with no settling delay and one with 95 ms. The Windows smoke test passed in both themes, including a live working-set repaint, switching views, opening Details, minimizing and restoring. In this short smoke test, List used 15.62 ms of CPU time per second at one-second refresh and 1.95 ms/s at five-second refresh. Private memory ranged from 4.61 to 4.68 MiB while visible. These eight-second List samples leave sustained CPU use at the default Auto setting unmeasured. The one-second result exceeds the 5 ms/s goal.
