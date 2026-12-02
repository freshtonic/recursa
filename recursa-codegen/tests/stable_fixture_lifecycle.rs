mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[test]
fn cargo_clean_rebuilds_only_the_exact_stable_fixture_package() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace = manifest_dir
        .parent()
        .expect("recursa-codegen belongs to the workspace root");
    let fixture = workspace.join("target/generated-fixtures/package-clean/package");
    let target = fixture.join("target");
    scaffold_workspace(&fixture);

    for package in ["foo-bar", "foo-bar-helper", "fixture-dependency"] {
        support::clean_downstream_package(&fixture, package, &target);
    }
    let initial = cargo(&fixture, &target, ["build", "--workspace"]);
    assert_success(&initial, "initial three-package fixture build");

    let own_metadata = one_metadata(&target, "foo-bar", "foo_bar");
    let helper_metadata = one_metadata(&target, "foo-bar-helper", "foo_bar_helper");
    let dependency_metadata = one_metadata(&target, "fixture-dependency", "fixture_dependency");
    let own_incremental = prefixed(&target.join("debug/incremental"), "foo_bar-");
    let own_build = unit_directories(&target, "foo-bar");
    assert!(
        !own_incremental.is_empty(),
        "foo-bar produced no incremental state"
    );
    assert!(
        own_build.iter().any(|path| generation_exists(path)),
        "foo-bar build script published no generated state",
    );

    let mut permissions = fs::metadata(&own_metadata)
        .expect("read foo-bar metadata permissions")
        .permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&own_metadata, permissions).expect("make foo-bar metadata read-only");

    support::clean_downstream_package(&fixture, "foo-bar", &target);

    assert!(
        !own_metadata.exists(),
        "foo-bar metadata survived Cargo clean"
    );
    assert!(
        own_incremental.iter().all(|path| !path.exists()),
        "foo-bar incremental state survived Cargo clean",
    );
    assert!(
        own_build.iter().all(|path| !path.exists()),
        "foo-bar build publication survived Cargo clean",
    );
    assert!(
        helper_metadata.exists(),
        "foo-bar-helper artifacts were removed"
    );
    assert!(
        dependency_metadata.exists(),
        "foo-bar dependency artifacts were removed",
    );

    fs::write(
        fixture.join("foo-bar/src/lib.rs"),
        "pub fn value() -> u8 { 2 }\n#[test]\nfn rebuilt_value_is_current() { assert_eq!(value(), 2); }\n",
    )
    .expect("change foo-bar authored source");
    let rebuilt = cargo(&fixture, &target, ["test", "-p", "foo-bar"]);
    assert_success(&rebuilt, "changed foo-bar rebuild");
    assert!(
        !metadata(&target, "foo-bar", "foo_bar").is_empty(),
        "foo-bar metadata was not rebuilt",
    );
    assert!(
        !prefixed(&target.join("debug/incremental"), "foo_bar-").is_empty(),
        "foo-bar incremental state was not rebuilt",
    );
    assert!(
        unit_directories(&target, "foo-bar")
            .iter()
            .any(|path| generation_exists(path)),
        "foo-bar generated publication was not rebuilt",
    );
    assert!(
        helper_metadata.exists(),
        "helper artifacts did not survive rebuild"
    );
    assert!(
        dependency_metadata.exists(),
        "dependency artifacts did not survive rebuild",
    );
}

