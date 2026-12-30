# Pulse release records

Versions are listed in development order. Each row describes the original local Windows executable. The embedded application manifest was checked against the version folder. Digests use SHA-256. A new build may differ.

**Record** means the executable survived locally and the commit documents the available evidence. No complete source snapshot was found for that version. The first four records use embedded UI labels or the original December 15 measurements. Later records use the corresponding section of the project README.

**Source** marks versions with a source archive. Through 0.70.0 each reconstructed commit includes the archived files plus the GitHub license and migration documentation. The archive digest is in the commit message. Commit dates reflect when this history was assembled. Local verification logs contain the package and archive digests for [0.71.0](artifacts/v0.71.0/verification.txt), [0.72.0](artifacts/v0.72.0/verification.txt) and [0.73.0](artifacts/v0.73.0/verification.txt).

The [28 December validation update](artifacts/v0.72.0/20261228/verification.txt) preserves the 0.72.0 executable and original archives. The dated kit and source snapshot add desktop pixel timing, monitor moves, visible cost and collector benchmarks. The [source snapshot](artifacts/v0.72.0/20261228/source.zip) includes the Rust GPU probe.

The [29 December validation update](artifacts/v0.73.0/20261229/verification.txt) retains the original 0.73.0 portable application. The [dated kit](dist/Pulse-0.73.0-checks-20261229-win-x64.zip) includes a new diagnostic executable, CPU-sort checks, a single-launch measurement, selected-row accessibility checks, independent GPU counters and paired recovery summaries.

The [30 December validation update](artifacts/v0.76.0/20261230/verification.txt) preserves the 0.76.0 portable application. The [dated kit](dist/Pulse-0.76.0-checks-20261230-win-x64.zip) reports slow launch stages for the release and traces typed search through desktop confirmation in the diagnostic build. The [source snapshot](artifacts/v0.76.0/20261230/source.zip) includes the contrast callback regression.

The [0.77.0 verification record](artifacts/v0.77.0/verification.txt) includes the release and kit hashes, the thread pool fallback test and paired startup results.

The [30 December 0.77.0 update](artifacts/v0.77.0/20261230/verification.txt) keeps the portable executable unchanged. The [dated kit](dist/Pulse-0.77.0-checks-20261230-win-x64.zip) adds the profiler, separates UI and background CPU time and records early visibility checkpoints. The [source snapshot](artifacts/v0.77.0/20261230/source.zip) includes the updated checks.

