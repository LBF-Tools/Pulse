# Pulse 0.9.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Refresh work in 0.9

Pulse now compares the displayed numbers and bar widths directly, avoiding repeated string formatting for unchanged cells. It redraws just the two graphs and their labels when the process count, search count and footer are unchanged. The live paint test now compares each theme's graph pixels after an update against a full redraw.

Run `./tools/record-load.ps1 -Seconds 90` and then `cargo test --locked replay_load -- --ignored --nocapture` to compare Auto with and without early recovery using identical aggregate counters. Set `PULSE_LOAD_TRACE` to replay a different recording. The test counts full scans and checks that no gap grows past five seconds.

### Local measurements on 2026-12-16

On a desktop with 557 processes, the 0.8 collector benchmark used 7.92 ms of CPU time per Windows process query. A complete sample and sort took 8.33 ms. That query alone exceeds the 5 ms/s goal when run every second. Fixed refresh settings still run on their original schedules.

Two separate 90-second recordings gave different results. On the busier trace early recovery reduced full scans from 79 to 75 across 91 probes. On the earlier trace both policies took 33 scans. These are counts from replaying the same readings for both policies.

For the live comparison both builds ran together in foreground Auto mode. The profiler reversed launch order in the second round. The builds sampled at slightly different moments, so they could react to different spikes.

| 45-second run | 0.8 CPU (ms/s) | 0.9 CPU (ms/s) | 0.8 private memory | 0.9 private memory |
| --- | ---: | ---: | ---: | ---: |
| 0.9 opened first | 16.65 | 17.01 | 4.50 MiB | 4.34 MiB |
| 0.8 opened first | 21.85 | 12.50 | 4.39 MiB | 4.23 MiB |

The direction changed between runs. These results do not establish a repeatable CPU saving or meet the 5 ms/s target under load. A separate experiment that retained a graph bitmap between samples also showed no consistent improvement and was removed.

In a separate 30-second comparison within 0.9, Auto used 18.75 ms/s and fixed one-second refresh used 23.94 ms/s. Auto displayed the five-second interval on 14 of 30 checks. A test keystroke restored the one-second footer in 89 ms. This measures the footer change and excludes physical display latency.

The live graph checks passed in both themes, as did the working-set update and the rest of the smoke test. All 728 resize comparisons passed with no settling delay, then all 728 passed with a 95 ms delay. The portable executable is 427.5 KiB.
