# Pulse development handoff

The last packaged version at migration was **0.70.0** for Windows 11 x64. Open the repository root containing `Cargo.toml`. On the development machine it is `C:\dev\github\LBF-Tools\Pulse`. Use a normal Windows desktop and a standard user account.

## Start here

- [README](README.md) covers controls, keyboard shortcuts, the build procedure, release notes, measurements and test limitations. Search for “Monitor rendering and recovery trials in 0.70” for the last evaluation.
- [Research and evaluation protocol](research.html) contains the original comparison with Windows Task Manager, Argus and other tools. Open it in a browser to read the test plan and sources.
- [Release records](RELEASES.md) lists the evidence for each version, including executable sizes and SHA-256 digests. Source snapshots begin at 0.44.0.
- [Quick start](tools/QuickStart.txt) and [validation instructions](tools/Checks.txt) travel with their respective Windows packages.

## Build and check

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

The longer Churn suite is opt-in. Use [package.ps1](tools/package.ps1) for the application and [package-checks.ps1](tools/package-checks.ps1) for the validation kit. Keep a versioned source snapshot with each build and record the precise executable tested. Compare release builds under the same load and distinguish the first populated paint from completing a typed search.

## Design decisions to preserve

- Keep Pulse small, fast and portable. It runs without a service, automatic elevation or a Task Manager replacement. Keep history in memory by default. Check CPU time, memory, startup latency and responsiveness before adding background work.
- Keep the collapsible sidebar across all 13 main pages. F6 toggles labels or opens navigation in narrow windows. Reserve return navigation for contextual views. Use row context menus, keyboard actions and compact selectors for common tasks. Verify focus, contrast and live resize behavior at fractional scaling, in both themes and at narrow widths.
- Keep expensive lookups off the UI thread. Reuse samples and repaint only changed visible content. Invalidate retained surfaces after layout or display changes. Check for stale labels and white patches when resizing, switching pages and restoring the window.
- Protect actions against PID reuse by checking process identity and creation time. Reject unsafe actions when identity cannot be verified. Preserve confirmations and explain access failures.
- Ctrl+P pins a process instance. Ctrl+Shift+Enter watches up to eight pins. An idle watchlist tracks a fixed set of processes. Its cost cannot stand in for system-wide discovery.

The native Rust code is organized under [src](src). Begin with [main.rs](src/main.rs), [collection](src/collect), [model](src/model), [workers](src/workers), [actions](src/actions), [watching](src/watch) and [UI](src/ui). Reproduction scripts and the collection benchmark live under [tools](tools).

## Where testing stopped at 0.70.0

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

On this machine, `artifacts\v0.70.0\` contains the source ZIP, executable, packages, screenshots, verification log and desktop test logs. Earlier version folders and other experiments remain under `artifacts\`. The current portable build is in `dist\`. These folders and compiler outputs under `target\` are ignored by Git. Some README links require those local files. Back up the evidence separately before cleaning the workspace. A fresh clone can build the tracked source without the local evidence.
