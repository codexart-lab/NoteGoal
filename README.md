# NoteGoal

> Write less. Remember more. Achieve consistently.

A lightweight, offline-first Android application for notes, goal tracking, and habit building. Built entirely in Rust with Slint UI.

## Features

- **Notes**: Create, edit, pin, favorite, tag, and search notes with Markdown support
- **Goals**: Daily, weekly, monthly, and long-term goals with progress tracking
- **Habits**: Daily check-ins, streak tracking, statistics, and completion calendars
- **Calendar**: Interactive monthly view showing notes, goals, habits, and reminders
- **Reminders**: Native Android notifications with recurring support (daily/weekly)
- **Backup & Restore**: Export/import all data as versioned JSON
- **Offline-First**: No cloud, no accounts, no tracking — all data stays on your device

## Design

Dark minimal interface with a focus on usability:
- Background: `#101114`
- Surface: `#191B20`
- Accent: `#A3E635`
- Clean typography, comfortable touch targets, smooth transitions

## Technical Stack

- **Language**: Rust (stable)
- **UI**: Slint
- **Database**: SQLite (rusqlite with bundled SQLite)
- **Android**: cargo-apk2, android-activity, NativeActivity
- **CI/CD**: GitHub Actions

## Requirements

- Android 7.0 (API 24) or higher
- arm64-v8a architecture (primary)

## Building from Source

### Prerequisites (Termux on Android)

```bash
pkg update && pkg upgrade
pkg install git rust android-tools openjdk-17
rustup target add aarch64-linux-android
cargo install cargo-apk2
```

### Build Debug APK

```bash
git clone https://github.com/notegoal/notegoal.git
cd notegoal
cargo apk2 build --target aarch64-linux-android --lib -p notegoal-app
```

The APK will be at `target/aarch64-linux-android/debug/apk/notegoal-app.apk`

### Install on Device

```bash
adb install target/aarch64-linux-android/debug/apk/notegoal-app.apk
```

## Development Workflow

1. Edit code in Acode (or any editor) on Android
2. Commit and push to GitHub
3. GitHub Actions builds debug APK automatically
4. Download APK from Actions artifacts
5. Test on device
6. When ready, tag a release: `git tag v0.1.0 && git push origin v0.1.0`
7. GitHub Actions builds, signs, and publishes release APK

## Release Signing

Configure these GitHub repository secrets for signed releases:

- `ANDROID_KEYSTORE_BASE64` — Base64-encoded keystore file
- `ANDROID_KEY_ALIAS` — Key alias
- `ANDROID_KEYSTORE_PASSWORD` — Keystore password
- `ANDROID_KEY_PASSWORD` — Key password

Generate a keystore:

```bash
keytool -genkeypair -v -keystore notegoal.keystore -alias notegoal \
  -keyalg RSA -keysize 2048 -validity 10000 \
  -storepass <password> -keypass <password>
base64 -w0 notegoal.keystore  # Copy output to ANDROID_KEYSTORE_BASE64
```

## Project Structure

```
NoteGoal/
├── Cargo.toml              # Workspace root
├── rust-toolchain.toml     # Rust toolchain + Android target
├── core/                   # Pure Rust logic (no Slint, no Android)
│   ├── src/
│   │   ├── database/       # SQLite migrations
│   │   ├── models/         # Data models
│   │   ├── repositories/   # Database operations
│   │   ├── services/       # Business logic
│   │   └── lib.rs
├── app/                    # Slint UI + Android entrypoint
│   ├── Cargo.toml          # cdylib + android metadata
│   ├── build.rs            # Slint UI compilation
│   ├── src/main.rs         # android_main + UI
│   └── ui/                 # .slint files (future)
├── migrations/
│   └── 001_initial.sql     # Database schema
└── .github/workflows/
    ├── android-build.yml   # Debug APK on push/PR
    └── android-release.yml # Signed release APK on v* tags
```

## Privacy & Security

- **No network permissions** — completely offline
- **No analytics, tracking, or ads**
- **Local-only storage** — SQLite in app-private directory
- **Encrypted backups** (planned) — AES-256-GCM with user passphrase
- **Minimal permissions** — only notifications, alarms, and storage access

## License

MIT License — see [LICENSE](LICENSE) for details.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests: `cargo test --workspace`
5. Submit a pull request

## Support

- Report issues on GitHub
- Check [SECURITY.md](SECURITY.md) for security concerns