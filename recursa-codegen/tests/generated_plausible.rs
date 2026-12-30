//! `derives(Plausible)` proves itself in downstream crates: each sampled tree makes sense in its
//! context, and its rendering parses back to the same tree.
//!
//! The crates enable the `plausible` feature, which excludes the `arbitrary` feature of the
//! workspace, so they are a workspace of their own.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

/// Samples a value, checks it, and parses its rendering back.
const VALUE_SAMPLE: &str = r#"
fn sample(bytes: &[u8], mut home: Home<'_>, check: impl FnOnce(&Script<'_>)) -> bool {
    let sampled: Result<Script<'_>> = Unstructured::new(bytes).arbitrary_in(&mut home);
    let Ok(script) = sampled else { return false };
    check(&script);
    let source = script.render();
    let lexed = home::lex(&source);
    let mut input = lexed.input();
    let parsed = Script::parse(&mut input).unwrap_or_else(|error| panic!("{source}: {error}"));
    assert!(input.is_eof(), "{source}");
    assert_eq!(parsed.into_ast(), script, "{source}");
    true
}
"#;

/// The same in an arena. The context of each sampler is then the arena with the home.
const ARENA_SAMPLE: &str = r#"
pub type Context<'tree, 'home> = recursa::InArena<'tree, Home<'home>>;

fn sample(bytes: &[u8], home: Home<'_>, check: impl FnOnce(&Script<'_>)) -> bool {
    let arena = bumpalo::Bump::new();
    let mut context = recursa::InArena::new(&arena, home);
    let sampled: Result<Script<'_>> = Unstructured::new(bytes).arbitrary_in(&mut context);
    let Ok(script) = sampled else { return false };
    check(&script);
    let source = script.render();
    let lexed = home::lex(&source);
    let mut input = lexed.input();
    let parsed = Script::parse(&mut input).unwrap_or_else(|error| panic!("{source}: {error}"));
    assert!(input.is_eof(), "{source}");
    assert_eq!(parsed.ast(), &script, "{source}");
    true
}
"#;

/// Samples a grammar that names no context, and that has restricted expressions.
const RESTRICTED_MAIN: &str = r#"pub mod restricted;

use recursa::Pretty;
use recursa::plausible::{Plausible, Unstructured, UnstructuredExt};

fn every_context<'a, T: Plausible<'a, ()> + Plausible<'a, str>>() {}

fn main() {
    every_context::<restricted::Do<'_>>();
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let mut samples = 0;
    for _ in 0..2_000 {
        let mut bytes = Vec::new();
        for _ in 0..8 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            bytes.extend(state.to_le_bytes());
        }
        let sampled = Unstructured::new(&bytes).arbitrary_in::<restricted::Do<'_>, _>(&mut ());
        let Ok(value) = sampled else { continue };
        let source = value.render();
        let lexed = restricted::lex(&source);
        let mut input = lexed.input();
        let parsed = restricted::Do::parse(&mut input)
            .unwrap_or_else(|error| panic!("{source:?} parses: {error}"));
        assert!(input.is_eof(), "{source:?}");
        assert_eq!(parsed.render(), source);
        samples += 1;
    }
    assert!(samples > 1_000, "only {samples} samples");
    println!("plausible-ok");
}
"#;

#[test]
fn a_sampled_tree_makes_sense_in_its_context_and_parses_back() {
    let workspace = tempfile::tempdir().expect("temporary workspace");
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let read = |path: &str| {
        fs::read_to_string(tests.join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
    };
    let grammar = read("plausible/home.rs");
    let main = read("plausible/main.rs");
    // The value form names the context itself, where the arena form names an `InArena`.
    let value_context = |source: &str| {
        source
            .replace("crate::Context<'_, '_>", "Home<'_>")
            .replace("Context<'tree, '_>", "Home<'_>")
    };
    write_member(
        &workspace,
        "value",
        "home",
        &value_context(&grammar),
        &(value_context(&main) + VALUE_SAMPLE),
    );
    write_member(
        &workspace,
        "arena",
        "home",
        &replace(
            &grammar,
            "    module = crate::home,",
            "    module = crate::home,\n    arena_ast,",
        ),
        &(main + ARENA_SAMPLE),
    );
    write_member(
        &workspace,
        "restricted",
        "restricted",
        &replace(
            &read("source-analysis/restricted/grammar.rs"),
            "    keyword_matching = sensitive,\n}",
            "    keyword_matching = sensitive,\n    derives(Pretty, Plausible),\n}",
        ),
        RESTRICTED_MAIN,
    );
    fs::write(
        workspace.path().join("Cargo.toml"),
        "[workspace]\nresolver = \"3\"\nmembers = [\"value\", \"arena\", \"restricted\"]\n",
    )
    .expect("write the workspace manifest");

    for member in ["value", "arena", "restricted"] {
        let output = cargo(&workspace, &["run", "--quiet", "--package", member]);
        assert_success(member, &output);
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "plausible-ok"
        );
    }
}

/// Replaces text that the source must have.
fn replace(source: &str, from: &str, to: &str) -> String {
    let replaced = source.replace(from, to);
    assert_ne!(replaced, source, "the fixture has {from:?}");
    replaced
}

/// Writes one crate of the workspace.
fn write_member(workspace: &TempDir, name: &str, module: &str, grammar: &str, main: &str) {
    let recursa = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("recursa-codegen belongs to the workspace root");
    let member = workspace.path().join(name);
    let source = member.join("src");
    fs::create_dir_all(&source).expect("create the source directory");
    fs::write(
        member.join("Cargo.toml"),
        format!(
            r#"[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
rust-version = "1.88"
build = "build.rs"

[dependencies]
bumpalo = "3.20"
recursa = {{ path = {:?}, features = ["plausible"] }}

[build-dependencies]
recursa-codegen = {{ path = {:?} }}
"#,
            recursa.join("recursa"),
            recursa.join("recursa-codegen"),
        ),
    )
    .expect("write the manifest");
    fs::write(
        member.join("build.rs"),
        format!(
            "fn main() -> Result<(), recursa_codegen::GenerateError> {{\n    \
             recursa_codegen::generate(\"src/{module}.rs\")?;\n    Ok(())\n}}\n"
        ),
    )
    .expect("write the build script");
    fs::write(source.join(format!("{module}.rs")), grammar).expect("write the grammar");
    fs::write(source.join("main.rs"), main).expect("write the program");
}

/// Runs Cargo in the workspace. It can use the network, because no other test of this repository
/// downloads the `plausible` crate.
fn cargo(workspace: &TempDir, arguments: &[&str]) -> Output {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args(arguments)
        .current_dir(workspace.path())
        .env_remove("RECURSA_GENERATION")
        .env_remove("RECURSA_DEBUG_DIR")
        .env("CARGO_TERM_COLOR", "never")
        .env("CARGO_PROFILE_DEV_DEBUG", "0")
        .env("CARGO_INCREMENTAL", "0")
        .env("CARGO_TARGET_DIR", workspace.path().join("target"))
        .output()
        .expect("run Cargo")
}

/// Asserts that one Cargo command succeeded.
fn assert_success(member: &str, output: &Output) {
    assert!(
        output.status.success(),
        "`{member}` failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}
