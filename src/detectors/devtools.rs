use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::context::ScanContext;
use crate::fs_utils::{search_for_dir, walk_project_roots, walk_roots};
use crate::types::OsKind;

pub fn detect_node_modules(ctx: &ScanContext) -> Vec<PathBuf> {
    let caches_dir = ctx.home.join("Library/Caches");
    search_for_dir(&ctx.search_roots, "node_modules", 5)
        .into_iter()
        .filter(|p| !p.starts_with(&caches_dir))
        .collect()
}

pub fn detect_docker_data(ctx: &ScanContext) -> Vec<PathBuf> {
    let mut paths = vec![ctx.home.join(".docker")];

    match ctx.os {
        OsKind::Mac => {
            paths.push(ctx.home.join("Library/Containers/com.docker.docker/Data"));
            paths.push(PathBuf::from("/var/lib/docker"));
        }
        OsKind::Windows => {
            if let Some(program_data) = &ctx.program_data {
                paths.push(program_data.join("Docker"));
                paths.push(program_data.join("DockerDesktop"));
            }
            if let Some(local) = &ctx.local_app_data {
                paths.push(local.join("Docker"));
            }
        }
        OsKind::Linux | OsKind::FreeBSD => {
            paths.push(PathBuf::from("/var/lib/docker"));
        }
        OsKind::Other => {}
    }

    paths.into_iter().filter(|p| p.exists()).collect()
}

pub fn detect_flutter_builds(ctx: &ScanContext) -> Vec<PathBuf> {
    let project_roots = project_dirs(ctx, 6, is_flutter_or_dart_project_root);
    unique_existing_paths(project_roots.into_iter().flat_map(|root| {
        existing_children(
            &root,
            &[
                "build",
                ".dart_tool",
                "ios/Pods",
                "ios/.symlinks",
                "ios/Flutter/ephemeral",
                "macos/Pods",
                "macos/Flutter/ephemeral",
                "linux/flutter/ephemeral",
                "windows/flutter/ephemeral",
                "android/.gradle",
                "android/build",
                "android/app/build",
                "android/app/.cxx",
                "android/app/.externalNativeBuild",
            ],
        )
    }))
}

pub fn detect_flutter_cache(ctx: &ScanContext) -> Vec<PathBuf> {
    let mut paths = vec![ctx.home.join(".pub-cache"), ctx.home.join(".dartServer")];

    match ctx.os {
        OsKind::Mac => {
            paths.push(ctx.home.join("Library/Caches/dart-pub"));
        }
        OsKind::Linux | OsKind::FreeBSD => {
            if let Some(cache) = &ctx.xdg_cache_home {
                paths.push(cache.join("pub"));
                paths.push(cache.join("dart"));
            }
        }
        OsKind::Windows => {
            if let Some(local) = &ctx.local_app_data {
                paths.push(local.join("Pub/Cache"));
            }
            if let Some(roaming) = &ctx.roaming_app_data {
                paths.push(roaming.join("Pub/Cache"));
            }
        }
        OsKind::Other => {}
    }

    unique_existing_paths(paths)
}

pub fn detect_react_native_builds(ctx: &ScanContext) -> Vec<PathBuf> {
    let project_roots = project_dirs(ctx, 6, is_react_native_project_root);
    unique_existing_paths(project_roots.into_iter().flat_map(|root| {
        existing_children(
            &root,
            &[
                "android/app/build",
                "android/build",
                "android/.gradle",
                "android/app/.cxx",
                "android/app/.externalNativeBuild",
                "ios/Pods",
                "ios/build",
                ".expo",
                ".metro-cache",
                "node_modules/.cache",
            ],
        )
    }))
}

pub fn detect_react_native_cache(ctx: &ScanContext) -> Vec<PathBuf> {
    let mut paths = existing_children(
        &ctx.home.join(".expo"),
        &[
            "ios-simulator-app-cache",
            "android-apk-cache",
            "web-build-cache",
            "native-modules-cache",
            "schema-cache",
            "template-cache",
        ],
    );

    match ctx.os {
        OsKind::Mac => {
            paths.push(ctx.home.join("Library/Caches/Expo"));
            paths.push(ctx.home.join("Library/Caches/com.facebook.ReactNativeBuild"));
            paths.push(ctx.home.join("Library/Caches/watchman"));
        }
        OsKind::Linux | OsKind::FreeBSD => {
            if let Some(cache) = &ctx.xdg_cache_home {
                paths.push(cache.join("expo"));
                paths.push(cache.join("metro"));
                paths.push(cache.join("watchman"));
            }
        }
        OsKind::Windows => {
            if let Some(local) = &ctx.local_app_data {
                paths.push(local.join("Expo"));
                paths.push(local.join("Temp/metro-cache"));
            }
        }
        OsKind::Other => {}
    }

    if let Ok(entries) = fs::read_dir(&ctx.temp) {
        for entry in entries.filter_map(|e| e.ok()) {
            let name = entry.file_name();
            let Some(name_str) = name.to_str() else {
                continue;
            };
            if name_str.starts_with("metro-")
                || name_str.starts_with("haste-map-")
                || name_str.starts_with("react-native-packager-cache-")
            {
                paths.push(entry.path());
            }
        }
    }

    unique_existing_paths(paths)
}

pub fn detect_electron_builds(ctx: &ScanContext) -> Vec<PathBuf> {
    let project_roots = project_dirs(ctx, 6, is_electron_project_root);
    unique_existing_paths(project_roots.into_iter().flat_map(|root| {
        existing_children(
            &root,
            &[
                "dist",
                "out",
                "release",
                "build",
                ".webpack",
                ".vite",
                "node_modules/.cache",
            ],
        )
    }))
}

