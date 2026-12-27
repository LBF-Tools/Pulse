# Pulse 0.41.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Table redraws in 0.41

Pulse checks which cells Windows needs before drawing a row. A rectangular update uses the clipping bounds directly. For scattered updates Pulse checks the individual cells inside those bounds, including columns that have moved or scrolled partly out of view. Row backgrounds, selection stripes and heat tints now use the same Windows drawing queue as the text. Recent exits also skips formatting and drawing clipped cells. Sampling intervals, search rules and history limits are unchanged.

### Local comparison on 2026-12-21

Repeating the 0.40 versus 0.39 comparison with 476–477 processes gave nearly equal CPU times. In two 15-second rounds at one-second refresh, 0.40 used 13.53 and 10.41 ms/s versus 13.51 and 10.40 ms/s for 0.39. The earlier gap did not reproduce here. A separate collector test on 0.40 with 477 processes spent 6.04 ms of CPU time per Windows query and 0.008 ms parsing reused rows. These measurements do not establish the cause of the earlier difference.

The table reports millions of UI thread cycles per operation. The repaint test used the median of four round medians with 65 frames each. Search used three rounds of 12 samples and included every prefix and clearing the field. Both tests alternated launch order.

| Operation | 0.40 | 0.41 | Reduction |
| --- | ---: | ---: | ---: |
| Scattered cells | 1.266 | 1.116 | 12% |
| Four numeric columns | 1.851 | 1.483 | 20% |
| Full table body | 3.829 | 3.485 | 9% |
| Search for `pulse.exe` and clear | 35.92 | 34.88 | 3% |
| Search for `12345` and clear | 37.47 | 36.55 | 2% |

At fixed one-second refresh with 458–460 rows, the UI used fewer cycles in both 25-second rounds. The mean fell from 4.20 to 3.65 million cycles/s. Worker cycles were similar at 18.84 and 18.94 million/s. Total CPU changed direction between rounds. Pulse 0.41 used 6.87 and 5.00 ms/s versus 5.62 and 8.74 ms/s for 0.40. The average for 0.41 remains above the 5 ms/s goal at this rate.

With Auto refresh and 459–463 rows, both builds stayed below the 5 ms/s goal in two 30-second rounds. Mean CPU time was 2.08 ms/s for 0.41 versus 1.82 ms/s for 0.40, a difference of one 15.6 ms CPU accounting tick across the two rounds. Mean private memory was 4.08 MiB versus 4.23 MiB. Auto responds to desktop activity. The coarse CPU timer can report zero user time even when the thread cycle counters show work.

Warm launch results varied between runs. Times are medians in milliseconds. Each pair alternated builds. The first search measures the interval from a populated list to the response after typing `p`, excluding desktop presentation.

| Launches per build | Populated list 0.40 | Populated list 0.41 | First search 0.40 | First search 0.41 |
| --- | ---: | ---: | ---: | ---: |
| 35 | 73.1 | 74.5 | 14.2 | 17.2 |
| 70 | 82.3 | 87.7 | 16.3 | 14.9 |

The median list appeared later in both runs. In the 70-launch test, the 95th percentile for the populated list rose from 136.9 to 148.6 ms. The 95th percentile from launch through the first search was close at 160.0 and 160.9 ms. The search interval alone changed direction between tests.

The portable executable grew from 926 to 927 KiB. Both builds loaded 32 modules and none of the optional libraries checked. Run the comparisons from Windows PowerShell with a saved copy of the previous release.

```powershell
$previous = '.\artifacts\v0.40.0\Pulse.exe'
.\tools\paint.ps1 -Baseline $previous -Frames 65 -Rounds 4
.\tools\search.ps1 -Baseline $previous -Samples 12 -Rounds 3
.\tools\startup.ps1 -Baseline $previous -Runs 35 -Search -Modules
.\tools\startup.ps1 -Baseline $previous -Runs 70 -Search -Modules
.\tools\profile.ps1 -Baseline $previous -Seconds 25
.\tools\profile.ps1 -Baseline $previous -Adaptive -Seconds 30
```

Formatting and Clippy passed. The Rust suite passed 138 tests with 11 ignored. Tests cover clipping at cell boundaries, disjoint updates, reordered columns, a partially scrolled name, the empty right margin and 120 text and background pixel comparisons across four display scales. All 1,120 immediate resize checks matched. The Windows tests passed for live repainting, light and dark themes, selection, reordering, growth filters, column changes and Recent exits.
