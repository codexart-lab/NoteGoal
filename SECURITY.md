# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |
| < 0.1   | :x:                |

## Reporting a Vulnerability

Please report security vulnerabilities by emailing **security@notegoal.app** (or create a private GitHub Security Advisory).

Do **not** open public issues for security vulnerabilities.

We will acknowledge receipt within 48 hours and provide a timeline for a fix.

## Security Model

### Data Protection

- **Local-only storage**: All data remains on the device in app-private SQLite database
- **No network access**: The app declares no `INTERNET` permission
- **No analytics/telemetry**: Zero tracking, zero data collection
- **No advertisements**: Completely ad-free

### Permissions

Minimal permissions requested:
- `POST_NOTIFICATIONS` — for reminder notifications
- `SCHEDULE_EXACT_ALARM` / `USE_EXACT_ALARM` — for precise reminder timing
- `RECEIVE_BOOT_COMPLETED` — to reschedule reminders after reboot
- `READ_EXTERNAL_STORAGE` / `WRITE_EXTERNAL_STORAGE` — for backup export/import via Storage Access Framework

### Database Security

- SQLite with `PRAGMA foreign_keys = ON`
- Prepared statements for all queries (no SQL injection)
- Soft deletes with `deleted_at` timestamp (no accidental data loss)
- Transactional operations for multi-table changes
- Database migration versioning

### Backup Security

- JSON export with versioned schema
- Validation on import (structure, version, corruption detection)
- Transactional restore (all-or-nothing)
- No overwrite without confirmation
- Future: AES-256-GCM encrypted backups with user passphrase

### Android Integration

- NativeActivity via `android-activity` crate (no Java/Kotlin attack surface by default)
- Kotlin bridge only for notifications and Storage Access Framework
- JNI boundaries kept minimal and well-defined
- Debug keystore auto-generated; release keystore stored in GitHub Secrets

### Build Security

- GitHub Actions with pinned action versions (SHA)
- Least-privilege permissions (`contents: read` for build, `contents: write` for release)
- `GITHUB_TOKEN` only — no personal access tokens
- Keystore decoded in-memory, deleted after signing
- Release APK signature verified before publishing

## Threat Model

| Threat | Mitigation |
|--------|------------|
| Data exfiltration | No network permission; no cloud sync |
| SQL injection | Prepared statements only |
| Backup tampering | Schema validation, version check, transactional restore |
| Notification spoofing | App-private notification channels, exact alarm permissions |
| Keystore compromise | Stored in GitHub Secrets, never committed, deleted post-signing |
| Dependency vulnerability | `cargo audit` in CI (planned), minimal dependencies |

## Future Hardening

- [ ] Encrypted backups (AES-256-GCM)
- [ ] App-level passphrase/biometric lock
- [ ] `cargo audit` in CI pipeline
- [ ] Reproducible builds verification
- [ ] Hardware-backed keystore for release signing

## Contact

Security issues: **security@notegoal.app**
General issues: GitHub Issues