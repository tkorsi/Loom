# Linux build check of Loom

- **State:** done. Loom builds and its tests pass on this machine, and pushing to the fork works.
- **Updated (UTC):** 2026-12-26 00:47
- **Base:** `b1a29546d3515166e6beb6dfcbffa0dbbb32e258` (`task/loom-build`)
- **Last tested commit:** `b1a29546d3515166e6beb6dfcbffa0dbbb32e258`
- **Tests:** 11,085 run: 11,079 passed, 6 skipped, 0 failed

## What was asked

A safe summary of the instructions. Check whether this Linux cloud machine can build and test Loom at the base above and push to the tkorsi/Loom fork. This is a setup check, not a contribution: no source, dependency, test, fixture or script changes, no issues, comments or pull requests, and no log uploads. Only two branches may be pushed: `status/loom-build` with this file, and `test/loom-build` with the unchanged base.

Added later: all CI checks stay enabled, and no future commit carries a skip directive, status updates included. The first status commit was made before that and has one. Existing history is left alone.

**Conflict, settled by the user:** the instructions ruled out network settings changes. When `download.swift.org` was refused, the user was shown a request to allow that one host and approved it. The user's decision is followed. No other setting was changed.

## Repository and base

- `origin` is tkorsi/Loom, a public fork of TelegramMessenger/Loom, and this session has push access.
- `task/loom-build` on origin is exactly the base.
- The base is 1,660 commits ahead of the fork's `main` and 0 behind. None of those commits was committed by tkorsi, which fits an unchanged upstream snapshot. A direct comparison with TelegramMessenger/Loom was not possible, because this session's GitHub access covers only the fork.
- `test/loom-build` did not exist on origin before. It now points at exactly the base.
- CONTRIBUTING.md, README.md and `.github/workflows/xplat.yml` are read. The repository has no AGENTS.md.

## Machine

| Item | Value |
|---|---|
| System | Ubuntu 24.04.5 LTS, x86_64, glibc 2.39 |
| CPU | 4 vCPUs, Intel Xeon at 2.30 GHz |
| Memory | 15.7 GiB, no swap, no cgroup limit |
| Free disk at the start | 60 GiB |
| Swift at the start | not installed |
| Swift now | 6.2.3 (swift-6.2.3-RELEASE), x86_64-unknown-linux-gnu |
| `CLAUDE_CODE_EFFORT_LEVEL` | max |

## Timings (UTC, 26 December 2026)

| Step | Start | Finish | Elapsed | Result |
|---|---|---|---|---|
| Repository, origin and base | 00:00:58 | 00:02:48 | 1 min 50 s | passed |
| Machine and documents | 00:02:48 | 00:04:04 | 1 min 16 s | done |
| First status push | 00:04:04 | 00:05:56 | 1 min 52 s | done |
| Swift 6.2.3 install: host refused, then allowed by the user | 00:05:56 | 00:12:23 | 6 min 27 s | allowed; the next two checks ran in this time |
| `scripts/unsafe-diff.sh` against the base | 00:07:15 | 00:07:15 | under 1 s | exit 0, but the diff is empty |
| Ubuntu packages that Swift needs | 00:07:22 | 00:07:36 | 14 s | done |
| Swift 6.2.3 download, 1.0 GB | 00:12:23 | 00:12:30 | 7 s | done |
| Swift signature check and unpacking | 00:12:37 | 00:12:59 | 22 s | signature is good |
| Root build, `swift build -j 4` | 00:13:34 | 00:19:13 | 5 min 39 s | passed, 0 errors, 613 warnings |
| LoomGeometry, LoomCore, LoomCompiler and LoomCoreAnimation, each by name | 00:19:27 | 00:19:32 | 5 s | passed; the root build had already compiled them |
| Root tests, `swift test -j 4` | 00:19:44 | 00:45:57 | 26 min 13 s | passed; 233 s of it built the tests |
| Final branch checks and push of `test/loom-build` | 00:46:19 | 00:46:30 | 11 s | passed |
| Whole check, up to that push | 00:00:58 | 00:46:30 | 45 min 32 s | done |

## Swift preparation

- The Swift signing keys are imported from www.swift.org into a separate keyring. The fingerprint of the Swift 6.x release key, `52BB7E3DE28A71BE22EC05FFEF80A866B47A981F`, matches the one published there.
- `libcurl4-openssl-dev`, `libxml2-dev` and `libz3-dev` were missing and are installed from the Ubuntu archive. Nothing was removed or upgraded.
- The toolchain comes from `download.swift.org`. Its signature is good and was made by the key above. It was unpacked only after that check.

## Results

- The build folder was new, so nothing old was reused.
- The Linux argument limit did not get in the way. The plain test command ran everything in one process, so the four CI filters were not needed.
- The test binary lists 11,085 tests. All of them finished, none is missing.
- `scripts/unsafe-diff.sh` exits 0 against the base. The build branch equals the base, so there were no added lines to check.
- Four jobs fit. At least 12.5 GiB of memory and 53 GiB of disk stayed free. Each job starts its own compiler processes, so up to 16 of them existed at a time.
- After the tests the build branch was clean and exactly the base.

| Test module | Tests run |
|---|---|
| LoomUIPortableTests | 4,597 |
| LoomTests | 4,451 |
| Loom3DPortableTests | 479 |
| LoomToolsPortableTests | 295 |
| LoomGameTests | 239 |
| Loom2DPortableTests | 189 |
| LoomGLTFTests | 182 |
| Loom3DPhysicsTests | 135 |
| LoomAudioMixerTests | 97 |
| LoomAudioPayloadTests | 90 |
| LoomNavigationTests | 84 |
| LoomSpellingTests | 77 |
| LoomAssetTests | 74 |
| LoomAsepriteImportTests | 51 |
| LoomLanguageServerTests | 28 |
| LoomDemoCatalogTests | 10 |
| LoomFuzzTests | 7 |

**Skipped tests**

- `LoomDemoCatalogTests`, 3 tests: Foundation on Linux gives a mocked download no file. The test says `testDownloadsFromAServer` covers it there.
- `LoomDemoCatalogTests.testAPageImageKeepsItsPixelsWhateverItsResolution`: needs a picture backend.
- `CommandOutputFileTests`, 2 tests: they look for `loomc` one folder too high on Linux, so they skip although the root build made it.

## Not run

- Test modules that exist only on macOS: LoomUITests, Loom2DTests, Loom3DTests, LoomAudioTests and LoomLayoutBenchTests, and 15 test files that `Package.swift` leaves out on Linux.
- The other jobs of `xplat.yml`: the Rust crates and LoomDesktop, with its package and window checks. No app was started.
- Release builds, benchmarks, macOS and Windows.

## Open questions

- GitHub Actions did not start for `test/loom-build` or for the status commits without a skip directive. No push to the fork has started a run since 24 December, including pushes made outside this session. The workflow is still active, and nothing was switched off here. This session can't read the fork's Actions setting, so the owner needs to look at it.
- A new machine has no Swift. The download, the signature check and the Ubuntu packages took under a minute here, but they need `download.swift.org` to stay allowed.

## Update log

- 2026-12-26 00:05: working. Repository, base and machine are checked. Next is the Swift 6.2.3 install.
- 2026-12-26 00:08: blocked. `download.swift.org` is refused. The signing keys, the Ubuntu packages and the unsafe code check are done.
- 2026-12-26 00:13: working. The user allowed `download.swift.org`. Swift 6.2.3 is installed with a verified signature, and the root build is running.
- 2026-12-26 00:47: done. The root build, the four portable targets and all root tests pass. `test/loom-build` points at exactly the base.
