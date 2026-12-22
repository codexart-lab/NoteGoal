# Changelog

All notable changes to NoteGoal will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial project structure with Rust workspace (core + app)
- SQLite database schema with migrations (notes, goals, habits, reminders, settings)
- Core models for all entities with UUID primary keys
- Repository layer with CRUD operations
- Service layer with business logic
- FTS5 full-text search for notes
- Habit streak calculation (current & longest)
- Backup/restore with versioned JSON schema
- Minimal Slint UI with dashboard, bottom navigation, and dark minimal theme
- GitHub Actions workflows for debug and release builds
- cargo-apk2 configuration for APK packaging

### Changed
- N/A

### Deprecated
- N/A

### Removed
- N/A

### Fixed
- N/A

### Security
- N/A

## [0.1.0] - 2024-12-22

### Added
- Project initialization
- Technical feasibility assessment completed
- Minimal working Android APK structure

---

## Release Notes Template

### [X.Y.Z] - YYYY-MM-DD

### Added
- New features

### Changed
- Changes to existing functionality

### Deprecated
- Soon-to-be removed features

### Removed
- Removed features

### Fixed
- Bug fixes

### Security
- Security improvements