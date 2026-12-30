# Pulse development handoff

The current local development package is **0.78.0** for Windows 11 x64. Open the repository root containing `Cargo.toml`. On the development machine it is `C:\dev\github\LBF-Tools\Pulse`. Use a normal Windows desktop and a standard user account.

## Start here

- [README](README.md) covers controls, keyboard shortcuts, the build procedure, release notes, measurements and test limitations. See [0.78 table repainting](README.md#table-repainting-in-078), the [0.77 sampler change](README.md#starting-the-sampler-in-077) and [0.76 launch investigation](README.md#diagnosing-slow-launches-on-076).
- [Research and evaluation protocol](research.html) contains the original comparison with Windows Task Manager, Argus and other tools. Open it in a browser to read the test plan and sources.
- [Release records](RELEASES.md) lists the evidence for each version, including executable sizes and SHA-256 digests. Source snapshots begin at 0.44.0.
- [Quick start](tools/QuickStart.txt) and [validation instructions](tools/Checks.txt) travel with their respective Windows packages.

## Build and check

Finish each new version with its own local Git commit before starting the next version. Verify the source snapshot and package digests against the files being committed. Keep generated binaries and test logs under the ignored artifact directories.

Use stable Rust for `x86_64-pc-windows-msvc`, Visual Studio C++ Build Tools and the Windows SDK with `rc.exe`. Run these commands in PowerShell from the repository root.

```powershell
cargo fmt --check
cargo build --release --locked
cargo test --locked
cargo clippy --all-targets --all-features --locked -- -D warnings
.\target\release\Pulse.exe
```

For broader coverage, run the suites separately so each produces an identifiable log under `artifacts\acceptance`. Desktop checks open and manipulate disposable windows. Allow an uninterrupted interactive session. Use only test fixtures for destructive actions.

```powershell
.\tools\acceptance.ps1 -Suite Model
.\tools\acceptance.ps1 -Suite Desktop -Quick
.\tools\acceptance.ps1 -Suite Desktop
.\tools\acceptance.ps1 -Suite Endurance
.\tools\recovery.ps1 -SelfTest
```

The longer Churn suite is opt-in. On a dedicated test desktop, run `-Suite Timing` and then `-Suite Loaded` separately. The latter targets 80% CPU for up to four minutes. Check the observed load before comparing trials. Use [package.ps1](tools/package.ps1) for the application and [package-checks.ps1](tools/package-checks.ps1) for the validation kit. Keep a versioned source snapshot with each build and record the precise executable tested. Compare release builds under the same load and distinguish the first populated paint from completing a typed search.

## Design decisions to preserve

- Keep Pulse small, fast and portable. It runs without a service, automatic elevation or a Task Manager replacement. Keep history in memory by default. Check CPU time, memory, startup latency and responsiveness before adding background work.
- Keep the collapsible sidebar across all 13 main pages. F6 toggles labels or opens navigation in narrow windows. Reserve return navigation for contextual views. Use row context menus, keyboard actions and compact selectors for common tasks. Verify focus, contrast and live resize behavior at fractional scaling, in both themes and at narrow widths.
- Keep expensive lookups off the UI thread. Reuse samples and repaint only changed visible content. Invalidate retained surfaces after layout or display changes. Check for stale labels and white patches when resizing, switching pages and restoring the window.
- Protect actions against PID reuse by checking process identity and creation time. Reject unsafe actions when identity cannot be verified. Preserve confirmations and explain access failures.
- Ctrl+P pins a process instance. Ctrl+Shift+Enter watches up to eight pins. An idle watchlist tracks a fixed set of processes. Its cost cannot stand in for system-wide discovery.

The native Rust code is organized under [src](src). Begin with [main.rs](src/main.rs), [collection](src/collect), [model](src/model), [workers](src/workers), [actions](src/actions), [watching](src/watch) and [UI](src/ui). Reproduction scripts and the collection benchmark live under [tools](tools).

## Original plan status

The [development sequence](research.html#next) ends with a decision about expanding Pulse. The native list, both collectors, identity checks, safe close and confirmed termination are implemented. The [acceptance protocol](research.html#tests) also requires external measurements and a human comparison. Keep the expansion decision open until those results and the fixed-rate CPU target are available.

| Target | Current evidence | Remaining gap |
| --- | --- | --- |
| Searchable list | The [loaded repeat](README.md#desktop-checks-after-restart-on-077) reached 178.31 ms at p95 with 79.9% CPU. The earlier [paired run](README.md#paired-results-on-077) reached 1,499.19 ms on 0.77 and 1,948.11 ms on 0.76. | Repeat across sessions to check the 500 ms target. Verify idle and first use after boot. |
| First useful CPU reading | A busy PID appeared with positive CPU at p95 of 225.62 ms in the [ordinary run](artifacts/v0.77.0/frames-ordinary.txt) and 228.14 ms [under load](artifacts/v0.77.0/frames-retry.txt). | Repeat at idle and across the other system configurations. |
| Filter, select and sort | [Loaded interactions](README.md#desktop-checks-after-restart-on-077) met the 100 ms p95 target. CPU sorting retained the busy process in 200 of 200 trials including 100 under load. | Confirm idle and loaded comparisons with the other tools using the same display and permissions. |
| Fixed 1 Hz table | The [ten-minute 0.78 trial](README.md#ten-minute-visibility-trial-on-078) passed 600 exposure checks. Pulse averaged 10.57 CPU ms/s, including 3.411 on the UI thread and 7.161 on all other threads. Peak checkpoint private memory was 3.80 MiB. | CPU exceeds 5 ms/s. Isolate the 6.901 ms/s of background kernel time and repeat on the other target systems. Per-process GPU counters remain unavailable. |
| Minimized, locked and endurance | [Minimized and simulated lock on 0.74](artifacts/v0.74.0/endurance.txt) met the resource limit. The [0.77 locked startup log](artifacts/v0.77.0/locked.txt) survives through 546.6 s. [Strict churn](artifacts/v0.73.0/strict-long.txt) passed 240 lifetimes in two uninterrupted hours. [Resumed churn](artifacts/v0.73.0/churn-repeat.txt) passed after two real RDP disconnects. The [display test](artifacts/v0.76.0/field/displays.txt) passed ten moves and restores at 96 DPI. | Repeat the ten-minute physical lock and unlock test, check sleep and wake, and move between displays with different DPI. |
| Distribution | The [0.78 portable release](artifacts/v0.78.0/package.txt) is 1,021,739 bytes unpacked and 510,808 bytes compressed, within 3 MiB. | Unsigned. Verify on a separate clean Windows install. |
| Correctness and recovery | The [0.78 model suite](artifacts/v0.78.0/model.txt) passed 232 standard tests. One working-set outlier matched on recheck. The [desktop suite](artifacts/v0.78.0/desktop.txt) passed all 22 quick checks, including the two checks that needed separate reruns on 0.77. | Verify Narrator, genuine contrast themes and recovery by six to eight participants. The earlier intermittent search and filter failures and the original 0.74 outlier remain unexplained. |

Use the [0.78 kit](dist/Pulse-0.78.0-checks-win-x64.zip) and [field check](README.md#testing-another-windows-machine) on the proposed four-core, 8 GB laptop and a newer Windows build. The current [basic query probe](artifacts/v0.76.0/field/collectors.txt) returned an unsupported information class. Use an isolated test machine for disk contention and low-memory trials. Keep system-wide WPR/WPA profiling separate from timed tests and keep traces private.

The [study harness](tools/recovery.ps1) counterbalances Pulse, Windows Task Manager, FastTask and Argus. Check `tools/recovery-report.ps1` for errors and incomplete trials. Add `-Paired` for within-person outcomes and median completion-time differences. No participant observations were available on 30 December. The fixture checks cannot support a claim that one product is faster for people.

## Current validation at 0.78.0

See the [verification record](artifacts/v0.78.0/verification.txt) for the application, kit and archived source. Run `cargo test --locked row_paint_preserves` to check drawing state, then compare the packaged app using `tools/paint.ps1 -Exe dist/Pulse.exe -Baseline artifacts/v0.77.0/Pulse.exe -Frames 64 -Rounds 6`. Use a matching table layout and Manual-capable builds. Compare live CPU separately with `tools/profile.ps1`.

## Validation at 0.77.0

The [updated kit verification](artifacts/v0.77.0/20261230/verification.txt) covers the UI and background CPU breakdown. Run `tools/profile.ps1 -Exe dist/Pulse.exe -Seconds 120` for diagnosis. Use `tools/visible-cost.ps1 -Exe dist/Pulse.exe -Seconds 600 -Display 1` on a dedicated test monitor for the original target. Only a complete, unobstructed run counts.

See the [verification record](artifacts/v0.77.0/verification.txt) for the tested binaries. Run `cargo test --locked sampler_runs_once` to check worker execution and the rejected submission path. For a paired trial, run `tools/frame-timing.ps1 -Exe dist/Pulse.exe -Baseline artifacts/v0.76.0/Pulse.exe -Display 1 -Runs 50` on a clear test monitor. Add `-Loaded` for the controlled load. Use the diagnostic builds with `tools/startup-trace.ps1` to separate application work from delays before entry.

## Validation at 0.76.0

The [30 December validation record](artifacts/v0.76.0/20261230/verification.txt) covers the dated kit and unchanged portable binary. Use `tools/startup-trace.ps1 -Search -Summary -ShowSamples -Display 1 -Runs 50` with the matching diagnostic build. Repeat with `-Loaded` on a dedicated desktop. Use the portable executable with `tools/frame-timing.ps1` for the acceptance figures. Keep the two sets of timings separate.

The [verification record](artifacts/v0.76.0/verification.txt) covers the release, archives and clean rebuild. Run `cargo test --locked highlighted_labels` for the contrast regression. It checks Windows GDI output with two injected palettes. Run the [field check](tools/field-check.ps1) with `-VisibleCost -Display 2 -KeepVisible` on a dedicated second monitor to exercise Always on top for the resource test. Record ordinary and topmost runs separately.

## Validation at 0.75.0

The [verification record](artifacts/v0.75.0/verification.txt) covers the release, diagnostic tools, archives and clean rebuild. The [model suite](artifacts/v0.75.0/model.txt) includes 229 standard tests, the three replay sizes, a ten-round comparison and 360 layouts. Run the [working set controls](README.md#working-set-validation-in-075) separately from other tests in the same process. Treat every incomplete recheck as unknown.

## Validation at 0.74.0

The [verification record](artifacts/v0.74.0/verification.txt) identifies the app, diagnostic binaries, package and source archive. The [field runner](tools/field-check.ps1) preserves the environment and separate command results. The [sleep observer](tools/session-check.ps1) requires time in sleep or hibernation and an unlocked return. Its simulated path runs in the desktop suite. Keep the physical test separate.

## Validation at 0.73.0

The [verification record](artifacts/v0.73.0/verification.txt) identifies the release, validation kit and source snapshot. Run `cargo test --release --locked live_worker_churn -- --ignored --nocapture` to check two hours of real process lifetimes and scan timing. This excludes the short interval for the first CPU delta from the timing summary.

Use the strict `-Suite Churn` for uninterrupted desktop coverage. The opt-in `-Suite Churn -WaitForUnlock` can preserve one Pulse window over locks. Report active time and breaks separately. A resumed result cannot establish an uninterrupted run. The [clock test](tools/churn.ps1) runs with `-SelfTest` or as part of the Model suite.

The [resumed run](artifacts/v0.73.0/churn-repeat.txt) passed all 240 child lifetimes with 80.7 seconds excluded across two real Remote Desktop disconnects. The [worker](artifacts/v0.73.0/worker-live.txt) recorded 7,202 snapshots and 240 exits in just over two hours. Both fixed-rate and adaptive results are in the [resource log](artifacts/v0.73.0/endurance.txt). Every second measured 13.20 CPU ms/s. Auto measured 3.44 CPU ms/s using variable scan intervals. The full-table CPU target remains open.

The [desktop checks](artifacts/v0.73.0/desktop.txt) covered a 120 DPI remote session. The earlier two local screens ran at 96 DPI. These runs do not establish a live transition between different scales. Other remaining protocol work includes post-reboot launch, sleep and wake, Narrator, per-process GPU attribution, additional hardware and Windows builds, and the counterbalanced participant study.

## Validation at 0.72.0

The [28 December follow-up](artifacts/v0.72.0/20261228/verification.txt) uses the original release executable. The [updated check kit](dist/Pulse-0.72.0-checks-20261228-win-x64.zip) adds [external desktop timing](tools/frame-timing.ps1), a [monitor test](tools/display-moves.ps1), [visible full-table cost](tools/visible-cost.ps1) and diagnostic startup tracing. Run pixel tests one at a time with the chosen display unobstructed. Use the same display for both workload conditions. The [quieter run](artifacts/v0.72.0/20261228/validated-frames-quiet.txt) and [loaded run](artifacts/v0.72.0/20261228/validated-frames-loaded.txt) met their p95 limits. Keep the earlier [544.28 ms launch result](artifacts/v0.72.0/20261228/frame-loaded.txt) and the separate [diagnostic trace](artifacts/v0.72.0/20261228/trace-summary.txt) when evaluating variability.

The [fixed-rate repeat](artifacts/v0.72.0/20261228/soak.txt) still exceeded 5 CPU ms/s on a quieter desktop. The [PID-only benchmark](artifacts/v0.72.0/20261228/collectors.txt) also exceeded the budget before reading counters. The [second two-hour desktop attempt](artifacts/v0.72.0/20261228/churn.txt) stopped on lock during cycle 82. The [final repeat](artifacts/v0.72.0/20261228/churn-unlocked.txt) completed 192 cycles before lock interrupted cycle 193. It held 172 handles at every five-minute checkpoint. Run the entire test on an available desktop. These interruptions cannot be combined into a continuous run.

The [verification log](artifacts/v0.72.0/verification.txt) identifies the tested binaries and archives. The [loaded run](artifacts/v0.72.0/Loaded.txt) met the five timing limits at 80.0% average desktop CPU. The [ordinary workload](artifacts/v0.72.0/Timing.txt) measured 35.1%. Keep all measurements with their workload and report failures, including incomplete trials.

The [sampling fixture](artifacts/v0.72.0/sampling.txt) exercises overlapping session notifications without changing the state of Windows. The [lock observer](tools/session-check.ps1) first recorded [4,652.2 seconds locked](artifacts/v0.72.0/session-observe.txt) and timed out before unlock. The [physical repeat](artifacts/v0.72.0/20261228/session.txt) passed over 1,046.1 seconds. Both copies excluded a later process and found it after unlock, averaging 0.015 and 0.030 CPU ms/s while locked. For a dedicated trial allow at least 11 minutes locked with the machine awake and unlock before the timeout.

Run `cargo test --release --locked one_hz_native_cost -- --ignored --nocapture` to time 600 native queries at one-second intervals. The [cumulative result](artifacts/v0.72.0/native-cumulative.txt) was 14.974 CPU ms per query before row parsing and painting. The [whole application](artifacts/v0.72.0/endurance.txt) averaged 18.07 CPU ms/s at a fixed 1 Hz with 4.70 MiB private at the end. The 5 ms/s target remains open. Any alternative collector must preserve discovery, identity checks and full process coverage. Use `-Suite Endurance` to evaluate it.

The [live desktop test](artifacts/v0.72.0/churn-live.txt) stopped on lock during cycle 81. Repeat `-Suite Churn` on an uninterrupted desktop. The separate [worker and model test](artifacts/v0.72.0/worker-live.txt) passed 240 real child exits over 7,200.4 seconds with 7,142 snapshots and no revived identities. It ended at 4.09 MiB private and 128 handles in the test host. Run `cargo test --release --locked live_worker_churn -- --ignored --nocapture` to reproduce it without a window.

Remaining [protocol](research.html#tests) work includes first launch after reboot, attributable GPU usage, sleep and wake, mixed-DPI displays, Remote Desktop, Narrator, other test systems and a matched comparison with participants. Both current displays run at 96 DPI. The [GPU measurement](artifacts/v0.72.0/20261228/gpu.txt) returned only system-wide activity. Use `tools/gpu-cost.ps1` from the source checkout to check another driver. The fixture self-checks provide no participant data.

## Validation at 0.71.0

The [packaged desktop run](artifacts/v0.71.0/desktop-full.txt) and [quick repeat](artifacts/v0.71.0/desktop-quick.txt) passed uninterrupted. The four timeouts in the migration notes below did not recur in either run. Preserve [the first run](artifacts/v0.71.0/desktop-first.txt) too. It missed the stalled-startup close deadline. The new logs record time to post Close and time waiting for exit separately.

The [loaded timing run](artifacts/v0.71.0/Loaded.txt) met all five p95 timing limits at 79.6% average desktop CPU. The [ordinary workload](artifacts/v0.71.0/Timing.txt) averaged 34.0%. A quiet desktop, first launch after reboot and external frame capture remain untested. Preserve the [first load attempt](artifacts/v0.71.0/Loaded-first.txt) for its five-second outlier. It averaged only 54.1% CPU before the harness spread its workers across processors.

The [ten-minute run](artifacts/v0.71.0/endurance.txt) and the portable package used the same executable. Process enumeration remains the main cost. The [native query alone](artifacts/v0.71.0/collectors-final.txt) exceeded 5 ms CPU per scan on this workstation. The quicker first CPU reading changes the start of sampling only. Keep the fixed one-second setting at full coverage.

The [first live churn test](artifacts/v0.71.0/churn-live.txt) recorded 160 cycles. A new child then failed to appear and the session was found locked. The revised harness checks session state at startup, at each cycle and on timeout. It detected a lock during cycle 94 of the [repeat](artifacts/v0.71.0/churn-repeat.txt). The accelerated replay passed independently.

The [study summary](tools/recovery-report.ps1) is ready for participant data. Keep one study per root directory. Run the fixture and report self-tests independently. Neither provides evidence about which tool people prefer or use more reliably. Defer a product comparison until the participant and hardware trials in the [research protocol](research.html#tests) are available.

## Migration baseline at 0.70.0

The model suite passed 219 standard tests, an accelerated two-hour replay at three process counts, 360 scaled layouts and 5,024 counter comparisons. All 1,120 live resize checks passed. These are recorded results from one machine. The development build is unsigned.

| Measurement | Observed | Follow-up |
| --- | ---: | --- |
| Warm launch through typed results, p95 | 442.8 ms | Investigate long-tail delays against the 250 ms target. |
| Live filter / selection / PID sort, p95 | 14.94 / 10.21 / 11.24 ms | Repeat at comparable process counts. |
| Eight idle watched processes | 1.12 CPU ms/s | Include active rows and exits in regression checks. |
| Foreground Auto / full table every second | 5.39 / 20.62 CPU ms/s | Both exceeded the 5 ms/s target. Profile the native query separately. |
| Minimized / simulated session lock | Below timer resolution | Verify physical lock and resume. |

The CPU figures cover ten minutes with concurrent instances. The measurement build and packaged executable had identical machine code sections but different file hashes. See the 0.70 verification log for details.

1. Reproduce the full Desktop suite timeouts in child thread creation and window restoration, and the quick suite timeouts opening Details and confirming window closure. All four passed individually. Neither combined run passed uninterrupted. Preserve failed logs and investigate timing before changing timeouts.
2. Repeat startup and resource measurements under controlled load, on other hardware and Windows versions, and after cold boot. Check sleep, physical lock, display changes, Remote Desktop and Narrator.
3. Run the human recovery comparison using the protocol in the research report. The fixture self-check does not count as participant data. No participant results were collected at migration.

## Local evidence and Git

The original workspace had no commits. The new history starts with the GitHub license commit and follows release order. Commit dates record the reconstruction. Each archived source tree is preserved byte for byte alongside the license and migration documentation.

The validation kit builder verifies the portable executable, adds the diagnostics and test files to an in-memory copy of the ZIP, then verifies each entry before writing to `dist\`. It leaves no staging directory or duplicate archive in `artifacts\`.

On this machine, `artifacts\v0.78.0\` contains the source ZIP, executable, packages, verification log and desktop test logs. Earlier version folders and other experiments remain under `artifacts\`. The current portable build is in `dist\`. These folders and compiler outputs under `target\` are ignored by Git. Some README links require those local files. Back up the evidence separately before cleaning the workspace. A fresh clone can build the tracked source without the local evidence.
