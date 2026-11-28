use std::collections::HashSet;

use anyhow::{Result, bail};
use clap::{Args, Parser, Subcommand};

use crate::categories::CleanupCategory;
use crate::safe;

macro_rules! category_flags {
    ($(($field:ident, $id:literal, $help:literal)),+ $(,)?) => {
        #[derive(Args, Debug, Default, Clone, PartialEq, Eq)]
        pub struct CategoryFlags {
            $(
                #[arg(long, help = $help)]
                pub $field: bool,
            )+
        }

        impl CategoryFlags {
            pub fn has_any(&self) -> bool {
                $(self.$field)||+
            }

            pub fn to_ids(&self) -> HashSet<&'static str> {
                let mut ids = HashSet::new();
                $(
                    if self.$field {
                        ids.insert($id);
                    }
                )+
                ids
            }
        }
    };
}

category_flags!(
    (node_modules, "node_modules", "Node.js node_modules folders"),
    (
        js_package_caches,
        "js_package_caches",
        "npm, pnpm, Yarn, and Bun global package caches"
    ),
    (
        flutter_builds,
        "flutter_builds",
        "Flutter and Dart project build/cache folders"
    ),
    (
        flutter_cache,
        "flutter_cache",
        "Flutter and Dart global caches (~/.pub-cache, ~/.dartServer)"
    ),
    (
        react_native_builds,
        "react_native_builds",
        "React Native and Expo project build/cache folders"
    ),
    (
        react_native_cache,
        "react_native_cache",
        "React Native, Expo, Metro, and Watchman global caches"
    ),
    (
        electron_builds,
        "electron_builds",
        "Electron project build/dist/out/release folders"
    ),
    (
        electron_cache,
        "electron_cache",
        "Electron and electron-builder global caches"
    ),
    (
        docker,
        "docker",
        "Docker caches, images, containers, and build data"
    ),
    (
        xcode,
        "xcode",
        "Xcode DerivedData, Archives, DeviceSupport, and Simulator caches (macOS)"
    ),
    (android_builds, "android_builds", "Android build folders"),
    (
        react_native_ios,
        "react_native_ios",
        "React Native iOS Pods, Headers, and builds"
    ),
    (
        ios_project_builds,
        "ios_project_builds",
        "Native iOS and Swift project build folders"
    ),
    (
        web_project_builds,
        "web_project_builds",
        "Web framework build/cache outputs (Next.js, Nuxt, SvelteKit, Astro, Expo, Angular, NestJS, Vite, Turbo)"
    ),
    (
        jvm_builds,
        "jvm_builds",
        "Java, Spring, Maven, and Gradle project build outputs"
    ),
    (
        gradle_cache,
        "gradle_cache",
        "Gradle and Android global caches"
    ),
    (maven_cache, "maven_cache", "Maven repository cache"),
    (cargo_targets, "cargo_targets", "Cargo target directories"),
    (
        cargo_cache,
        "cargo_cache",
        "Cargo registry and git caches (~/.cargo)"
    ),
    (
        rails_artifacts,
        "rails_artifacts",
        "Ruby on Rails build and cache artifacts"
    ),
    (go_builds, "go_builds", "Go build outputs"),
    (go_cache, "go_cache", "Go build and module download cache"),
    (
        dotnet_builds,
        "dotnet_builds",
        ".NET project bin and obj directories"
    ),
    (cpp_builds, "cpp_builds", "C/C++ build outputs"),
    (
        php_vendor,
        "php_vendor",
        "PHP vendor directories (Composer)"
    ),
    (
        composer_cache,
        "composer_cache",
        "PHP Composer global cache"
    ),
    (
        ruby_vendor,
        "ruby_vendor",
        "Ruby vendor directories (Bundler)"
    ),
    (
        python_cache,
        "python_cache",
        "Python __pycache__, tool caches, pyc files, and virtualenvs"
    ),
    (
        python_pkg_cache,
        "python_pkg_cache",
        "Python pip, uv, and Poetry global caches"
    ),
    (
        java_heap_dumps,
        "java_heap_dumps",
        "Java heap dump files (.hprof)"
    ),
    (
        apk_artifacts,
        "apk_artifacts",
        "Android APK and AAB package artifacts"
    ),
    (
        cocoapods_cache,
        "cocoapods_cache",
        "CocoaPods cache (macOS)"
    ),
    (mac_caches, "mac_caches", "macOS user caches"),
    (mac_logs, "mac_logs", "macOS system and user logs"),
    (mac_tmp, "mac_tmp", "macOS temporary files"),
    (ios_backups, "ios_backups", "iOS device backups (macOS)"),
    (homebrew_cache, "homebrew_cache", "Homebrew cache (macOS)"),
    (
        mail_downloads,
        "mail_downloads",
        "Mail downloads cache (macOS)"
    ),
    (
        mac_dev_leftovers,
        "mac_dev_leftovers",
        "Potential leftovers from removed dev and AI tools on macOS"
    ),
    (windows_temp, "windows_temp", "Windows temp folder"),
    (windows_update, "windows_update", "Windows Update cache"),
    (
        windows_thumbnail,
        "windows_thumbnail",
        "Windows thumbnail cache"
    ),
    (
        windows_prefetch,
        "windows_prefetch",
        "Windows prefetch files"
    ),
    (windows_wer, "windows_wer", "Windows error reporting data"),
    (
        windows_dev_leftovers,
        "windows_dev_leftovers",
        "Potential leftovers from removed dev and AI tools on Windows"
    ),
    (
        browser_caches,
        "browser_caches",
        "Browser caches (Chrome, Firefox, Edge, Brave, Safari)"
    ),
    (linux_cache, "linux_cache", "Linux user cache (~/.cache)"),
    (linux_logs, "linux_logs", "Linux system and user logs"),
    (
        linux_tmp,
        "linux_tmp",
        "Linux temporary files (/tmp, /var/tmp)"
    ),
    (linux_journal, "linux_journal", "Systemd journal logs"),
    (linux_coredumps, "linux_coredumps", "Linux core dumps"),
    (linux_trash, "linux_trash", "Linux XDG Trash"),
    (snap_cache, "snap_cache", "Snap package caches"),
    (flatpak_cache, "flatpak_cache", "Flatpak app caches"),
    (
        linux_dev_leftovers,
        "linux_dev_leftovers",
        "Potential leftovers from removed dev and AI tools on Linux"
    ),
);