pub fn detect_electron_cache(ctx: &ScanContext) -> Vec<PathBuf> {
    let mut paths = vec![
        ctx.home.join(".electron-gyp"),
        ctx.home.join(".cache/electron"),
        ctx.home.join(".cache/electron-builder"),
    ];

    match ctx.os {
        OsKind::Mac => {
            paths.push(ctx.home.join("Library/Caches/electron"));
            paths.push(ctx.home.join("Library/Caches/electron-builder"));
            paths.push(ctx.home.join("Library/Caches/electron-gyp"));
        }
        OsKind::Linux | OsKind::FreeBSD => {
            if let Some(cache) = &ctx.xdg_cache_home {
                paths.push(cache.join("electron"));
                paths.push(cache.join("electron-builder"));
            }
        }
        OsKind::Windows => {
            if let Some(local) = &ctx.local_app_data {
                paths.push(local.join("electron/Cache"));
                paths.push(local.join("electron-builder/Cache"));
            }
        }
        OsKind::Other => {}
    }

    unique_existing_paths(paths)
}

pub fn detect_android_builds(ctx: &ScanContext) -> Vec<PathBuf> {
    unique_existing_paths(
        walk_roots(&ctx.search_roots, 6)
            .into_iter()
            .filter(|e| {
                e.file_type().is_dir()
                    && matches!(
                        e.file_name().to_str(),
                        Some("build" | ".cxx" | ".externalNativeBuild" | ".gradle")
                    )
            })
            .filter(|e| {
                let path = e.path();
                let parent = match path.parent() {
                    Some(parent) => parent,
                    None => return false,
                };

                is_android_module_dir(parent)
                    || ancestor_matches(parent, 3, is_android_project_dir)
            })
            .map(|e| e.path().to_path_buf()),
    )
}

pub fn detect_react_native_ios(ctx: &ScanContext) -> Vec<PathBuf> {
    unique_existing_paths(
        walk_roots(&ctx.search_roots, 10)
            .into_iter()
            .filter(|e| e.file_type().is_dir())
            .filter_map(|e| react_native_ios_artifact_path(e.path())),
    )
}

pub fn detect_ios_project_artifacts(ctx: &ScanContext) -> Vec<PathBuf> {
    let project_roots = project_dirs(ctx, 5, is_ios_or_swift_project_root);
    unique_existing_paths(
        project_roots
            .into_iter()
            .flat_map(|root| existing_children(&root, &["Pods", "build", ".build"])),
    )
}

pub fn detect_web_project_builds(ctx: &ScanContext) -> Vec<PathBuf> {
    let project_roots = project_dirs(ctx, 6, |dir| package_json(dir).is_some());

    unique_existing_paths(project_roots.into_iter().flat_map(|root| {
        let mut paths = existing_children(
            &root,
            &[".turbo", ".parcel-cache", ".vite", "node_modules/.cache"],
        );

        if is_expo_project_root(&root) {
            paths.extend(existing_children(
                &root,
                &[".expo", "web-build", "dist", "build"],
            ));
        }
        if is_next_project_root(&root) {
            paths.extend(existing_children(&root, &[".next", "out", "dist"]));
        }
        if is_nuxt_project_root(&root) {
            paths.extend(existing_children(&root, &[".nuxt", ".output"]));
        }
        if is_sveltekit_project_root(&root) {
            paths.extend(existing_children(&root, &[".svelte-kit", "build"]));
        }
        if is_astro_project_root(&root) {
            paths.extend(existing_children(&root, &[".astro", "dist"]));
        }
        if is_angular_project_root(&root) {
            paths.extend(existing_children(&root, &["dist", ".angular/cache"]));
        }
        if is_nest_project_root(&root) {
            paths.extend(existing_children(&root, &["dist", "build"]));
        }

        paths
    }))
}

pub fn detect_js_package_caches(ctx: &ScanContext) -> Vec<PathBuf> {
    let mut paths = vec![
        ctx.home.join(".npm/_cacache"),
        ctx.home.join(".npm/_npx"),
        ctx.home.join(".pnpm-store"),
        ctx.home.join(".yarn/cache"),
        ctx.home.join(".bun/install/cache"),
    ];

    match ctx.os {
        OsKind::Mac => {
            paths.push(ctx.home.join("Library/pnpm/store"));
            paths.push(ctx.home.join("Library/Caches/pnpm"));
            paths.push(ctx.home.join("Library/Caches/Yarn"));
        }
        OsKind::Linux | OsKind::FreeBSD => {
            if let Some(cache) = &ctx.xdg_cache_home {
                paths.push(cache.join("pnpm"));
                paths.push(cache.join("yarn"));
            }
            if let Some(data) = &ctx.xdg_data_home {
                paths.push(data.join("pnpm/store"));
            }
        }
        OsKind::Windows => {
            if let Some(local) = &ctx.local_app_data {
                paths.push(local.join("npm-cache"));
                paths.push(local.join("pnpm/store"));
                paths.push(local.join("pnpm-cache"));
                paths.push(local.join("Yarn/Cache"));
            }
        }
        OsKind::Other => {}
    }

    unique_existing_paths(paths)
}

pub fn detect_jvm_builds(ctx: &ScanContext) -> Vec<PathBuf> {
    let project_roots = project_dirs(ctx, 5, |dir| {
        is_jvm_project_root(dir) && !is_android_project_dir(dir)
    });

    unique_existing_paths(
        project_roots
            .into_iter()
            .flat_map(|root| existing_children(&root, &["target", "build", "out"])),
    )
}

pub fn detect_gradle_cache(ctx: &ScanContext) -> Vec<PathBuf> {
    unique_existing_paths([
        ctx.home.join(".gradle/caches"),
        ctx.home.join(".gradle/daemon"),
        ctx.home.join(".android/build-cache"),
        ctx.home.join(".android/cache"),
    ])
}

pub fn detect_maven_cache(ctx: &ScanContext) -> Vec<PathBuf> {
    let path = ctx.home.join(".m2/repository");
    if path.exists() {
        vec![path]
    } else {
        Vec::new()
    }
}

pub fn detect_cargo_targets(ctx: &ScanContext) -> Vec<PathBuf> {
    let project_roots = project_dirs(ctx, 6, |dir| dir.join("Cargo.toml").is_file());
    unique_existing_paths(
        project_roots
            .into_iter()
            .map(|root| root.join("target"))
            .filter(|target| target.exists()),
    )
}

