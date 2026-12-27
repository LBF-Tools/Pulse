# Pulse 0.14.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Table rendering in 0.14

Pulse now compares the displayed values at each visible position even when two processes swap places. A new process identity still updates the icon and name, and changes to the PID, rounded readings and bar lengths repaint the affected columns. Adjacent changes share a repaint rectangle when their on-screen column edges touch. Moving the selection refreshes the entire old and new row, including the space at the right edge when the list has no scrollbar.

Numeric cells use measured, clipped text output when the value fits. Narrow columns keep the existing ellipsis behavior. Names, controls and menus retain Windows text layout for letter spacing and complex scripts. The in-memory pixel test compares 10 readings across three font settings and four display scales with the previous renderer.

Run `./tools/paint.ps1 -Exe ./dist/Pulse.exe -Baseline ./artifacts/v0.13.0/Pulse.exe -Frames 65 -Rounds 4` from a workspace with the earlier executable. Omit `-Baseline` for a single build. Each round opens each build in turn and reverses launch order for the next round. The test repaints scattered regions in the four reading columns, then the four columns together, then the whole table body. It reports median UI thread cycles per repaint and excludes three warm-up frames per pattern. The data is live and the requested regions repeat. This isolates drawing more closely than the full application profile.

### Local verification on 2026-12-17

The table gives the median of four round medians, each based on 65 repaints per pattern. Units are millions of UI thread cycles per repaint.

| Repaint pattern | 0.13 | 0.14 | Reduction |
| --- | ---: | ---: | ---: |
| Scattered regions | 2.522 | 1.306 | 48% |
| Four reading columns | 4.138 | 1.766 | 57% |
| Full table body | 7.512 | 3.973 | 47% |

In two separate 17-second comparisons, both builds ran together with one-second refresh and launch order reversed in the second run. With 567–569 rows, UI thread cycles averaged 6.70 million/s in 0.13 and 6.16 million/s in 0.14. Total CPU time averaged 9.64 ms/s and 6.89 ms/s respectively. These short measurements are sensitive to changing desktop activity and the coarse Windows CPU timer. The process query still dominates, and one-second refresh remains above the 5 ms/s goal.

The portable executable is 465 KiB. All 39 regular tests passed, including 120 pixel comparisons at 100%, 125%, 150% and 200% scale. The Windows smoke test verified that live selection changes and reordered rows matched a full redraw. A resize run timed out opening Details. The repeat runs matched 840 of 840 control images immediately and another 840 after 95 ms.
