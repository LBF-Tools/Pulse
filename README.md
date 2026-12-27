# Pulse 0.5.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Performance changes in 0.5

Pulse repaints only changed cells on the visible page, including changes in bar length. Reordering, selection and process replacement still trigger row updates. Routine samples skip the unchanged footer and search controls. The sampler reuses the previous row storage, verifies the process identity and name before retaining search text, and keeps CPU history only for processes with continuous readings. Frozen sort ranks are built on demand.

### Local comparison on 2026-12-16

Two paired 30-second runs on the same Windows x64 desktop used the default List view with a one-second refresh and 530–534 processes. Both versions ran concurrently. Launch order was reversed in the second run.

| Metric | 0.4, round 1 | 0.5, round 1 | 0.4, round 2 | 0.5, round 2 |
| --- | ---: | ---: | ---: | ---: |
| Total CPU time (ms/s) | 19.25 | 16.66 | 18.72 | 11.97 |
| UI thread (million cycles/s) | 31.62 | 15.01 | 23.33 | 10.92 |
| Other threads (million cycles/s) | 36.99 | 37.73 | 37.94 | 37.58 |
| Private memory (MiB) | 5.24 | 5.25 | 3.78 | 3.80 |

Across 50 alternating warm launches per version, the median time to query a populated list was 91.7 ms for 0.4 and 92.0 ms for 0.5. The 95th percentile rose from 137.1 to 145.7 ms. This measures control readiness and excludes presentation latency. The portable binary grew from 417 to 418.5 KiB.

In the separate 0.5 smoke test, List used 12.49 ms/s at one-second refresh and 4.17 ms/s at five-second refresh over 15 seconds each. It used 4.03 MiB of private memory at one-second refresh. No CPU time was measured during a three-second minimized check. Median synchronous filter time was 1.88 ms, with 95% of the 100 calls finishing within 3.29 ms.

Across these short runs, average CPU time fell by about 25% and UI thread cycles fell by 53%. The sampler still dominates. In a separate release microbenchmark with 530 rows, the Windows process query alone averaged 8.65 ms of CPU time. Repeatedly parsing one captured snapshot took 0.008 ms with reused rows and 0.062 ms with fresh allocations. Live process churn may reduce reuse.

The one-second mode still exceeds the 5 ms/s goal on this machine. Pulse retains the full query because the [lighter Windows process query](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntquerysysteminformation) omits CPU time, working set and thread count. The tests above are short local comparisons. They do not establish a ten-minute power or CPU budget.