pub fn detect_cargo_cache(ctx: &ScanContext) -> Vec<PathBuf> {
    unique_existing_paths([
        ctx.home.join(".cargo/registry/cache"),
        ctx.home.join(".cargo/registry/src"),
        ctx.home.join(".cargo/git/checkouts"),
        ctx.home.join(".cargo/git/db"),
    ])
}

pub fn detect_rails_artifacts(ctx: &ScanContext) -> Vec<PathBuf> {
    let project_roots = project_dirs(ctx, 5, is_rails_project_root);
    unique_existing_paths(project_roots.into_iter().flat_map(|root| {
        existing_children(
            &root,
            &[
                "tmp/cache",
                "public/assets",
                "public/packs",
                "public/packs-test",
            ],
        )
    }))
}

pub fn detect_go_builds(ctx: &ScanContext) -> Vec<PathBuf> {
    let project_roots = project_dirs(ctx, 5, |dir| dir.join("go.mod").is_file());
    unique_existing_paths(
        project_roots
            .into_iter()
            .flat_map(|root| existing_children(&root, &["build", "dist"])),
    )
}

pub fn detect_go_cache(ctx: &ScanContext) -> Vec<PathBuf> {
    let mut paths = vec![ctx.home.join("go/pkg/mod/cache")];

    if let Some(gopath) = env::var_os("GOPATH") {
        let gopath_cache = PathBuf::from(gopath).join("pkg/mod/cache");
        if gopath_cache.starts_with(&ctx.home) {
            paths.push(gopath_cache);
        }
    }

    match ctx.os {
        OsKind::Mac => {
            paths.push(ctx.home.join("Library/Caches/go-build"));
        }
        OsKind::Linux | OsKind::FreeBSD => {
            if let Some(cache) = &ctx.xdg_cache_home {
                paths.push(cache.join("go-build"));
            }
        }
        OsKind::Windows => {
            if let Some(local) = &ctx.local_app_data {
                paths.push(local.join("go-build"));
            }
        }
        OsKind::Other => {}
    }

    unique_existing_paths(paths)
}

pub fn detect_dotnet_builds(ctx: &ScanContext) -> Vec<PathBuf> {
    let project_roots = project_dirs(ctx, 6, is_dotnet_project_root);
    unique_existing_paths(
        project_roots
            .into_iter()
            .flat_map(|root| existing_children(&root, &["bin", "obj"])),
    )
}

pub fn detect_cpp_builds(ctx: &ScanContext) -> Vec<PathBuf> {
    let project_roots = project_dirs(ctx, 5, is_cpp_project_root);
    unique_existing_paths(project_roots.into_iter().flat_map(|root| {
        let mut paths = existing_children(
            &root,
            &[
                "build",
                "out",
                "cmake-build-debug",
                "cmake-build-release",
                "cmake-build-relwithdebinfo",
                "cmake-build-minsizerel",
            ],
        );

        if let Ok(entries) = fs::read_dir(&root) {
            paths.extend(entries.filter_map(|entry| {
                let path = entry.ok()?.path();
                let name = path.file_name()?.to_str()?;
                (path.is_dir() && name.starts_with("cmake-build-")).then_some(path)
            }));
        }

        paths
    }))
}

pub fn detect_php_vendor(ctx: &ScanContext) -> Vec<PathBuf> {
    walk_roots(&ctx.search_roots, 5)
        .into_iter()
        .filter(|e| e.file_type().is_dir() && e.file_name() == "vendor")
        .filter(|e| e.path().join("autoload.php").exists())
        .map(|e| e.path().to_path_buf())
        .collect()
}

pub fn detect_ruby_vendor(ctx: &ScanContext) -> Vec<PathBuf> {
    walk_roots(&ctx.search_roots, 5)
        .into_iter()
        .filter(|e| e.file_type().is_dir() && e.file_name() == "vendor")
        .filter(|e| {
            let p = e.path();
            p.join("bundle").is_dir()
                || p.parent()
                    .map(|parent| parent.join("Gemfile").exists())
                    .unwrap_or(false)
        })
        .map(|e| e.path().to_path_buf())
        .collect()
}

pub fn detect_java_heap_dumps(ctx: &ScanContext) -> Vec<PathBuf> {
    walk_roots(&ctx.search_roots, 6)
        .into_iter()
        .filter(|e| {
            e.file_type().is_file()
                && e.path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.eq_ignore_ascii_case("hprof"))
                    .unwrap_or(false)
        })
        .map(|e| e.path().to_path_buf())
        .collect()
}

pub fn detect_apk_artifacts(ctx: &ScanContext) -> Vec<PathBuf> {
    walk_roots(&ctx.search_roots, 6)
        .into_iter()
        .filter(|e| {
            e.file_type().is_file()
                && e.path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.eq_ignore_ascii_case("apk") || ext.eq_ignore_ascii_case("aab"))
                    .unwrap_or(false)
        })
        .map(|e| e.path().to_path_buf())
        .collect()
}

pub fn detect_python_artifacts(ctx: &ScanContext) -> Vec<PathBuf> {
    let dir_names: &[&str] = &[
        "__pycache__",
        ".pytest_cache",
        ".mypy_cache",
        ".ruff_cache",
        ".tox",
        ".nox",
        ".venv",
        "venv",
        "env",
        "envs",
        "virtualenv",
        "virtualenvs",
    ];

    walk_roots(&ctx.search_roots, 5)
        .into_iter()
        .filter(|e| {
            let name = e.file_name();
            if e.file_type().is_dir() {
                dir_names.iter().any(|v| name == *v)
            } else {
                e.path().extension().and_then(|ext| ext.to_str()) == Some("pyc")
            }
        })
        .map(|e| e.path().to_path_buf())
        .collect()
}

