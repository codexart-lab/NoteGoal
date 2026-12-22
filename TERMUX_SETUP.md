# Termux Setup for NoteGoal Development

## Prerequisites

Install Termux from F-Droid (recommended) or GitHub releases. **Do not use the Play Store version** — it's outdated.

## Initial Setup

```bash
# Update packages
pkg update && pkg upgrade -y

# Install essential tools
pkg install -y git rust android-tools openjdk-17 clang make pkg-config

# Add Android target
rustup target add aarch64-linux-android

# Install cargo-apk2 for APK building
cargo install cargo-apk2 --locked

# Set up Android SDK/NDK paths (add to ~/.bashrc or ~/.zshrc)
cat >> ~/.bashrc << 'EOF'
export ANDROID_HOME=$PREFIX/opt/android-sdk
export ANDROID_NDK_ROOT=$PREFIX/opt/android-ndk
export JAVA_HOME=$PREFIX/lib/jvm/openjdk-17
export PATH=$PATH:$ANDROID_HOME/platform-tools:$ANDROID_NDK_ROOT
EOF
source ~/.bashrc
```

## Android SDK/NDK Installation

```bash
# Create directories
mkdir -p $ANDROID_HOME $ANDROID_NDK_ROOT

# Download and install Android SDK command line tools
cd /tmp
wget https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip
unzip commandlinetools-linux-11076708_latest.zip -d $ANDROID_HOME/cmdline-tools
mv $ANDROID_HOME/cmdline-tools/cmdline-tools $ANDROID_HOME/cmdline-tools/latest
export PATH=$PATH:$ANDROID_HOME/cmdline-tools/latest/bin

# Accept licenses and install SDK/NDK
yes | sdkmanager --licenses
sdkmanager "platforms;android-36" "build-tools;34.0.0" "platform-tools" "ndk;27.1.12297006"

# Verify
adb version
$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang --version
```

## Clone and Build

```bash
# Clone repository
cd ~
git clone https://github.com/notegoal/notegoal.git
cd notegoal

# Build debug APK
cargo apk2 build --target aarch64-linux-android --lib -p notegoal-app

# APK location
# target/aarch64-linux-android/debug/apk/notegoal-app.apk
```

## Install on Device

```bash
# Enable USB debugging on your Android device
# Connect via USB or use adb over network

# Install APK
adb install target/aarch64-linux-android/debug/apk/notegoal-app.apk

# Or install via file manager (transfer APK to device first)
```

## Development Workflow

```bash
# 1. Edit code in Acode (or any editor)
# 2. Test changes
cargo check --workspace

# 3. Commit and push
git add .
git commit -m "Your message"
git push origin main

# 4. GitHub Actions builds debug APK automatically
# 5. Download from Actions artifacts

# 6. For release:
git tag v0.1.0
git push origin v0.1.0
# GitHub Actions builds signed release APK
```

## Useful Commands

```bash
# Run tests
cargo test --workspace

# Format code
cargo fmt --all

# Lint
cargo clippy --workspace --all-targets -- -D warnings

# Build release APK locally (requires keystore)
cargo apk2 build --target aarch64-linux-android --lib -p notegoal-app --profile release

# View device logs
adb logcat -s "notegoal*" "rust*" "AndroidRuntime:*" "System.err:*"

# Clear app data
adb shell pm clear com.notegoal.app

# Uninstall
adb uninstall com.notegoal.app
```

## Troubleshooting

### "Could not find android-sdk"
```bash
# Ensure ANDROID_HOME is set correctly
echo $ANDROID_HOME
ls $ANDROID_HOME/platforms/android-36/android.jar
```

### "Could not find NDK"
```bash
echo $ANDROID_NDK_ROOT
ls $ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang
```

### "Linker error: libc++_shared.so"
```bash
# cargo-apk2 should bundle this automatically
# If not, ensure NDK version matches (r27c)
```

### "Out of memory" during build
```bash
# Add swap if on low-memory device
# Or build on GitHub Actions instead
```

### "Permission denied" for adb
```bash
# Enable USB debugging in Developer Options
# Allow USB debugging for this computer
adb kill-server && adb start-server
```

## Acode Editor Setup

1. Install Acode from F-Droid/Play Store
2. Open the `notegoal` folder
3. Install Rust analyzer extension (if available)
4. Use built-in terminal for cargo commands

## GitHub Actions (No Local Build Needed)

If Termux build is too slow or fails:
1. Push to GitHub
2. GitHub Actions builds APK automatically
3. Download from Actions → Artifacts → notegoal-debug-apk
4. Transfer to device and install

## Environment Variables Summary

| Variable | Value |
|----------|-------|
| `ANDROID_HOME` | `$PREFIX/opt/android-sdk` |
| `ANDROID_NDK_ROOT` | `$PREFIX/opt/android-ndk` |
| `JAVA_HOME` | `$PREFIX/lib/jvm/openjdk-17` |
| `PATH` | Includes platform-tools, ndk, cmdline-tools |

## Notes

- Termux runs on Android 7.0+ (API 24+)
- arm64-v8a is the primary target
- Minimum 2GB RAM recommended for local builds
- GitHub Actions is the recommended build path for releases