# Pulse 0.37.0

This is a release record reconstructed from the version section of the 0.70 README. No complete source snapshot was available. See [release records](RELEASES.md) for executable checksums. Local file links require the original workspace artifacts.

## Process age in 0.37

Pulse reads the system clock once per snapshot and uses each process’s existing creation timestamp. This adds no process handles, scans or timers. Filtering uses whole seconds. The Age display updates by the second during the first hour, by the minute during the first day and by the hour thereafter. Pulse only formats visible timestamps. The default table keeps its existing columns.

Run `./tools/age.ps1 -Capture` to check the two age presets with a temporary parent and two child processes. The test checks newest-first ordering, live Age repainting, automatic removal at the threshold, selection clearing and the exit record. It saves wide and narrow previews in `artifacts/pulse.age.png` and `artifacts/pulse.age.small.png`.

### Local comparison on 2026-12-21

| Measurement | 0.36 | 0.37 |
| --- | ---: | ---: |
| Median time to populated list, two rounds | 86.6 / 104.2 ms | 88.5 / 110.5 ms |
| 95th percentile time to populated list | 122.5 / 191.7 ms | 155.2 / 259.0 ms |
| Median launch through first search | 106.4 / 125.8 ms | 110.4 / 134.4 ms |
| 95th percentile launch through first search | 151.0 / 203.1 ms | 168.0 / 276.8 ms |
| Executable size | 914 KiB | 916.5 KiB |

Each round alternated 50 warm launches per build. The new build was slower in both rounds, especially at the 95th percentile. A third comparison used 75 launches per build, started with 0.36 and ran both copies from versioned artifact folders. The populated list took 104.7 ms median and 226.5 ms at the 95th percentile for 0.37, versus 105.9 and 245.2 ms for 0.36. Launch through first search took 132.5 and 318.1 ms for 0.37, versus 131.5 and 270.9 ms for 0.36. The slower first-search tail persisted across all three runs. The probe stops when the controls respond and excludes desktop composition. Both builds loaded 33 modules with no optional libraries.

Two paired 20-second Auto runs with 502–509 processes averaged 4.22 MiB private memory for each build. CPU time varied across runs, from 3.12 to 5.47 ms/s for 0.37 and 3.90 to 10.92 ms/s for 0.36. The build with lower CPU use changed between rounds.

To measure the cost of the new layout, run `./tools/profile.ps1 -CompareNewest -Seconds 20`. With 501–590 processes at one-second refresh, Newest first averaged 11.72 ms of CPU time per second and 4.36 MiB private memory. The default layout averaged 9.76 ms/s and 4.50 MiB. The comparison includes sorting by start time and repainting visible ages. Both comparisons reversed launch order in the second round.

The Rust suite passed 129 tests with 11 ignored. Column changes, the age and exit tests, all 13 navigation destinations and live repaint checks passed. Both resize runs matched 1,120 of 1,120 control images each. The immediate resize run needed one retry after a timeout opening Details.