pub fn detect_python_pkg_cache(ctx: &ScanContext) -> Vec<PathBuf> {
    let mut paths = Vec::new();

    match ctx.os {
        OsKind::Mac => {
            paths.push(ctx.home.join("Library/Caches/pip"));
            paths.push(ctx.home.join("Library/Caches/uv"));
            paths.push(ctx.home.join("Library/Caches/pypoetry"));
        }
        OsKind::Linux | OsKind::FreeBSD => {
            if let Some(cache) = &ctx.xdg_cache_home {
                paths.push(cache.join("pip"));
                paths.push(cache.join("uv"));
                paths.push(cache.join("pypoetry"));
            }
        }
        OsKind::Windows => {
            if let Some(local) = &ctx.local_app_data {
                paths.push(local.join("pip/Cache"));
                paths.push(local.join("uv/cache"));
                paths.push(local.join("pypoetry/Cache"));
            }
        }
        OsKind::Other => {}
    }

    unique_existing_paths(paths)
}

pub fn detect_composer_cache(ctx: &ScanContext) -> Vec<PathBuf> {
    let mut paths = vec![ctx.home.join(".composer/cache")];

    match ctx.os {
        OsKind::Mac => {
            paths.push(ctx.home.join("Library/Caches/composer"));
        }
        OsKind::Linux | OsKind::FreeBSD => {
            if let Some(cache) = &ctx.xdg_cache_home {
                paths.push(cache.join("composer"));
            }
        }
        OsKind::Windows => {
            if let Some(local) = &ctx.local_app_data {
                paths.push(local.join("Composer"));
            }
        }
        OsKind::Other => {}
    }

    unique_existing_paths(paths)
}

fn project_dirs(
    ctx: &ScanContext,
    max_depth: usize,
    predicate: impl Fn(&Path) -> bool,
) -> Vec<PathBuf> {
    unique_existing_paths(
        walk_project_roots(&ctx.search_roots, max_depth)
            .into_iter()
            .filter(|e| e.file_type().is_dir())
            .map(|e| e.path().to_path_buf())
            .filter(|path| predicate(path)),
    )
}

fn existing_children(root: &Path, relative_paths: &[&str]) -> Vec<PathBuf> {
    relative_paths
        .iter()
        .map(|relative| root.join(relative))
        .filter(|path| path.exists())
        .collect()
}

fn react_native_ios_artifact_path(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?;
    let (artifact, ios_dir) = if name == "Pods" || name == "build" {
        (path, path.parent()?)
    } else if name == "Headers" {
        let pods_dir = path.parent()?;
        if pods_dir.file_name().map(|f| f == "Pods").unwrap_or(false) {
            (pods_dir, pods_dir.parent()?)
        } else {
            return None;
        }
    } else {
        return None;
    };

    if !ios_dir.file_name().map(|f| f == "ios").unwrap_or(false) {
        return None;
    }

    ios_dir
        .parent()
        .filter(|project_root| is_react_native_project_root(project_root))
        .map(|_| artifact.to_path_buf())
}

fn unique_existing_paths(paths: impl IntoIterator<Item = PathBuf>) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    paths
        .into_iter()
        .filter(|path| path.exists())
        .filter(|path| seen.insert(path.clone()))
        .collect()
}

fn ancestor_matches(path: &Path, max_levels: usize, predicate: fn(&Path) -> bool) -> bool {
    path.ancestors().take(max_levels + 1).any(predicate)
}

fn has_file(dir: &Path, names: &[&str]) -> bool {
    names.iter().any(|name| dir.join(name).is_file())
}

fn has_child_extension(dir: &Path, extension: &str) -> bool {
    fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok())
        .any(|entry| {
            entry.path().is_dir()
                && entry
                    .path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext == extension)
                    .unwrap_or(false)
        })
}

fn package_json(dir: &Path) -> Option<Value> {
    let contents = fs::read_to_string(dir.join("package.json")).ok()?;
    serde_json::from_str(&contents).ok()
}

fn package_json_has_dep(dir: &Path, package_names: &[&str]) -> bool {
    let Some(json) = package_json(dir) else {
        return false;
    };

    [
        "dependencies",
        "devDependencies",
        "peerDependencies",
        "optionalDependencies",
    ]
    .iter()
    .filter_map(|section| json.get(section).and_then(Value::as_object))
    .any(|deps| package_names.iter().any(|name| deps.contains_key(*name)))
}

fn package_json_script_contains(dir: &Path, needles: &[&str]) -> bool {
    let Some(json) = package_json(dir) else {
        return false;
    };

    json.get("scripts")
        .and_then(Value::as_object)
        .map(|scripts| {
            scripts.values().filter_map(Value::as_str).any(|script| {
                let script = script.to_ascii_lowercase();
                needles.iter().any(|needle| script.contains(needle))
            })
        })
        .unwrap_or(false)
}

fn file_contains_any(path: &Path, needles: &[&str]) -> bool {
    fs::read_to_string(path)
        .map(|contents| {
            let contents = contents.to_ascii_lowercase();
            needles.iter().any(|needle| contents.contains(needle))
        })
        .unwrap_or(false)
}

fn has_child_file_extension(dir: &Path, extensions: &[&str]) -> bool {
    fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok())
        .any(|entry| {
            entry.path().is_file()
                && entry
                    .path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| extensions.iter().any(|e| ext.eq_ignore_ascii_case(e)))
                    .unwrap_or(false)
        })
}

fn is_flutter_sdk_internal_dir(dir: &Path) -> bool {
    dir.ancestors().take(5).any(|anc| {
        (anc.join("bin/flutter").is_file() || anc.join("bin/flutter.bat").is_file())
            && anc.join("packages/flutter").is_dir()
    })
}

fn is_flutter_or_dart_project_root(dir: &Path) -> bool {
    dir.join("pubspec.yaml").is_file() && !is_flutter_sdk_internal_dir(dir)
}

fn is_react_native_project_root(dir: &Path) -> bool {
    package_json_has_dep(dir, &["react-native", "expo"])
        || package_json_script_contains(dir, &["react-native", "expo"])
        || (dir.join("package.json").is_file()
            && dir.join("android").is_dir()
            && dir.join("ios").is_dir()
            && (has_file(
                &dir.join("android"),
                &[
                    "build.gradle",
                    "build.gradle.kts",
                    "settings.gradle",
                    "settings.gradle.kts",
                ],
            ) || dir.join("ios/Podfile").is_file()))
}

