# CHANGELOG

## [1.0.0] - 2024-05-22

### Added
- First stable production release.
- **Decision Engine**: Core Rust engine for ad selection and lifecycle control.
- **Ad Policies**: Support for Mandatory (Banner) and Optional (Rewarded) modes.
- **Suppression System**: Ad-free periods (1 hour / end of day) after rewarded views.
- **Deterministic Binding**: Guaranteed ad loading before selection.
- **Country Detection**: Prioritized multi-source detection (SIM, Network, Locale).
- **Persistence**: SQLite storage for daily limits and state.
- **FFI Layer**: Standard C ABI for Android, iOS, and Flutter.
- **Multi-platform Examples**: Kotlin, Swift, and Dart snippets.
- **Arabic Documentation**: Comprehensive guides in Arabic.