#[derive(Parser, Debug, Default)]
#[command(
    name = "oscleaner",
    version,
    about = "Scan, preview, and clean development/system clutter"
)]
pub struct CliOptions {
    #[arg(
        short = 'n',
        long = "dry-run",
        global = true,
        help = "Preview deletions without removing files"
    )]
    pub dry_run: bool,
    #[arg(
        short = 'Y',
        long = "yes",
        global = true,
        help = "Skip interactive confirmations and proceed directly"
    )]
    pub yes: bool,
    #[arg(
        long = "json",
        global = true,
        help = "Output results as JSON (machine-readable, for GUI integration)"
    )]
    pub json: bool,
    #[arg(
        long = "safe",
        global = true,
        help = "Safe mode: only regenerable caches, age/size limits, auto-confirm (ideal for cron)"
    )]
    pub safe: bool,
    #[arg(
        long = "max-size",
        value_name = "GB",
        global = true,
        help = "Maximum total GB allowed to delete (default: 20 in safe mode)"
    )]
    pub max_size_gb: Option<u64>,
    #[arg(
        long = "min-age",
        value_name = "DAYS",
        global = true,
        help = "Only delete items older than N days (default: 2 in safe mode)"
    )]
    pub min_age_days: Option<u64>,
    #[command(flatten)]
    pub targets: TargetArgs,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand, Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Scan(TargetArgs),
    Clean(TargetArgs),
    List,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunMode {
    Interactive,
    Scan,
    Clean,
    List,
}

#[derive(Args, Debug, Default, Clone, PartialEq, Eq)]
pub struct TargetArgs {
    #[arg(long = "all", help = "Target every available category")]
    pub all: bool,
    #[arg(
        short = 'c',
        long = "category",
        value_name = "ID",
        help = "Cleanup category by id (repeatable)",
        action = clap::ArgAction::Append
    )]
    pub categories: Vec<String>,
    #[command(flatten)]
    pub category_flags: CategoryFlags,
}

impl CliOptions {
    pub fn from_env() -> Self {
        CliOptions::parse()
    }