fn is_electron_project_root(dir: &Path) -> bool {
    dir.join("package.json").is_file()
        && (package_json_has_dep(
            dir,
            &[
                "electron",
                "electron-builder",
                "@electron-forge/cli",
                "@electron-forge/core",
                "electron-packager",
                "@electron/packager",
                "electron-vite",
            ],
        ) || package_json_script_contains(
            dir,
            &[
                "electron-builder",
                "electron-forge",
                "electron-vite",
                "electron-packager",
            ],
        ) || has_file(
            dir,
            &[
                "electron-builder.yml",
                "electron-builder.yaml",
                "electron-builder.json",
                "electron-builder.json5",
                "forge.config.js",
                "forge.config.ts",
                "forge.config.cjs",
                "forge.config.mjs",
            ],
        ))
}

fn is_expo_project_root(dir: &Path) -> bool {
    package_json_has_dep(dir, &["expo"]) || package_json_script_contains(dir, &["expo"])
}

fn is_next_project_root(dir: &Path) -> bool {
    package_json_has_dep(dir, &["next"]) || package_json_script_contains(dir, &["next"])
}

fn is_nuxt_project_root(dir: &Path) -> bool {
    has_file(dir, &["nuxt.config.ts", "nuxt.config.js", "nuxt.config.mjs"])
        || package_json_has_dep(dir, &["nuxt", "nuxt3"])
        || package_json_script_contains(dir, &["nuxt build", "nuxt generate"])
}

fn is_sveltekit_project_root(dir: &Path) -> bool {
    has_file(dir, &["svelte.config.js", "svelte.config.ts", "svelte.config.mjs"])
        || package_json_has_dep(dir, &["@sveltejs/kit"])
}

fn is_astro_project_root(dir: &Path) -> bool {
    has_file(
        dir,
        &["astro.config.mjs", "astro.config.ts", "astro.config.js", "astro.config.cjs"],
    ) || package_json_has_dep(dir, &["astro"])
}

fn is_angular_project_root(dir: &Path) -> bool {
    dir.join("angular.json").is_file()
        || package_json_has_dep(dir, &["@angular/core", "@angular/cli"])
        || package_json_script_contains(dir, &["ng build"])
}

fn is_nest_project_root(dir: &Path) -> bool {
    dir.join("nest-cli.json").is_file()
        || package_json_has_dep(dir, &["@nestjs/core", "@nestjs/cli"])
        || package_json_script_contains(dir, &["nest build"])
}

fn is_dotnet_project_root(dir: &Path) -> bool {
    has_child_file_extension(dir, &["csproj", "fsproj", "vbproj"])
}

fn is_ios_or_swift_project_root(dir: &Path) -> bool {
    has_child_extension(dir, "xcodeproj")
        || has_child_extension(dir, "xcworkspace")
        || dir.join("Podfile").is_file()
        || dir.join("Package.swift").is_file()
}

fn is_android_project_dir(dir: &Path) -> bool {
    has_file(
        dir,
        &[
            "settings.gradle",
            "settings.gradle.kts",
            "gradlew",
            "gradlew.bat",
        ],
    ) && (dir.join("local.properties").is_file()
        || dir.join("gradle.properties").is_file()
        || dir.join("app/src/main/AndroidManifest.xml").is_file()
        || gradle_files_contain(dir, &["com.android."]))
}

fn is_android_module_dir(dir: &Path) -> bool {
    dir.join("src/main/AndroidManifest.xml").is_file()
        || gradle_files_contain(dir, &["com.android."])
        || (dir.join("CMakeLists.txt").is_file()
            && ancestor_matches(dir, 3, is_android_project_dir))
}

fn gradle_files_contain(dir: &Path, needles: &[&str]) -> bool {
    [
        "build.gradle",
        "build.gradle.kts",
        "settings.gradle",
        "settings.gradle.kts",
    ]
    .iter()
    .any(|name| file_contains_any(&dir.join(name), needles))
}

fn is_jvm_project_root(dir: &Path) -> bool {
    dir.join("pom.xml").is_file()
        || dir.join("build.gradle").is_file()
        || dir.join("build.gradle.kts").is_file()
        || dir.join("settings.gradle").is_file()
        || dir.join("settings.gradle.kts").is_file()
}

fn is_rails_project_root(dir: &Path) -> bool {
    dir.join("Gemfile").is_file()
        && (dir.join("config/application.rb").is_file() || dir.join("config.ru").is_file())
}