fn scaffold_workspace(root: &Path) {
    for package in ["foo-bar", "foo-bar-helper", "fixture-dependency"] {
        fs::create_dir_all(root.join(package).join("src"))
            .expect("create package source directory");
    }
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = [\"foo-bar\", \"foo-bar-helper\", \"fixture-dependency\"]\nresolver = \"3\"\n[profile.dev]\nincremental = true\n[profile.test]\nincremental = true\n",
    )
    .expect("write lifecycle workspace manifest");
    fs::write(
        root.join("foo-bar/Cargo.toml"),
        "[package]\nname = \"foo-bar\"\nversion = \"0.0.0\"\nedition = \"2024\"\nbuild = \"build.rs\"\n[dependencies]\nfixture-dependency = { path = \"../fixture-dependency\" }\n",
    )
    .expect("write foo-bar manifest");
    fs::write(
        root.join("foo-bar/build.rs"),
        "fn main() { let out = std::path::PathBuf::from(std::env::var_os(\"OUT_DIR\").unwrap()).join(\"recursa-generations\"); std::fs::create_dir_all(&out).unwrap(); std::fs::write(out.join(\"owned\"), \"generated\").unwrap(); }\n",
    )
    .expect("write foo-bar build script");
    fs::write(
        root.join("foo-bar/src/lib.rs"),
        "pub fn value() -> u8 { fixture_dependency::value() }\n",
    )
    .expect("write foo-bar source");
    fs::write(
        root.join("foo-bar-helper/Cargo.toml"),
        "[package]\nname = \"foo-bar-helper\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    )
    .expect("write foo-bar-helper manifest");
    fs::write(
        root.join("foo-bar-helper/src/lib.rs"),
        "pub fn helper() -> u8 { 7 }\n",
    )
    .expect("write foo-bar-helper source");
    fs::write(
        root.join("fixture-dependency/Cargo.toml"),
        "[package]\nname = \"fixture-dependency\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    )
    .expect("write fixture-dependency manifest");
    fs::write(
        root.join("fixture-dependency/src/lib.rs"),
        "pub fn value() -> u8 { 1 }\n",
    )
    .expect("write fixture-dependency source");
}

fn cargo<const N: usize>(root: &Path, target: &Path, arguments: [&str; N]) -> Output {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(cargo);
    command
        .args(arguments)
        .arg("--offline")
        .arg("--quiet")
        .arg("--manifest-path")
        .arg(root.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(target)
        .env("CARGO_INCREMENTAL", "1")
        .env("CARGO_PROFILE_DEV_INCREMENTAL", "true")
        .env("CARGO_PROFILE_TEST_INCREMENTAL", "true")
        .env("RUSTC_WRAPPER", "")
        .env("RUSTC_WORKSPACE_WRAPPER", "");
    command.output().expect("run lifecycle fixture Cargo")
}

fn assert_success(output: &Output, operation: &str) {
    assert!(
        output.status.success(),
        "{operation} failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

/// The `.rmeta` files of one package's library in either Cargo target layout:
/// `debug/deps/lib<crate>-<hash>.rmeta` (older Cargo) or
/// `debug/build/<package>/<hash>/out/lib<crate>-<hash>.rmeta` (newer Cargo, such as 1.100).
fn metadata(target: &Path, package: &str, crate_name: &str) -> Vec<PathBuf> {
    let prefix = format!("lib{crate_name}-");
    let mut roots = vec![target.join("debug/deps")];
    roots.extend(
        new_layout_units(target, package)
            .into_iter()
            .map(|unit| unit.join("out")),
    );
    roots
        .iter()
        .flat_map(|root| prefixed(root, &prefix))
        .filter(|path| path.to_string_lossy().ends_with(".rmeta"))
        .collect()
}

fn one_metadata(target: &Path, package: &str, crate_name: &str) -> PathBuf {
    metadata(target, package, crate_name)
        .into_iter()
        .next()
        .unwrap_or_else(|| {
            panic!(
                "missing artifact lib{crate_name}-*.rmeta for {package} below {}",
                target.display()
            )
        })
}

/// The build unit directories of one package in either Cargo target layout:
/// `debug/build/<package>-<hash>` (older Cargo) or
/// `debug/build/<package>/<hash>` (newer Cargo, such as 1.100).
fn unit_directories(target: &Path, package: &str) -> Vec<PathBuf> {
    let prefix = format!("{package}-");
    // A bare prefix match would also take `<package>-helper` (a package directory in the newer
    // layout), so an older-layout unit must end in the hexadecimal hash.
    let mut units: Vec<PathBuf> = prefixed(&target.join("debug/build"), &prefix)
        .into_iter()
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_prefix(&prefix))
                .is_some_and(|hash| !hash.is_empty() && hash.chars().all(|c| c.is_ascii_hexdigit()))
        })
        .collect();
    units.extend(new_layout_units(target, package));
    units
}

fn new_layout_units(target: &Path, package: &str) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(target.join("debug/build").join(package)) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect()
}

fn prefixed(root: &Path, prefix: &str) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(prefix))
        .map(|entry| entry.path())
        .collect()
}

fn generation_exists(build: &Path) -> bool {
    build.join("out/recursa-generations/owned").is_file()
}
