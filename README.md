# Pulse 0.43.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Manual refresh in 0.43

Choose **Manual · F5** in the refresh selector to hold the current table. The status bar shows the last sample time. Press **F5** or choose **… → Refresh now** for a single update. The amber pause icon stays in the selector until you change the rate. A sample already in progress when you choose Manual cannot replace the held rows.

The collector waits for a command without a timer. It retains the preceding counters so consecutive manual refreshes can produce CPU and I/O rates. The UI still handles input, checks action freshness, ages recent exits and finishes pending work such as icon loading. It updates stale controls once instead of repainting a held table every second.

### Local verification on 2026-12-22

The Windows fixture started a new process after switching to Manual. That process first appeared on F5. The test checked [actions after seven seconds](artifacts/pulse.manual.png), [refresh after a long gap](artifacts/pulse.manual.fresh.png), CPU availability on the next F5, removal of an exited process via the menu, navigation, minimize and restore, and the return to live sampling. With one filtered row during the 15-second idle check, workers measured 0.00 million cycles/s at the profiler's precision. Total CPU time was 1.04 ms/s, one Windows accounting tick over the run.

Two separate 20-second Auto comparisons with 564–578 processes averaged 7.42 ms/s for 0.43 versus 8.19 ms/s for 0.42. Both exceeded the 5 ms/s target on that workload. Average private memory was about 4.2 MiB for both. In 40 alternating warm launches per build, the median populated list took 115.9 ms versus 117.6 ms. The median time from list ready to first search was 13.1 ms versus 15.1 ms, while its 95th percentile rose to 28.9 ms from 22.3 ms. The portable executable is 930.5 KiB.

In two 15-second comparisons on the packaged 0.43 executable, both windows showed an unfiltered list with 544–558 rows. Launch order reversed in the second round. Manual recorded 0.00 million worker cycles/s in both rounds and 0.27 and 0.34 million UI cycles/s. Auto recorded 10.67 and 7.26 million worker cycles/s and 3.03 and 1.98 million UI cycles/s. The CPU time counter reported zero for both modes in both rounds despite the measured cycles. These short tests cannot quantify the percentage of CPU time saved.

Formatting and Clippy passed. The Rust suite passed 140 tests with 12 ignored. All 13 main pages and all 1,120 immediate resize checks passed. The packaged smoke test passed, including themes, repainting, selection and search. Earlier runs had intermittent failures during a theme change, waiting for a test process family and reopening Recent exits. The theme failure did not reproduce. The hierarchy fixture now uses one-second refresh so background Auto cannot consume the entire five-second timeout. The Recent exits test waits for the destination page before filtering. The updated exit test, memory growth, CPU history and App history checks passed.

```powershell
.\tools\manual.ps1 -Exe .\dist\Pulse.exe -Seconds 15 -Capture
.\tools\profile.ps1 -Exe .\dist\Pulse.exe -CompareManual -Seconds 15
.\tools\profile.ps1 -Baseline .\artifacts\v0.42.0\Pulse.exe -Adaptive -Seconds 20
.\tools\startup.ps1 -Baseline .\artifacts\v0.42.0\Pulse.exe -Runs 40 -Inspect -Modules
```