The [0.78.0 verification record](artifacts/v0.78.0/verification.txt) covers the 52-file validation kit, portable build and [alternating repaint comparison](README.md#table-repainting-in-078).

The [0.76.0 verification record](artifacts/v0.76.0/verification.txt) includes the package hashes, clean rebuild and contrast checks.

The [0.75.0 verification record](artifacts/v0.75.0/verification.txt) includes the package digests, clean build comparison and live memory tests.

The [0.74.0 verification record](artifacts/v0.74.0/verification.txt) covers the portable package, test kit, collector probe, diagnostic build and source archive.

The original files are kept locally in `artifacts\v<version>\` and are excluded from Git. To check a build in PowerShell, replace the example version with the one you need.

```powershell
Get-FileHash .\artifacts\v0.1.0\Pulse.exe -Algorithm SHA256
```

| Version | Evidence | Focus | EXE bytes | EXE SHA-256 |
| --- | --- | --- | ---: | --- |
| 0.1.0 | Record | Process table and window actions | 357,376 | `1f3313eecc1c88d88c1a7d151ec90b9efc7037d6c2f01ef64af362ef5d3893c8` |
| 0.2.0 | Record | Peak CPU column | 364,032 | `ffe7352bc5d2daa9aeea6db363d2e5237c017e13bf1e31d352cd2ebbffaffeed` |
| 0.3.0 | Record | Warm launch and refresh baseline | 392,704 | `dc6d89ea9eb3ae462a4946b08cae6dc711dba2e0c8458a200591327eb4a37abe` |
| 0.4.0 | Record | Empty search results and refresh measurements | 427,008 | `1464dd212288e3e9f59887311076b94aac4805ffbe7f910f1472486b2714e5f5` |
| 0.5.0 | Record | Performance changes | 428,544 | `76ee00d9425e111febbb8b161a55041268cf79e69a449d21aa3d9b41740c89ee` |
| 0.6.0 | Record | Resize and refresh checks | 432,128 | `d6d953c745673d27191768c2d71820f865d140b9936b6c25c84b0528659500bb` |
| 0.7.0 | Record | Refresh comparison | 434,176 | `24609b0224b845d4631709ce5aff23639ba86e084a47a31150fa9cb76ae2ac44` |
| 0.8.0 | Record | Faster startup | 434,688 | `ce4d54878d1d48206e31d9de8e045187c2a26ab765f9972ee0f7f446e742c56c` |
| 0.9.0 | Record | Refresh work | 437,760 | `8ad5893bd771d80365cb83c8566809d81d50fce58b0a364e48eac4cf30818ca1` |
| 0.10.0 | Record | Process collection | 438,272 | `6e3e79adbfaf574aff60abb2040ab4506e801e11f14bf31290f0faec2e1e8184` |
| 0.11.0 | Record | Process actions | 451,072 | `6292f20d58cbde9322f0eb4a8d7285adc0b5ecfc613b19cee03a1dde6e360779` |
| 0.12.0 | Record | Interface | 461,824 | `982483ae1f89d15ee3b894e1d3de90dd2894c251c282814df0a11dd21b6b3c1a` |
| 0.13.0 | Record | Single-process sampling | 475,136 | `e0d21fa0410c9fb075badd0652d0ae081516e8ca8cfad34be9eaf967f564cc20` |
| 0.14.0 | Record | Table rendering | 476,160 | `0783bf1324844737001709310618030ae98d48a20df381584f829bae4c13a929` |
| 0.15.0 | Record | Search and Freeze order | 477,184 | `45887179550a384589e3407e7d4140ed184ddc3b583a5da44de6e9621a174f64` |
| 0.16.0 | Record | System monitor | 489,472 | `73db3eec7abc83bc31b0a8851062a122fa5fb27f42d3385f22a2ed396b98643b` |
| 0.17.0 | Record | Quick filters and tree navigation | 498,688 | `d8a40493dd16069a7d590ca86e89e38a735cd1593d9d4dc0f0c93b2e13c1b6e4` |
| 0.18.0 | Record | Recent exits | 518,656 | `3f8ade76aa86731e3977e6992ad4e17dfb86622b3c8d14d80fcc7dda3300d248` |
| 0.19.0 | Record | Logical processors | 545,280 | `eff6181f1036110a803d6be17434f0404c21dab2dbb0264d8d2bdd07b7774604` |
| 0.20.0 | Record | CPU history | 568,832 | `b5eae80f4c3385ea4cfd946872d33f6753d403bcf23b6d68eb1b86c37ba2a523` |
| 0.21.0 | Record | File users and Auto refresh | 602,112 | `3096f8dffb6a0cf59a9d75e8bc196ac0a88e444197e88b5e376a95a5858f35ec` |
| 0.22.0 | Record | Process columns and startup | 612,864 | `7102126bdd7fe6caa77c9151e35d163420893617147b394493208a460160f3e3` |
| 0.23.0 | Record | Network and Auto refresh | 646,144 | `bba7ec63d34dccce4a509caae55f19d304e45869fb2d2f237b55b3e293b89d00` |
| 0.24.0 | Record | Services and Startup apps | 690,176 | `bb5deaf1cd79fd5eece9655cd18c4707beb19ed99724beac54cea12ae1e661d3` |
| 0.25.0 | Record | GPU monitoring and CPU scheduling | 724,480 | `0b0e96c0e36cd2afc50a1b0a25b952f84df2bbe9fb4dce1b7f6bcebbdd1a6bf7` |
| 0.26.0 | Record | Process GPU activity, suspension and executable details | 744,448 | `5ff6e3c0cb9bf6f86831a14d11b6be738094918c73f2ab3e2064dbab701cf015` |
| 0.27.0 | Record | Disk and network monitoring and efficiency mode | 771,584 | `18aafd841835fee14878a86976f1836b1c3b63b14de2450c9f09f6efe180e59b` |
| 0.28.0 | Record | Responsiveness and signature checks | 780,288 | `7a55d788d3d03f97586cf536eaa993da3c07b1704f2f2b13318a6fd69574b0c7` |
| 0.29.0 | Record | Sessions, process arguments and catalog verification | 804,864 | `53eacb3de1c265ba1368961afbdc17bf5accc48e4c12ba296f82ba29bc5e2b4b` |
| 0.30.0 | Record | Auto refresh and App history | 830,464 | `5342b494f96a40513167daf530d354857c0ffeaa6928b26844e0582cb2e956c0` |
| 0.31.0 | Record | Navigation and thread inspection | 873,472 | `0e56c22c8bb89eaccdd16e1e2b7f66b93e3cce42a37ad36076abce49784160e8` |
| 0.32.0 | Record | Shared navigation and process details | 878,592 | `f0f4707be157e36acc2024290c66e1669a5f77f32d6a029b8ddc5e1602cf2aab` |
| 0.33.0 | Record | Pinned processes and keyboard navigation | 888,320 | `c94670b8b6e7f9d3f28850940a84fa606a15751437fc975f9219b5aa9a653766` |
| 0.34.0 | Record | Window search | 910,336 | `b04cc5114319d6e383adac622caf45281840da141f3fc2101d9a5278ed373d2d` |
| 0.35.0 | Record | Managing individual windows | 915,968 | `c3db6804a50df8d67141e791aa0891c2e8d56b0d5bd199e451b366f26cec0903` |
| 0.36.0 | Record | Run new task | 935,936 | `af0459c91c40f04ebff66be4b28a0d8c1296499672d5a87f17e742d2857f4173` |
| 0.37.0 | Record | Process age | 938,496 | `ffe8757b8ab646ab99394766af104429e8ea85661307ee27ea1daf9384d47b13` |
| 0.38.0 | Record | Search and match navigation | 939,520 | `b85659a1d648e073e9b94c6e5f3e6976938422083f4303aad0a3d834d1b79995` |
| 0.39.0 | Record | Memory comparison | 946,688 | `25379f6415b2d9fdea73d204c626b6cf7dcede86a8eb0c29cebaf0172cd133ab` |
| 0.40.0 | Record | Memory change filters | 948,224 | `e57ea568b606dceedfa5ee9db40c0beee690f970f443bc4775b4209b3338a243` |
| 0.41.0 | Record | Table redraws | 949,248 | `c767003b3cafd95fbb3e34682701e9d29299730cb95d881a0eb4b33a1e9cb688` |
| 0.42.0 | Record | Startup and process collection | 950,784 | `e5906f00d167f806662dfeeb486562994f01f7222f178238cab2ef56761ddafe` |
| 0.43.0 | Record | Manual refresh | 952,832 | `16b9bafc74f54de1b81356a020cc005ad256468766f3428b735452cc994176d7` |
| 0.44.0 | Source | Resource alerts | 958,976 | `c470700f88c94c644142762190a2955e424cd1984236f0bbd525643e58630795` |
| 0.45.0 | Source | Auto refresh | 960,000 | `4c619f7305a6e996c0461bc495e99114ed9af6254cf2ab98197dbab163f8382d` |
| 0.46.0 | Source | File information | 968,192 | `2897748c1b791df62186c1a1261ed18b533c40d2d375a5824298e59234f5833c` |
| 0.47.0 | Source | End process tree | 986,624 | `0f6bfd64f638ee5d0884f088fd057afc4a0b68a1756711b3a70e55b083524781` |
| 0.48.0 | Source | CSV export | 1,005,056 | `0e48feac4d28ca8466ad999c3303927ad84781ab98d8ce1a009e9c8833eeefa0` |
| 0.49.0 | Source | Family usage | 1,032,192 | `c4e9111c429364454927536675d7c273540d2d565e08eee9ae55c6e1a4bed93c` |
| 0.50.0 | Source | Process menus and list refresh | 1,033,728 | `dbd60b137afd937f59ea4264206fcc9cfd6c6cc4fc6c978fc82607e8abc2b6df` |
| 0.51.0 | Source | Live overview graphs | 1,035,264 | `e1a0572bd9a8e264fc45a10b941b221aaacff3dfa81259221e97ef0733022c60` |
| 0.52.0 | Source | Process identification | 1,046,016 | `124700e258f166371c4e92e618b5a64268c70359b8259d806c625b118caadf91` |
| 0.53.0 | Source | Smaller executable and filtered views | 912,384 | `40c5f86e097284b0d7f6cb0b6540b5afedc3ac772c81f89676adfd574a15dc65` |
| 0.54.0 | Source | Pause list | 913,408 | `e9034d8f1d77562876c24c0ca343a8fe52fa019cb65ee3b8ab0b76f1cf8ed471` |
| 0.55.0 | Source | Notification area meter | 918,016 | `95eb9b47ec4c0347a193d9b2b26b5d8c652eb112594ae37a0765d7405eb1ff9c` |
| 0.56.0 | Source | Top processes and Auto refresh | 923,136 | `8452779525d6c91e3dd51da4e9883410cbfa278169dee1716113462ff6a42ef1` |
| 0.57.0 | Source | Memory usage | 934,400 | `b85eabbde06337eef47842a40217824283293048312c6d7a51d5800a4737a3f6` |
| 0.58.0 | Source | Physical core charts | 947,712 | `5a47588f713cd71233fa7cbea1a8721723b8912840f7f933f7a25ad6f3eacffd` |
| 0.59.0 | Source | Expanded CPU charts and faster grid drawing | 961,024 | `39de7ae65d5957f53c9914f294cd9d4e31f7ae1a66fcea4e1c930d1b8cb183f8` |
| 0.60.0 | Source | Inspect disk and network activity together | 967,680 | `8b30f874a8f9d8352901808d8691dbac5fe7f2c2b6c886c499b2ee73a9a35304` |
| 0.61.0 | Source | Network adapter history | 976,896 | `4658b17280a0a3931bcf08cced86e6c10df6156141474d4ebc1b611ce656d803` |
| 0.62.0 | Source | Physical disk activity | 984,576 | `e06903a938956c9c19df13042c7e3cb34778641830c9143ddad9ea6a1bdaa807` |
| 0.63.0 | Source | Faster initial window layout | 985,088 | `84d1b658c495effdf0ca1552f6f59eb2570704982a1ddd2dd84d19975f4511ad` |
| 0.64.0 | Source | Disk response time | 988,672 | `c95eb916484b213b8aff38f1ec199ee4127374a31466fa24e6c568cbca2e2c91` |
| 0.65.0 | Source | Disk active time | 992,256 | `b7a188a5523d4b4fa78aa442b6b1fae55c49ee8c06dd4d2e18024f2557363dbb` |
| 0.66.0 | Source | Filtered launch and release checks | 994,304 | `a93398dd226ff937edd36c0d8ca2fc7b6df021a5c0b9c1df0f5e7f2746c7066b` |
| 0.67.0 | Source | Adaptive refresh and milestone checks | 994,816 | `75a2e53f7e4fc38a5e1cdbfa3c878f80f87d1e06fd25bb0758278eebc049778c` |
| 0.68.0 | Source | Accessibility, fractional scaling and live validation | 995,840 | `8f7d50f5a134c9a1b55bc59b5805238b7620e746b709ba1fcde4af73bcd0b81f` |
| 0.69.0 | Source | Watching pinned processes | 1,008,128 | `b9d635c3dc317a5062df533e6f2fdf4f2c64e3af9f90f99e650c5a4b5a07d9c9` |
| 0.70.0 | Source | Monitor rendering and recovery trials | 1,010,176 | `ad6fca0bda949e893b7c3727f429386f833846df176fd31358e296cf2cd5250a` |
| 0.71.0 | Source | First CPU reading, watchlist updates and desktop validation | 1,010,688 | `7345560b38ace4281f3435257a0353fd929337dff7ba29d9f1046bfe9047fc93` |
| 0.72.0 | Source | Session changes and memory graph updates | 1,013,248 | `b35190a3332e282b6c924761abc957eaec37157c5413496bf5d4f538a2bc02c9` |
| 0.73.0 | Source | Fixed refresh timing and resumable desktop checks | 1,013,760 | `17e1b0a196de3d508e923ce591ff7e7393475a10830a24520bd32da57bd705ef` |
| 0.74.0 | Source | Scope unverified selections to one snapshot and package cross-machine checks | 1,014,272 | `07fb47f315d6567e23eb1bc1c3482d6c1db58c73a98b4057b8d67f902c78d28c` |
| 0.75.0 | Source | Verify native working sets and recheck live outliers by process identity | 1,015,296 | `58595d4be4844d3bed961dd6aace704acfa89191b68f76cb38244239ada9a86e` |
| 0.76.0 | Source | Preserve selected text and the processor cursor in Windows contrast themes | 1,014,272 | `3b7ff84808f473f7bc4e449ee88febeb022b409ff24e0a0d808916a23a00c43d` |
| 0.77.0 | Source | Start the sampler on the Windows thread pool while building the window | 1,014,784 | `29bbcaf159923fe07c39cff26ada0ac0550fc0ef433943fd6307ce96d3ed53e8` |
| 0.78.0 | Source | Reduce drawing work per row and compare table repaints in alternating order | 1,015,296 | `cbd93b8d8d0d1df0b8b7f56c81b830ecd284b193f5e204521b6a769ab59d6cb7` |

## Earliest build evidence

### 0.1.0

The saved executable contains labels for process name, PID, CPU, working set and thread count. Its action labels include Freeze order, Always on top, Details, Close window and End process.

### 0.2.0

The saved executable includes the column label "Peak CPU (60 s)" alongside the process name, PID, CPU, working set and thread count.

### 0.3.0

The 2026-12-15 comparison measured 50 warm launches with a median of 93.1 ms and a p95 of 149.8 ms to the first nonempty list query. A short one-second refresh test measured 9.37 CPU ms/s and 3.93 MiB of private memory.

### 0.4.0

The saved executable includes "No matching processes" and "Press Esc to clear the search". The 2026-12-15 comparison measured a median of 93.5 ms and a p95 of 160.1 ms for 50 warm launches. One-second refresh used 14.58 CPU ms/s and 4.06 MiB of private memory in the short test.
