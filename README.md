# Pulse 0.38.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Search and match navigation in 0.38

When typing leaves the selection and empty state unchanged, Pulse updates the list and the result count. The top of the window uses a buffer sized to the area being painted. CPU and memory graphs, sidebar branding and the footer stay untouched when the change is confined to the heading. Full redraws still handle layout changes. Tree and Apps remember which visible rows matched during filtering, so F3 can skip context rows without running the search again.

To check the rendering, run `./tools/smoke.ps1 -CheckPaint`. It compares the live heading and footer against full redraws after name, PID, empty, invalid and pinned searches. The hierarchy fixture checks that F3 skips the Apps heading, wraps and preserves the query. `./tools/age.ps1` checks that navigating to an exited process keeps its actions unavailable.

### Local comparison on 2026-12-21

`./tools/search.ps1` counted UI thread cycles while entering each prefix of a query and clearing it. Two rounds ran in opposite order with ten samples per build per round. Each value below is a round median in millions of cycles. Lower values mean less UI work.

| Query | 0.37 | 0.38 |
| --- | ---: | ---: |
| `pulse.exe` | 78.60 / 83.15 | 79.30 / 59.37 |
| `12345` | 72.76 / 80.70 | 65.84 / 64.36 |

PID search used fewer cycles in both rounds. Name search was essentially flat in the first round and faster in the second. The executable grew from 916.5 to 917.5 KiB.

Two attempts at a longer comparison ended early, one with an access error and another waiting for the baseline window under memory pressure. A seven-launch check after that gave median first-search times of 16.1 ms for 0.37 and 21.1 ms for 0.38. Once available memory recovered, the following 25 warm launches per build completed from versioned folders with alternating launch order.

| Measurement | 0.37 | 0.38 |
| --- | ---: | ---: |
| Median time to populated list | 122.0 ms | 120.1 ms |
| Median launch through first search | 138.4 ms | 138.8 ms |
| 95th percentile launch through first search | 289.6 ms | 350.0 ms |
| Median first search after list ready | 15.0 ms | 19.9 ms |
| 95th percentile first search after list ready | 39.0 ms | 35.4 ms |

Median end-to-end time was nearly unchanged. The median after the list appeared was slower, while the 95th percentile for that part improved. Desktop load varied considerably. These measurements do not establish an overall speedup.

Formatting and Clippy passed. The Rust suite passed 131 tests with 11 ignored. The packaged build passed the age and exit checks, live search pixel comparisons, F3 navigation, theme and hierarchy tests and 1,120 immediate resize comparisons. The full UI smoke run passed on retry after timeouts waiting for fixture creation and reordering.