    pub fn mode(&self) -> RunMode {
        match &self.command {
            Some(Command::Scan(_)) => RunMode::Scan,
            Some(Command::Clean(_)) => RunMode::Clean,
            Some(Command::List) => RunMode::List,
            None => {
                if self.safe
                    || self.targets.all
                    || self.targets.category_flags.has_any()
                    || !self.targets.categories.is_empty()
                {
                    RunMode::Clean
                } else {
                    RunMode::Interactive
                }
            }
        }
    }

    pub fn effective_yes(&self) -> bool {
        self.yes || self.safe
    }

    pub fn targets(&self) -> &TargetArgs {
        match &self.command {
            Some(Command::Scan(targets) | Command::Clean(targets)) => targets,
            Some(Command::List) | None => &self.targets,
        }
    }

    pub fn resolve_category_ids(
        &self,
        available: &[CleanupCategory],
    ) -> Result<HashSet<&'static str>> {
        let targets = self.targets();
        let mut ids = targets.category_flags.to_ids();
        let available_ids: HashSet<&'static str> = available.iter().map(|c| c.id).collect();

        for name in &targets.categories {
            let normalized = name.replace('-', "_").to_lowercase();
            if let Some(found) = available_ids
                .iter()
                .find(|id| id.to_lowercase() == normalized)
            {
                ids.insert(*found);
            } else {
                bail!(
                    "Unknown category '{}'. Use `oscleaner list` to see available categories.",
                    name
                );
            }
        }

        if targets.all || self.safe {
            ids.extend(available_ids);
        }

        if self.safe {
            let safe_ids: HashSet<&str> = safe::safe_category_ids().iter().copied().collect();
            ids.retain(|id| safe_ids.contains(id));
        }

        Ok(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::{CliOptions, Command, RunMode};
    use clap::Parser;

    #[test]
    fn clean_subcommand_accepts_category_flags_after_subcommand() {
        let opts = CliOptions::parse_from([
            "oscleaner",
            "clean",
            "--xcode",
            "--android-builds",
            "--dry-run",
        ]);

        assert_eq!(opts.mode(), RunMode::Clean);
        assert!(opts.dry_run);
        assert!(matches!(opts.command, Some(Command::Clean(_))));
        assert!(opts.targets().category_flags.xcode);
        assert!(opts.targets().category_flags.android_builds);
    }

    #[test]
    fn top_level_category_flags_still_default_to_clean_mode() {
        let opts = CliOptions::parse_from(["oscleaner", "--node-modules", "--cargo-targets"]);

        assert_eq!(opts.mode(), RunMode::Clean);
        assert!(opts.command.is_none());
        assert!(opts.targets().category_flags.node_modules);
        assert!(opts.targets().category_flags.cargo_targets);
    }

    #[test]
    fn new_ecosystem_flags_parse_and_resolve_to_valid_categories() {
        let categories = crate::categories::build_categories();
        let opts = CliOptions::parse_from([
            "oscleaner",
            "scan",
            "--flutter-builds",
            "--flutter-cache",
            "--react-native-builds",
            "--react-native-cache",
            "--electron-builds",
            "--electron-cache",
            "--cargo-cache",
            "--js-package-caches",
            "--go-cache",
            "--python-pkg-cache",
            "--composer-cache",
            "--dotnet-builds",
        ]);

        let ids = opts.resolve_category_ids(&categories).unwrap();
        for expected in [
            "flutter_builds",
            "flutter_cache",
            "react_native_builds",
            "react_native_cache",
            "electron_builds",
            "electron_cache",
            "cargo_cache",
            "js_package_caches",
            "go_cache",
            "python_pkg_cache",
            "composer_cache",
            "dotnet_builds",
        ] {
            assert!(ids.contains(expected), "missing resolved id {expected}");
        }
    }

    #[test]
    fn all_safe_category_ids_exist_in_categories() {
        let categories = crate::categories::build_categories();
        let available: std::collections::HashSet<&str> = categories.iter().map(|c| c.id).collect();
        for safe_id in crate::safe::safe_category_ids() {
            assert!(
                available.contains(safe_id),
                "safe category id '{safe_id}' is not registered in build_categories()"
            );
        }
    }
}
