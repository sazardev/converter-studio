//! Contract tests against the real pinned `pretty-converter` binary.
//!
//! Run `make engine` (or set `PRETTY_CONVERTER_BIN`) before these tests. When
//! no binary is available locally the tests skip with a message; CI builds the
//! pinned engine first and sets `CI_REQUIRE_ENGINE=1` to make skips fail.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use cs_domain::project::Project;
use cs_engine::{
    AnalyzeOptions, CancelFlag, ConvertRequest, Engine, Format, FormatRequest,
    themes::builtin_themes,
};
use std::path::Path;

fn engine() -> Option<Engine> {
    match Engine::discover(None) {
        Ok(engine) => Some(engine),
        Err(err) => {
            if std::env::var("CI_REQUIRE_ENGINE").ok().as_deref() == Some("1") {
                panic!("engine contract tests require the binary: {err}");
            }
            eprintln!("contract: skipping (engine unavailable: {err})");
            None
        },
    }
}

fn pinned_version() -> String {
    let raw =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ENGINE_VERSION"))
            .expect("ENGINE_VERSION");
    raw.lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .unwrap_or("v0.12.1")
        .trim_start_matches('v')
        .to_owned()
}

fn scaffold(engine: &Engine, dir: &Path) -> Project {
    let cancel = CancelFlag::new();
    let init = engine
        .init_project(dir, "Contract Book", "Tester", "modern", &cancel)
        .expect("init project");
    assert_eq!(init.source, "book");
    Project::open(dir).expect("open project")
}

#[test]
fn reports_pinned_version() {
    let Some(engine) = engine() else { return };
    let version = engine.version().expect("version");
    assert_eq!(
        version,
        pinned_version(),
        "engine version drifted from ENGINE_VERSION"
    );
}

#[test]
fn theme_list_matches_static_catalog_descriptions() {
    let Some(engine) = engine() else { return };
    let dir = tempfile::tempdir().unwrap();
    let cancel = CancelFlag::new();
    let list = engine.theme_list(dir.path(), &cancel).expect("theme list");
    let catalog = builtin_themes();
    let expected_names: Vec<&str> = catalog.iter().map(|t| t.name.as_str()).collect();
    let actual_names: Vec<&str> = list.builtin.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(actual_names, expected_names);
    for (actual, expected) in list.builtin.iter().zip(catalog.iter()) {
        assert_eq!(
            actual.description, expected.description,
            "description for {}",
            actual.name
        );
    }
    assert!(list.custom.is_empty());
}

#[test]
fn check_and_analyze_contract() {
    let Some(engine) = engine() else { return };
    let dir = tempfile::tempdir().unwrap();
    let project = scaffold(&engine, dir.path());
    let cancel = CancelFlag::new();

    let check = engine.check(&project, false, &cancel).expect("check");
    assert!(check.files.len() >= 3);
    assert_eq!(check.errors, 0);
    assert_eq!(check.passed, check.files.len());

    let report = engine
        .analyze(&project, &AnalyzeOptions::default(), &cancel)
        .expect("analyze");
    assert_eq!(report.documents, 3);
    assert_eq!(report.errors, 0);
    assert!(report.issues.iter().all(|issue| !issue.severity.is_empty()));
}

#[test]
fn format_txt_contract() {
    let Some(engine) = engine() else { return };
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("notes.txt");
    std::fs::write(
        &input,
        "Chapter One\n\nHello from plain text.\n\n- item a\n- item b\n\nChapter Two\n\nMore prose.\n",
    )
    .unwrap();
    let out_dir = dir.path().join("formatted");
    let cancel = CancelFlag::new();
    let result = engine
        .format_text(
            &FormatRequest {
                input,
                out_dir: out_dir.clone(),
                title: "Formatted".to_owned(),
                author: "Tester".to_owned(),
                force: false,
                verify: false,
            },
            dir.path(),
            &cancel,
        )
        .expect("format");
    assert!(!result.documents.is_empty());
    assert_eq!(result.out_dir, out_dir.to_string_lossy());
    assert!(out_dir.join("go-pretty-converter.yml").is_file());
    for doc in &result.documents {
        let written = out_dir.join("book").join(&doc.filename);
        assert!(written.is_file(), "missing {}", written.display());
    }
}

#[test]
fn converts_epub_without_chrome_and_reports_json() {
    let Some(engine) = engine() else { return };
    let dir = tempfile::tempdir().unwrap();
    let project = scaffold(&engine, dir.path());
    let cancel = CancelFlag::new();
    let request = ConvertRequest {
        formats: vec![Format::Epub],
        output: Some("dist/book.pdf".to_owned()),
        title: Some("Contract Book".to_owned()),
        theme: Some("modern".to_owned()),
        ..ConvertRequest::default()
    };

    let outcome = engine
        .convert(&project, &request, &cancel, None)
        .expect("convert");
    assert!(!outcome.cancelled);
    assert_eq!(outcome.outputs.len(), 1);
    let epub = &outcome.outputs[0];
    assert_eq!(epub.format, Format::Epub);
    let expected = std::fs::canonicalize(dir.path())
        .expect("canonical temp dir")
        .join("dist/book.epub");
    assert_eq!(epub.output_path, expected);
    let result = epub.result.as_ref().expect("epub should succeed");
    assert!(result.documents >= 1);
    assert_eq!(result.outputs.len(), 1);
    assert_eq!(result.outputs[0].format, "epub");
    assert!(result.outputs[0].size_bytes > 0);
    assert!(epub.output_path.is_file());
}

#[test]
fn failed_conversion_surfaces_engine_error() {
    let Some(engine) = engine() else { return };
    let dir = tempfile::tempdir().unwrap();
    let project = scaffold(&engine, dir.path());
    // Break the config by pointing at a missing source directory.
    std::fs::write(
        project.root().join("go-pretty-converter.yml"),
        "title: Broken\nsource: does-not-exist\n",
    )
    .unwrap();
    let project = Project::open(dir.path()).unwrap();
    let cancel = CancelFlag::new();
    let request = ConvertRequest {
        formats: vec![Format::Epub],
        output: Some("out.epub".to_owned()),
        ..ConvertRequest::default()
    };
    let outcome = engine
        .convert(&project, &request, &cancel, None)
        .expect("orchestration");
    let failure = outcome.outputs[0].result.as_ref().unwrap_err();
    assert!(!failure.is_empty(), "expected an error message");
}

#[test]
fn custom_theme_scaffold_contract() {
    let Some(engine) = engine() else { return };
    let dir = tempfile::tempdir().unwrap();
    let project = scaffold(&engine, dir.path());
    let cancel = CancelFlag::new();
    engine
        .theme_new(project.root(), "brand", "modern", false, &cancel)
        .expect("theme new");
    assert!(project.root().join("themes/brand.theme.yml").is_file());
    let list = engine
        .theme_list(project.root(), &cancel)
        .expect("theme list");
    assert!(list.custom.iter().any(|t| t.name == "brand" && !t.global));
    let css = engine
        .theme_show(project.root(), "modern", &cancel)
        .expect("theme show");
    assert!(css.contains(':') && css.len() > 100);
}
