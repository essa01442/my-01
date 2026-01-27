# Release Notes - Rewarded Video Ads Engine

## Versioning Strategy
This project follows [Semantic Versioning (SemVer)](https://semver.org/).
- **Major**: Breaking API changes.
- **Minor**: New features without breaking existing APIs.
- **Patch**: Bug fixes and minor logic improvements.

---

## v0.1.0 (Phase 3 Release Candidate)
The first production-ready release candidate of the engine.

### New Features:
- **Configuration Layer**: Support for JSON and TOML configuration files.
- **Strict Ad Lifecycle**: Enforced state machine for reliable event sequencing.
- **Commercial Documentation**: Full integration and troubleshooting guides in Arabic.
- **Expanded FFI**: Advanced C-compatible API for Flutter, Android, and iOS.
- **Smart Country Detection**: Multi-source detection (SIM, Network, Region) with confidence ranking.

### Improvements:
- **UTC-Based Daily Reset**: Reliable daily limits using UTC Unix timestamps.
- Improved memory safety in FFI boundary.
- Enhanced selection logic with strict provider binding.
- Thread-safe global engine management.

### How to Update:
When moving from earlier versions, ensure you use `EngineConfig::from_file` for easier setup and adhere to the new strict event sequence (`select` -> `start` -> `complete`).
