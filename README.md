# OSCleaner

[![CI](https://github.com/hebertcisco/oscleaner/actions/workflows/ci.yml/badge.svg)](https://github.com/hebertcisco/oscleaner/actions/workflows/ci.yml)

A cross-platform system cleanup CLI tool written in Rust to free up disk space by removing development and system artifacts. It works on Windows, macOS, and Linux.

## Core Functionality

-   **Interactive CLI:** Scan, preview, and selectively clean up system and development artifacts.
-   **Disk Space Preview:** Shows the amount of disk space that will be freed before cleaning.
-   **Dry Run Mode:** Preview the files to be deleted without actually deleting them.
-   **Progress and Summary:** Displays progress indicators and summary statistics after cleaning.
-   **Human-Readable Sizes:** Calculates and displays file sizes in a human-readable format (GB, MB, KB).
-   **Colorized Output:** Uses colorized terminal output for better readability.

## Cleanup Categories

`oscleaner` can detect and clean the following categories of files and directories:

### Development Artifacts (Cross-Platform)

-   **Node.js & JS/TS Caches:** `node_modules` directories plus npm, pnpm, Yarn, and Bun global caches.
-   **Flutter & Dart:** `build/`, `.dart_tool/`, `ios/Pods`, `ios/.symlinks`, platform `ephemeral` dirs, Android/Gradle build dirs, plus `~/.pub-cache` and `~/.dartServer`.
-   **React Native & Expo:** Android/iOS build outputs (`android/app/build`, `android/.gradle`, `android/app/.cxx`, `ios/Pods`, `ios/build`), `.expo`, `.metro-cache`, `node_modules/.cache`, plus Expo/Metro/Watchman global caches.
-   **Electron:** `dist/`, `out/`, `release/`, `build/`, `.webpack`, `.vite`, plus Electron and `electron-builder` global caches.
-   **Docker:** Unused images, containers, volumes, and build cache.
-   **Android:** `build`, `.gradle`, `.cxx`, and `.externalNativeBuild` folders in Android projects, plus `.apk` and `.aab` artifacts.
-   **iOS/Swift:** Native iOS `Pods`, local `build`, and SwiftPM `.build` directories.
-   **Web frameworks:** Expo, Next.js, Nuxt, SvelteKit, Astro, Angular, NestJS, Vite, Turborepo, and Parcel build/cache outputs.
-   **Java/Spring:** Maven/Gradle `target`, `build`, and `out` directories.
-   **Gradle & Android Caches:** `~/.gradle/caches`, `~/.gradle/daemon`, and `~/.android` build caches.
-   **Maven:** Caches located at `~/.m2/repository`.
-   **Rust / Cargo:** `target/` directories plus `~/.cargo/registry` and `~/.cargo/git` caches.
-   **Go:** `build` and `dist` directories plus `go-build` and `pkg/mod/cache`.
-   **.NET:** `bin/` and `obj/` directories in `.csproj`/`.fsproj`/`.vbproj` projects.
-   **C/C++:** `build`, `out`, and `cmake-build-*` directories.
-   **Python:** `__pycache__`, `.pytest_cache`, `.mypy_cache`, `.ruff_cache`, `.tox`, `.pyc`, virtual environments, plus pip, uv, and Poetry global caches.
-   **PHP:** `vendor` directories (Composer) and Composer global cache.
-   **Ruby:** `vendor` directories (Bundler).
-   **Ruby on Rails:** `tmp/cache` and compiled public asset directories.
-   **Browser Caches:** Chrome, Firefox, Safari, Edge, and Brave cache directories.

### System Caches (macOS)

-   **Xcode:** DerivedData, Archives, iOS/watchOS/tvOS DeviceSupport, CoreSimulator caches, and SwiftPM cache.
-   **CocoaPods:** Caches at `~/Library/Caches/CocoaPods`.
-   **User Caches:** General user cache files in `~/Library/Caches`.
-   **System Logs:** Log files in `~/Library/Logs` and `/Library/Logs`.
-   **Temporary Files:** Files in `/tmp` and `~/Library/Application Support/CrashReporter`.
-   **iOS Backups:** Old device backups in `~/Library/Application Support/MobileSync/Backup`.
-   **Homebrew:** Cache at `~/Library/Caches/Homebrew`.
-   **Email Attachments:** Downloaded email attachments cache.
-   **Dev App Leftovers:** Potential leftovers from removed macOS dev/AI tools such as Cursor (`~/.cursor`), Gemini CLI (`~/.gemini`), Junie (`~/.junie`), Windsurf, Zed, Warp, Postman, Insomnia, GitHub Desktop, and Claude.

### System Caches (Windows)

-   **User Temp:** Temporary files in `%TEMP%`.
-   **Windows Update:** Update cache in `C:\Windows\SoftwareDistribution\Download`.
-   **Thumbnail Cache:** `%LocalAppData%\Microsoft\Windows\Explorer`.
-   **Prefetch Files:** `C:\Windows\Prefetch`.
-   **Windows Error Reporting:** `%ProgramData%\Microsoft\Windows\WER`.
-   **Dev App Leftovers:** Potential leftovers from removed Windows dev/AI tools such as Cursor (`%USERPROFILE%\.cursor`), Gemini CLI (`%USERPROFILE%\.gemini`), Junie (`%USERPROFILE%\.junie`), Windsurf, Zed, Warp, Postman, Insomnia, GitHub Desktop, and Claude.

### System Caches (Linux)

-   **User Cache:** `~/.cache` directory.
-   **System Logs:** User and system logs.
-   **Temporary Files:** `/tmp` and `/var/tmp`.
-   **Systemd Journal:** Systemd journal logs.
-   **Core Dumps:** Core dump files.
-   **XDG Trash:** `~/.local/share/Trash`.
-   **Snap Cache:** Snap package caches.
-   **Flatpak Cache:** Flatpak application caches.
-   **Dev App Leftovers:** Potential leftovers from removed Linux dev/AI tools such as Cursor (`~/.cursor`), Gemini CLI (`~/.gemini`), Junie (`~/.junie`), Windsurf, Zed, Warp, Postman, Insomnia, and Claude.

## Installation

### Windows (Chocolatey)

Install the published Chocolatey package (requires an elevated shell):

```powershell
choco install oscleaner
```

Update to the latest version later with:

```powershell
choco upgrade oscleaner
```

### macOS or Linux (Homebrew)

Install from the OSCleaner tap:

```bash
brew tap hebertcisco/oscleaner
brew install oscleaner
```

To update OSCleaner later:

```bash
brew update
brew upgrade oscleaner
```

### Cargo (from crates.io or source)

Install the latest published version from crates.io:

```bash
cargo install oscleaner
```

Or build from a local clone:

```bash
cargo install --path .
```

## Usage

`oscleaner` still supports the interactive flow (run `oscleaner` with no args), but you can now drive it entirely via commands and flags.

### Quick examples

-   Interactive prompts: `oscleaner`
-   Scan everything and show a summary: `oscleaner scan`
-   Clean a single category: `oscleaner clean --docker` (or simply `oscleaner --docker`)
-   Target multiple categories and preview: `oscleaner clean --node-modules --cargo-targets --python-cache --dry-run`
-   Non-interactive clean of everything detected (dangerous): `oscleaner clean --all -Y`
-   List available category ids and platforms: `oscleaner list`

### Commands and global flags

-   `list` — print category ids, platform, and descriptions.
-   `scan` — scan selected categories and print a summary (no deletion).
-   `clean` — scan and remove selected categories.
-   Global flags:
    -   `--dry-run` / `-n` — preview deletions without removing files.
    -   `--yes` / `-Y` — skip confirmations (for automation; be careful).
    -   `--safe` — safe mode for unattended/cron execution (see [Safe mode](#safe-mode---safe) below).
    -   `--max-size <GB>` — maximum total GB to delete (default: 20 in safe mode).
    -   `--min-age <DAYS>` — only delete items older than N days (default: 2 in safe mode).
    -   `--all` — include every category available on the current platform.
    -   `--category <id>` — target a category by id (repeatable).
    -   Category shortcuts (use any combination): `--node-modules`, `--docker`, `--xcode`, `--android-builds`, `--react-native-ios`, `--ios-project-builds`, `--web-project-builds`, `--jvm-builds`, `--gradle-cache`, `--maven-cache`, `--cargo-targets`, `--rails-artifacts`, `--go-builds`, `--cpp-builds`, `--php-vendor`, `--ruby-vendor`, `--python-cache`, `--cocoapods-cache`, `--mac-caches`, `--mac-logs`, `--mac-tmp`, `--ios-backups`, `--homebrew-cache`, `--mail-downloads`, `--mac-dev-leftovers`, `--windows-temp`, `--windows-update`, `--windows-thumbnail`, `--windows-prefetch`, `--windows-wer`, `--windows-dev-leftovers`, `--browser-caches`, `--linux-cache`, `--linux-logs`, `--linux-tmp`, `--linux-journal`, `--linux-coredumps`, `--linux-trash`, `--snap-cache`, `--flatpak-cache`, `--linux-dev-leftovers`.

If you supply category flags without a subcommand, `oscleaner` will default to running `clean` with those selections.

### Safe mode (`--safe`)

Safe mode is designed for unattended execution (e.g. cron jobs). It applies multiple layers of protection so you can schedule automatic cleanups without worrying about losing important data.

```bash
# Basic safe cleanup
oscleaner --safe

# Preview what would be deleted (no actual deletion)
oscleaner --safe --dry-run

# Custom limits: max 10 GB, only items older than 7 days
oscleaner --safe --max-size 10 --min-age 7
```

**What safe mode does:**

1. **Restricts categories** to only regenerable caches and build artifacts:
   `node_modules`, `cargo_targets`, `gradle_cache`, `maven_cache`, `php_vendor`, `ruby_vendor`, `python_cache`, `cocoapods_cache`, `android_builds`, `react_native_ios`, `ios_project_builds`, `web_project_builds`, `jvm_builds`, `rails_artifacts`, `go_builds`, `cpp_builds`, `xcode`, `homebrew_cache`, `browser_caches`, `snap_cache`, `flatpak_cache`.
2. **Skips recent files** — only deletes items last modified more than N days ago (default: 2). Override with `--min-age <DAYS>`.
3. **Enforces a size cap** — aborts if the total to be deleted exceeds N GB (default: 20). Override with `--max-size <GB>`.
4. **Protects sensitive paths** — items inside personal directories (`~/Documents`, `~/Desktop`, `~/Downloads`, `~/.ssh`, `~/.gnupg`, `~/.config`, etc.) and system directories (`/System`, `/usr`, `/etc`, `/var`, etc.) are never touched.
5. **Auto-confirms** — `--yes` is implied; no interactive prompts.
6. **Writes a log** — every run appends to `~/.oscleaner/safe_run.log` with a full record of what was processed, skipped, and any errors.

**Categories excluded from safe mode** (and why):

| Category | Reason |
|---|---|
| `docker` | Could remove running containers or images in use |
| `ios_backups` | Irreplaceable device backups |
| `mail_downloads` | May contain important attachments |
| `mac_caches` | Too broad — `~/Library/Caches` includes app state |
| `mac_logs`, `linux_logs`, `linux_journal` | System logs needed for debugging |
| `mac_tmp`, `linux_tmp`, `windows_temp` | May contain files in use by running processes |
| `windows_update` | System-critical update cache |
| `windows_prefetch` | System performance data |
| `windows_wer` | Error reports useful for debugging |
| `linux_coredumps` | Useful for post-mortem debugging |
| `linux_trash` | User may want to recover deleted files |
| `linux_cache` | Too broad — `~/.cache` includes app state |
| `windows_thumbnail` | System UI cache |

**Cron example:**

```bash
# Weekly cleanup every Sunday at 3 AM
0 3 * * 0 /usr/local/bin/oscleaner --safe

# Conservative: 10 GB limit, 7-day age, dry-run logged
0 3 * * 0 /usr/local/bin/oscleaner --safe --max-size 10 --min-age 7 --dry-run
```

## Building from Source

1.  Clone the repository:
    ```bash
    git clone https://github.com/hebertcisco/oscleaner.git
    cd oscleaner
    ```
2.  Build the project:
    ```bash
    cargo build --release
    ```
3.  The executable will be located at `target/release/oscleaner`.

## Contributing

Contributions are welcome! Please feel free to submit a pull request.

1.  Fork the repository.
2.  Create a new branch (`git checkout -b feature/your-feature`).
3.  Make your changes.
4.  Commit your changes (`git commit -am 'Add some feature'`).
5.  Push to the branch (`git push origin feature/your-feature`).
6.  Create a new Pull Request.

## Release automation

Tagged releases (e.g. `v1.1.0`) trigger platform-specific workflows:

- **macOS + Linux** (`.github/workflows/release-macos.yml`): Builds binaries for
  macOS (Apple Silicon and Intel) and Linux x86_64, creates DMG installers,
  packages source tarballs, builds Homebrew bottles, and publishes a GitHub
  Release. The Homebrew tap (`hebertcisco/homebrew-tap`) is updated automatically
  when `HOMEBREW_TAP_TOKEN` and `HOMEBREW_TAP` secrets are configured.

- **Windows** (`.github/workflows/release-windows.yml`): Builds the Windows
  binary, creates a ZIP archive, and optionally publishes to Chocolatey when
  `CHOCO_API_KEY` is configured.

- **Homebrew Core** (`homebrew-tap/.github/workflows/publish-core.yml`): When the
  formula in the tap is updated, this workflow automatically opens a PR against
  `Homebrew/homebrew-core` for inclusion in the official Homebrew repository.
  Requires `HOMEBREW_GITHUB_API_TOKEN` in the tap repo secrets.

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
