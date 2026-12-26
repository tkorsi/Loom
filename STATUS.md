# Linux build check of Loom

- **State:** working
- **Updated (UTC):** 2026-12-26 00:13
- **Base:** `b1a29546d3515166e6beb6dfcbffa0dbbb32e258` (`task/loom-build`)
- **Last tested commit:** none yet
- **Tests:** none run yet

## What was asked

A safe summary of the instructions. Check whether this Linux cloud machine can build and test Loom at the base above and push to the tkorsi/Loom fork. This is a setup check, not a contribution: no source, dependency, test, fixture or script changes, no issues, comments or pull requests, and no log uploads. Only two branches may be pushed: `status/loom-build` with this file, and `test/loom-build` with the unchanged base.

Added later: all CI checks stay enabled, and no future commit carries a skip directive, status updates included. The first status commit was made before that and has one. Existing history is left alone.

**Conflict, settled by the user:** the instructions ruled out network settings changes. When `download.swift.org` was refused, the user was shown a request to allow that one host and approved it. The user's decision is followed. No other setting was changed.

## Repository and base

- `origin` is tkorsi/Loom, a public fork of TelegramMessenger/Loom, and this session has push access.
- `task/loom-build` on origin is exactly the base.
- The base is 1,660 commits ahead of the fork's `main` and 0 behind. None of those commits was committed by tkorsi, which fits an unchanged upstream snapshot. A direct comparison with TelegramMessenger/Loom was not possible, because this session's GitHub access covers only the fork.
- `test/loom-build` does not exist on origin yet.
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

## Swift preparation

- The Swift signing keys are imported from www.swift.org into a separate keyring. The fingerprint of the Swift 6.x release key, `52BB7E3DE28A71BE22EC05FFEF80A866B47A981F`, matches the one published there.
- `libcurl4-openssl-dev`, `libxml2-dev` and `libz3-dev` were missing and are installed from the Ubuntu archive. Nothing was removed or upgraded.
- The toolchain comes from `download.swift.org`. Its signature is good and was made by the key above. It was unpacked only after that check.

## Not run yet

Four portable targets, root tests, push of `test/loom-build`. The root build is running.

## Open questions

None at the moment.

## Update log

- 2026-12-26 00:05: working. Repository, base and machine are checked. Next is the Swift 6.2.3 install.
- 2026-12-26 00:08: blocked. `download.swift.org` is refused. The signing keys, the Ubuntu packages and the unsafe code check are done.
- 2026-12-26 00:13: working. The user allowed `download.swift.org`. Swift 6.2.3 is installed with a verified signature, and the root build is running.