fn is_cpp_project_root(dir: &Path) -> bool {
    has_file(
        dir,
        &[
            "CMakeLists.txt",
            "Makefile",
            "meson.build",
            "conanfile.txt",
            "conanfile.py",
            "vcpkg.json",
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn test_context(root: PathBuf) -> ScanContext {
        ScanContext {
            os: OsKind::Mac,
            home: root.clone(),
            temp: root.join("tmp"),
            search_roots: vec![root],
            local_app_data: None,
            roaming_app_data: None,
            program_data: None,
            program_files: None,
            program_files_x86: None,
            xdg_cache_home: None,
            xdg_config_home: None,
            xdg_data_home: None,
            system_drive: None,
            selected_drive: None,
        }
    }

    #[test]
    fn detects_react_native_ios_pods_and_builds_only_inside_rn_projects() {
        let tmp = tempdir().unwrap();
        let rn = tmp.path().join("rn-app");
        fs::create_dir_all(rn.join("ios/Pods")).unwrap();
        fs::create_dir_all(rn.join("ios/build")).unwrap();
        fs::write(
            rn.join("package.json"),
            r#"{"dependencies":{"react-native":"0.80.0"}}"#,
        )
        .unwrap();

        let native = tmp.path().join("native-app");
        fs::create_dir_all(native.join("ios/Pods")).unwrap();

        let paths = detect_react_native_ios(&test_context(tmp.path().to_path_buf()));
        assert!(paths.contains(&rn.join("ios/Pods")));
        assert!(paths.contains(&rn.join("ios/build")));
        assert!(!paths.contains(&native.join("ios/Pods")));
    }

    #[test]
    fn detects_deep_react_native_ios_pods_from_headers_path() {
        let tmp = tempdir().unwrap();
        let rn = tmp
            .path()
            .join("Documents/www/www/tradio/WL/pagnorteapp-react");
        fs::create_dir_all(rn.join("ios/Pods/Headers/Public/React-callinvoker")).unwrap();
        fs::write(
            rn.join("package.json"),
            r#"{"dependencies":{"react-native":"0.80.0"}}"#,
        )
        .unwrap();

        let paths = detect_react_native_ios(&test_context(tmp.path().to_path_buf()));
        assert!(paths.contains(&rn.join("ios/Pods")));
    }

    #[test]
    fn detects_native_ios_and_swift_project_artifacts() {
        let tmp = tempdir().unwrap();
        let app = tmp.path().join("ios-native");
        fs::create_dir_all(app.join("App.xcodeproj")).unwrap();
        fs::create_dir_all(app.join("Pods")).unwrap();
        fs::create_dir_all(app.join("build")).unwrap();

        let swift = tmp.path().join("swift-package");
        fs::create_dir_all(swift.join(".build")).unwrap();
        fs::write(swift.join("Package.swift"), "// swift-tools-version: 6.0").unwrap();

        let paths = detect_ios_project_artifacts(&test_context(tmp.path().to_path_buf()));
        assert!(paths.contains(&app.join("Pods")));
        assert!(paths.contains(&app.join("build")));
        assert!(paths.contains(&swift.join(".build")));
    }

    #[test]
    fn detects_web_framework_build_outputs() {
        let tmp = tempdir().unwrap();
        let app = tmp.path().join("web-app");
        fs::create_dir_all(app.join(".next")).unwrap();
        fs::create_dir_all(app.join("dist")).unwrap();
        fs::write(
            app.join("package.json"),
            r#"{"dependencies":{"next":"latest","@nestjs/core":"latest"}}"#,
        )
        .unwrap();

        let paths = detect_web_project_builds(&test_context(tmp.path().to_path_buf()));
        assert!(paths.contains(&app.join(".next")));
        assert!(paths.contains(&app.join("dist")));
    }

    #[test]
    fn detects_android_native_and_ndk_outputs() {
        let tmp = tempdir().unwrap();
        let app = tmp.path().join("android-app");
        fs::create_dir_all(app.join("app/build")).unwrap();
        fs::create_dir_all(app.join("app/.cxx")).unwrap();
        fs::write(app.join("settings.gradle"), "pluginManagement {}").unwrap();
        fs::write(app.join("local.properties"), "sdk.dir=/tmp/android-sdk").unwrap();
        fs::write(
            app.join("app/build.gradle"),
            "plugins { id 'com.android.application' }",
        )
        .unwrap();

        let paths = detect_android_builds(&test_context(tmp.path().to_path_buf()));
        assert!(paths.contains(&app.join("app/build")));
        assert!(paths.contains(&app.join("app/.cxx")));
    }

    #[test]
    fn detects_jvm_go_rails_and_cpp_build_outputs() {
        let tmp = tempdir().unwrap();

        let java = tmp.path().join("spring-app");
        fs::create_dir_all(java.join("target")).unwrap();
        fs::write(java.join("pom.xml"), "<project />").unwrap();

        let go = tmp.path().join("go-app");
        fs::create_dir_all(go.join("dist")).unwrap();
        fs::write(go.join("go.mod"), "module example.com/app").unwrap();

        let rails = tmp.path().join("rails-app");
        fs::create_dir_all(rails.join("config")).unwrap();
        fs::create_dir_all(rails.join("tmp/cache")).unwrap();
        fs::write(rails.join("Gemfile"), "gem 'rails'").unwrap();
        fs::write(rails.join("config/application.rb"), "module App; end").unwrap();

        let cpp = tmp.path().join("cpp-app");
        fs::create_dir_all(cpp.join("cmake-build-debug")).unwrap();
        fs::write(
            cpp.join("CMakeLists.txt"),
            "cmake_minimum_required(VERSION 3.22)",
        )
        .unwrap();

        let rust = tmp.path().join("rust-app");
        fs::create_dir_all(rust.join("target")).unwrap();
        fs::write(rust.join("Cargo.toml"), "[package]\nname = \"rust-app\"").unwrap();

        let ctx = test_context(tmp.path().to_path_buf());
        assert!(detect_jvm_builds(&ctx).contains(&java.join("target")));
        assert!(detect_go_builds(&ctx).contains(&go.join("dist")));
        assert!(detect_rails_artifacts(&ctx).contains(&rails.join("tmp/cache")));
        assert!(detect_cpp_builds(&ctx).contains(&cpp.join("cmake-build-debug")));
        assert!(detect_cargo_targets(&ctx).contains(&rust.join("target")));
    }

    #[test]
    fn detects_flutter_project_builds_and_skips_sdk_and_unrelated_dirs() {
        let tmp = tempdir().unwrap();

        let app = tmp.path().join("my_flutter_app");
        fs::create_dir_all(app.join("build/macos/Build")).unwrap();
        fs::create_dir_all(app.join(".dart_tool")).unwrap();
        fs::create_dir_all(app.join("ios/Pods")).unwrap();
        fs::create_dir_all(app.join("ios/.symlinks")).unwrap();
        fs::create_dir_all(app.join("ios/Flutter/ephemeral")).unwrap();
        fs::create_dir_all(app.join("macos/Pods")).unwrap();
        fs::create_dir_all(app.join("macos/Flutter/ephemeral")).unwrap();
        fs::create_dir_all(app.join("linux/flutter/ephemeral")).unwrap();
        fs::create_dir_all(app.join("windows/flutter/ephemeral")).unwrap();
        fs::create_dir_all(app.join("android/.gradle")).unwrap();
        fs::create_dir_all(app.join("android/build")).unwrap();
        fs::create_dir_all(app.join("android/app/build")).unwrap();
        fs::create_dir_all(app.join("android/app/.cxx")).unwrap();
        fs::create_dir_all(app.join("lib")).unwrap();
        fs::write(app.join("pubspec.yaml"), "name: my_flutter_app\n").unwrap();

        // Generic folder without pubspec.yaml must NOT be matched
        let unrelated = tmp.path().join("random_docs");
        fs::create_dir_all(unrelated.join("build")).unwrap();
        fs::create_dir_all(unrelated.join(".git/objects/pack")).unwrap();
        fs::write(unrelated.join("kali.vdi"), b"vm disk").unwrap();

        // Flutter SDK installation must NOT be matched
        let sdk = tmp.path().join("flutter_sdk");
        fs::create_dir_all(sdk.join("bin")).unwrap();
        fs::write(sdk.join("bin/flutter"), b"#!/bin/sh").unwrap();
        fs::create_dir_all(sdk.join("packages/flutter/build")).unwrap();
        fs::write(sdk.join("packages/flutter/pubspec.yaml"), "name: flutter\n").unwrap();

        let ctx = test_context(tmp.path().to_path_buf());
        let found = detect_flutter_builds(&ctx);

        for expected in [
            "build",
            ".dart_tool",
            "ios/Pods",
            "ios/.symlinks",
            "ios/Flutter/ephemeral",
            "macos/Pods",
            "macos/Flutter/ephemeral",
            "linux/flutter/ephemeral",
            "windows/flutter/ephemeral",
            "android/.gradle",
            "android/build",
            "android/app/build",
            "android/app/.cxx",
        ] {
            assert!(
                found.contains(&app.join(expected)),
                "expected Flutter artifact {expected} to be detected"
            );
        }
        assert!(!found.contains(&app.join("lib")));
        assert!(!found.contains(&unrelated.join("build")));
        assert!(!found.contains(&unrelated.join(".git/objects/pack")));
        assert!(!found.contains(&unrelated.join("kali.vdi")));
        assert!(!found.contains(&sdk.join("packages/flutter/build")));
    }

    #[test]
    fn detects_flutter_global_caches() {
        let tmp = tempdir().unwrap();
        let ctx = test_context(tmp.path().to_path_buf());
        fs::create_dir_all(ctx.home.join(".pub-cache")).unwrap();
        fs::create_dir_all(ctx.home.join(".dartServer")).unwrap();
        fs::create_dir_all(ctx.home.join("Library/Caches/dart-pub")).unwrap();

        let found = detect_flutter_cache(&ctx);
        assert!(found.contains(&ctx.home.join(".pub-cache")));
        assert!(found.contains(&ctx.home.join(".dartServer")));
        assert!(found.contains(&ctx.home.join("Library/Caches/dart-pub")));
    }

    #[test]
    fn detects_react_native_builds_and_caches_safely() {
        let tmp = tempdir().unwrap();
        let ctx = test_context(tmp.path().to_path_buf());

        let rn = tmp.path().join("rn_app");
        fs::create_dir_all(rn.join("android/app/build")).unwrap();
        fs::create_dir_all(rn.join("android/build")).unwrap();
        fs::create_dir_all(rn.join("android/.gradle")).unwrap();
        fs::create_dir_all(rn.join("android/app/.cxx")).unwrap();
        fs::create_dir_all(rn.join("ios/Pods")).unwrap();
        fs::create_dir_all(rn.join("ios/build")).unwrap();
        fs::create_dir_all(rn.join(".expo")).unwrap();
        fs::create_dir_all(rn.join(".metro-cache")).unwrap();
        fs::create_dir_all(rn.join("node_modules/.cache")).unwrap();
        fs::write(
            rn.join("package.json"),
            r#"{"dependencies":{"react-native":"0.76.0","expo":"52.0.0"}}"#,
        )
        .unwrap();

        // Generic folder with android/build but no package.json must NOT be matched
        let unrelated = tmp.path().join("plain_folder");
        fs::create_dir_all(unrelated.join("android/build")).unwrap();

        let found = detect_react_native_builds(&ctx);
        for expected in [
            "android/app/build",
            "android/build",
            "android/.gradle",
            "android/app/.cxx",
            "ios/Pods",
            "ios/build",
            ".expo",
            ".metro-cache",
            "node_modules/.cache",
        ] {
            assert!(
                found.contains(&rn.join(expected)),
                "expected RN artifact {expected} to be detected"
            );
        }
        assert!(!found.contains(&unrelated.join("android/build")));

        // Global caches: keep ~/.expo/state.json untouched, detect cache subdirs & temp metro cache
        fs::create_dir_all(ctx.home.join(".expo/ios-simulator-app-cache")).unwrap();
        fs::write(ctx.home.join(".expo/state.json"), b"{}").unwrap();
        fs::create_dir_all(ctx.home.join("Library/Caches/Expo")).unwrap();
        fs::create_dir_all(ctx.temp.join("metro-cache-123")).unwrap();

        let caches = detect_react_native_cache(&ctx);
        assert!(caches.contains(&ctx.home.join(".expo/ios-simulator-app-cache")));
        assert!(caches.contains(&ctx.home.join("Library/Caches/Expo")));
        assert!(caches.contains(&ctx.temp.join("metro-cache-123")));
        assert!(!caches.contains(&ctx.home.join(".expo")));
        assert!(!caches.contains(&ctx.home.join(".expo/state.json")));
    }

    #[test]
    fn detects_electron_builds_and_caches_without_false_positives() {
        let tmp = tempdir().unwrap();
        let ctx = test_context(tmp.path().to_path_buf());

        let app = tmp.path().join("desktop_app");
        fs::create_dir_all(app.join("dist")).unwrap();
        fs::create_dir_all(app.join("out")).unwrap();
        fs::create_dir_all(app.join("release")).unwrap();
        fs::create_dir_all(app.join("build")).unwrap();
        fs::create_dir_all(app.join(".webpack")).unwrap();
        fs::create_dir_all(app.join(".vite")).unwrap();
        fs::write(
            app.join("package.json"),
            r#"{"devDependencies":{"electron":"33.0.0","electron-builder":"25.0.0"}}"#,
        )
        .unwrap();

        // Package inside node_modules must NOT be matched as an Electron project
        let nested_pkg = app.join("node_modules/electron");
        fs::create_dir_all(nested_pkg.join("dist")).unwrap();
        fs::write(nested_pkg.join("package.json"), r#"{"name":"electron"}"#).unwrap();

        // Non-electron Node project must NOT be matched by Electron detector
        let non_electron = tmp.path().join("plain_node");
        fs::create_dir_all(non_electron.join("dist")).unwrap();
        fs::write(
            non_electron.join("package.json"),
            r#"{"dependencies":{"lodash":"4.17.21"}}"#,
        )
        .unwrap();

        let found = detect_electron_builds(&ctx);
        for expected in ["dist", "out", "release", "build", ".webpack", ".vite"] {
            assert!(
                found.contains(&app.join(expected)),
                "expected Electron artifact {expected} to be detected"
            );
        }
        assert!(!found.contains(&nested_pkg.join("dist")));
        assert!(!found.contains(&non_electron.join("dist")));

        fs::create_dir_all(ctx.home.join("Library/Caches/electron")).unwrap();
        fs::create_dir_all(ctx.home.join("Library/Caches/electron-builder")).unwrap();
        let caches = detect_electron_cache(&ctx);
        assert!(caches.contains(&ctx.home.join("Library/Caches/electron")));
        assert!(caches.contains(&ctx.home.join("Library/Caches/electron-builder")));
    }

    #[test]
    fn generic_build_dir_without_project_markers_is_never_matched() {
        let tmp = tempdir().unwrap();
        let ctx = test_context(tmp.path().to_path_buf());

        let generic = tmp.path().join("app");
        fs::create_dir_all(generic.join("build")).unwrap();
        fs::create_dir_all(generic.join("dist")).unwrap();
        fs::create_dir_all(generic.join("bin")).unwrap();
        fs::create_dir_all(generic.join("obj")).unwrap();

        assert!(detect_android_builds(&ctx).is_empty());
        assert!(detect_flutter_builds(&ctx).is_empty());
        assert!(detect_react_native_builds(&ctx).is_empty());
        assert!(detect_electron_builds(&ctx).is_empty());
        assert!(detect_dotnet_builds(&ctx).is_empty());
        assert!(detect_web_project_builds(&ctx).is_empty());
    }

    #[test]
    fn detects_dotnet_python_cargo_go_js_composer_and_aab_artifacts() {
        let tmp = tempdir().unwrap();
        let ctx = test_context(tmp.path().to_path_buf());

        // .NET
        let dotnet = tmp.path().join("my_api");
        fs::create_dir_all(dotnet.join("bin")).unwrap();
        fs::create_dir_all(dotnet.join("obj")).unwrap();
        fs::write(dotnet.join("MyApi.csproj"), "<Project />").unwrap();
        let dotnet_found = detect_dotnet_builds(&ctx);
        assert!(dotnet_found.contains(&dotnet.join("bin")));
        assert!(dotnet_found.contains(&dotnet.join("obj")));

        // Cargo cache (never ~/.cargo/bin)
        fs::create_dir_all(ctx.home.join(".cargo/registry/cache")).unwrap();
        fs::create_dir_all(ctx.home.join(".cargo/bin")).unwrap();
        let cargo_caches = detect_cargo_cache(&ctx);
        assert!(cargo_caches.contains(&ctx.home.join(".cargo/registry/cache")));
        assert!(!cargo_caches.contains(&ctx.home.join(".cargo/bin")));

        // JS package caches
        fs::create_dir_all(ctx.home.join(".npm/_cacache")).unwrap();
        fs::create_dir_all(ctx.home.join(".bun/install/cache")).unwrap();
        let js_caches = detect_js_package_caches(&ctx);
        assert!(js_caches.contains(&ctx.home.join(".npm/_cacache")));
        assert!(js_caches.contains(&ctx.home.join(".bun/install/cache")));

        // Go cache
        fs::create_dir_all(ctx.home.join("Library/Caches/go-build")).unwrap();
        fs::create_dir_all(ctx.home.join("go/pkg/mod/cache")).unwrap();
        let go_caches = detect_go_cache(&ctx);
        assert!(go_caches.contains(&ctx.home.join("Library/Caches/go-build")));
        assert!(go_caches.contains(&ctx.home.join("go/pkg/mod/cache")));

        // Python tool & package caches
        let py = tmp.path().join("py_app");
        fs::create_dir_all(py.join(".pytest_cache")).unwrap();
        fs::create_dir_all(py.join(".ruff_cache")).unwrap();
        let py_found = detect_python_artifacts(&ctx);
        assert!(py_found.contains(&py.join(".pytest_cache")));
        assert!(py_found.contains(&py.join(".ruff_cache")));

        fs::create_dir_all(ctx.home.join("Library/Caches/pip")).unwrap();
        fs::create_dir_all(ctx.home.join("Library/Caches/uv")).unwrap();
        let py_pkg = detect_python_pkg_cache(&ctx);
        assert!(py_pkg.contains(&ctx.home.join("Library/Caches/pip")));
        assert!(py_pkg.contains(&ctx.home.join("Library/Caches/uv")));

        // Composer cache
        fs::create_dir_all(ctx.home.join("Library/Caches/composer")).unwrap();
        assert!(detect_composer_cache(&ctx).contains(&ctx.home.join("Library/Caches/composer")));

        // Android .apk and .aab
        fs::write(tmp.path().join("intermediary-bundle.aab"), b"aab").unwrap();
        fs::write(tmp.path().join("app-debug.apk"), b"apk").unwrap();
        let apks = detect_apk_artifacts(&ctx);
        assert!(apks.contains(&tmp.path().join("intermediary-bundle.aab")));
        assert!(apks.contains(&tmp.path().join("app-debug.apk")));
    }
}
