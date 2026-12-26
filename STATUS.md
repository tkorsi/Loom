# Linux build check of Loom

- **State:** working
- **Updated (UTC):** 2026-12-26 00:05
- **Base:** `b1a29546d3515166e6beb6dfcbffa0dbbb32e258` (`task/loom-build`)
- **Last tested commit:** none yet
- **Tests:** none run yet

## What was asked

A safe summary of the instructions. Check whether this Linux cloud machine can build and test Loom at the base above and push to the tkorsi/Loom fork. This is a setup check, not a contribution: no source, dependency, test, fixture or script changes, no issues, comments or pull requests, and no log uploads. Only two branches may be pushed: `status/loom-build` with this file, and `test/loom-build` with the unchanged base.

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
| `CLAUDE_CODE_EFFORT_LEVEL` | max |

## Timings (UTC, 26 December 2026)

| Step | Start | Finish | Elapsed | Result |
|---|---|---|---|---|
| Repository, origin and base | 00:00:58 | 00:02:48 | 1 min 50 s | passed |
| Machine and documents | 00:02:48 | 00:04:04 | 1 min 16 s | done |

## Not run yet

Swift 6.2.3 install, root build, four portable targets, root tests, `scripts/unsafe-diff.sh`, push of `test/loom-build`.

## Open questions

None so far.

## Update log

- 2026-12-26 00:05: working. Repository, base and machine are checked. Next is the Swift 6.2.3 install.
