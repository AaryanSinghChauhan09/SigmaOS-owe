# Changelog

## Unreleased

### Added

- Add CONTRIBUTING.md (2026-12-02, `97e3eef`)
- Add SECURITY.md (2026-12-02, `440dcdc`)
- Add docs directory (2026-12-02, `53439e0`)
- Add CHANGELOG.md (2026-12-02, `7e36438`)
- Add missing component files (2026-11-30, `b58666a`)
- Add unit tests to SigmaOS-owe launcher (2026-11-30, `4269ced`)
- Implement real launcher CLI replacing scaffold stub (2026-11-29, `a777f96`)
- Add Wiki documentation link to README (2026-11-24, `4dd980f`)
- Add AGENTS.md and COMPONENT.tomL (2026-11-23, `520b398`)

### Fixed

- add missing package description (2026-12-07, `a114e3a`)
- normalize SigmaOS identity in src/ (2026-11-27, `83339d5`)

### Changed

- Remove build artifacts from tracking and ignore target/ (2026-11-30, `cf69b0f`)
- tools-sigmaos v2.1: dual manifest dep parsing + check command (2026-11-24, `e7bd328`)
- Upgrade tools-sigmaos.sh to v2 with interconnect commands (2026-11-24, `8629791`)
- SigmaOS fork branding (2026-11-23, `2794a19`)
- Pause a playing intro before asking the shell to release its still (2026-11-20, `1759844`)
- Hold a waiting intro's clip until the shell releases its still (2026-11-20, `d83dee4`)
- Start a video chosen while paused without waiting out the start timeout (2026-11-20, `b0c93e5`)
- Keep an intro pending while a busy shell holds its still (2026-11-20, `7d84ea7`)
- Hand the still back to a shell that ran a timed-out release late (2026-11-20, `dccd62d`)
- Show a theme loop's still while on battery (2026-11-20, `c803ab7`)
- Rebuild the source on refresh, and retry loops on a new selection (2026-11-19, `2a6b321`)
- Start a theme loop once its still has settled (2026-11-19, `14d2a35`)
- Play a still's theme loop in its place (2026-11-19, `1a229aa`)
- retry the video handoff every second while the shell starts (2026-11-17, `f2eff9b`)
- Count only intro frames each screen shows uncovered (2026-11-10, `e9da53b`)
