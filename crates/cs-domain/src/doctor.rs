//! Workspace Doctor: read-only diagnosis of settings, notebook files, document
//! metadata and treatments, paired with small, safe auto-adjustments.

use std::collections::BTreeMap;
use std::path::Path;

use crate::drafts::DraftStore;
use crate::frontmatter::{
    DocumentId, Frontmatter, humanize_title, split_source, update_frontmatter,
};
use crate::project::Project;
use crate::settings::Settings;
use crate::{DomainError, io_err};

/// Severity of a doctor finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
    Info,
    Ok,
}

/// Safe adjustment identifiers. Settings mutations are applied to [`Settings`];
/// project fixes touch only app-managed metadata or repair document IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FixId {
    CreateConfig,
    CreateSourceDir,
    RenumberIds,
    DiscardDrafts,
    ClearEnginePath,
    ClearChromePath,
    ClearCalibrePath,
    CleanRecentProjects,
    ResetAppTheme,
    RedetectEngine,
}

/// Problem description. UI layers map variants to localized copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindingKind {
    EngineMissing,
    EngineOverrideMissing { path: String },
    ChromeOverrideMissing { path: String },
    CalibreOverrideMissing { path: String },
    RecentMissing { count: usize },
    OmarchyMissing,
    AppThemeMissing { theme: String },
    ConfigMissing,
    SourceMissing { path: String },
    NoDocuments,
    DocumentParseError { file: String, message: String },
    InvalidDocumentId { file: String, id: String },
    DuplicateDocumentIds { id: String, files: Vec<String> },
    DraftsPending { count: usize },
}

/// One doctor check result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: FindingKind,
    pub severity: Severity,
    pub fix: Option<FixId>,
}

/// Inputs required to diagnose a workspace.
#[derive(Debug, Clone)]
pub struct DoctorOptions<'a> {
    pub settings: &'a Settings,
    pub project: Option<&'a Project>,
    pub engine_available: bool,
    pub omarchy_available: bool,
    pub theme_available: bool,
}

/// Run every check and return findings ordered by severity (errors first).
pub fn diagnose(options: &DoctorOptions<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    let settings = options.settings;

    if !options.engine_available {
        findings.push(Finding {
            kind: FindingKind::EngineMissing,
            severity: Severity::Error,
            fix: Some(FixId::RedetectEngine),
        });
    }
    if let Some(path) = missing_override(&settings.engine_path) {
        findings.push(Finding {
            kind: FindingKind::EngineOverrideMissing { path },
            severity: Severity::Warning,
            fix: Some(FixId::ClearEnginePath),
        });
    }
    if let Some(path) = missing_override(&settings.chrome_path) {
        findings.push(Finding {
            kind: FindingKind::ChromeOverrideMissing { path },
            severity: Severity::Warning,
            fix: Some(FixId::ClearChromePath),
        });
    }
    if let Some(path) = missing_override(&settings.calibre_path) {
        findings.push(Finding {
            kind: FindingKind::CalibreOverrideMissing { path },
            severity: Severity::Warning,
            fix: Some(FixId::ClearCalibrePath),
        });
    }

    let missing_recent = settings
        .recent_projects
        .iter()
        .filter(|path| !path.is_dir())
        .count();
    if missing_recent > 0 {
        findings.push(Finding {
            kind: FindingKind::RecentMissing {
                count: missing_recent,
            },
            severity: Severity::Warning,
            fix: Some(FixId::CleanRecentProjects),
        });
    }

    if settings.app_theme == "omarchy" && !options.omarchy_available {
        findings.push(Finding {
            kind: FindingKind::OmarchyMissing,
            severity: Severity::Warning,
            fix: Some(FixId::ResetAppTheme),
        });
    } else if !options.theme_available {
        findings.push(Finding {
            kind: FindingKind::AppThemeMissing {
                theme: settings.app_theme.clone(),
            },
            severity: Severity::Warning,
            fix: Some(FixId::ResetAppTheme),
        });
    }

    if let Some(project) = options.project {
        diagnose_project(project, &mut findings);
    }

    findings.sort_by_key(|finding| finding.severity);
    findings
}

fn missing_override(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || Path::new(trimmed).exists() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

fn diagnose_project(project: &Project, findings: &mut Vec<Finding>) {
    if !project.config_path().exists() {
        findings.push(Finding {
            kind: FindingKind::ConfigMissing,
            severity: Severity::Warning,
            fix: Some(FixId::CreateConfig),
        });
    }
    let source = project.source_dir();
    if !source.is_dir() {
        findings.push(Finding {
            kind: FindingKind::SourceMissing {
                path: source.display().to_string(),
            },
            severity: Severity::Warning,
            fix: Some(FixId::CreateSourceDir),
        });
        return;
    }

    match project.list_documents() {
        Ok(docs) => {
            if docs.is_empty() {
                findings.push(Finding {
                    kind: FindingKind::NoDocuments,
                    severity: Severity::Info,
                    fix: None,
                });
            }
            let mut ids: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for doc in &docs {
                let file = relative_display(project, &doc.path);
                if let Some(message) = &doc.parse_error {
                    findings.push(Finding {
                        kind: FindingKind::DocumentParseError {
                            file,
                            message: message.clone(),
                        },
                        severity: Severity::Error,
                        fix: None,
                    });
                    continue;
                }
                if !doc.auto
                    && let Ok(raw) = std::fs::read_to_string(&doc.path)
                    && let Ok(split) = split_source(&raw)
                    && let Some(frontmatter) = split.frontmatter
                    && frontmatter.doc_id().is_none()
                {
                    findings.push(Finding {
                        kind: FindingKind::InvalidDocumentId {
                            file: file.clone(),
                            id: frontmatter.id.clone(),
                        },
                        severity: Severity::Warning,
                        fix: Some(FixId::RenumberIds),
                    });
                }
                if DocumentId::parse(&doc.id).is_some() {
                    ids.entry(doc.id.clone()).or_default().push(file);
                }
            }
            for (id, files) in ids {
                if files.len() > 1 {
                    findings.push(Finding {
                        kind: FindingKind::DuplicateDocumentIds { id, files },
                        severity: Severity::Warning,
                        fix: Some(FixId::RenumberIds),
                    });
                }
            }
        },
        Err(err) => findings.push(Finding {
            kind: FindingKind::DocumentParseError {
                file: relative_display(project, &source),
                message: err.to_string(),
            },
            severity: Severity::Error,
            fix: None,
        }),
    }

    let drafts = DraftStore::for_project(project.root()).count();
    if drafts > 0 {
        findings.push(Finding {
            kind: FindingKind::DraftsPending { count: drafts },
            severity: Severity::Warning,
            fix: Some(FixId::DiscardDrafts),
        });
    }
}

/// Apply one safe adjustment, returning how many changes were made.
pub fn apply_fix(
    project: Option<&Project>,
    fix: FixId,
    settings: &mut Settings,
) -> Result<usize, DomainError> {
    match fix {
        FixId::CreateConfig => {
            let Some(project) = project else {
                return Ok(0);
            };
            if project.config_path().exists() {
                return Ok(0);
            }
            let mut config = project.config().clone();
            if config.title.trim().is_empty() || config.title == "Document" {
                config.title = crate::adopt::folder_title(project.root());
            }
            config.save(project.config_path())?;
            Ok(1)
        },
        FixId::CreateSourceDir => {
            let Some(project) = project else {
                return Ok(0);
            };
            let source = project.source_dir();
            if source.is_dir() {
                return Ok(0);
            }
            std::fs::create_dir_all(&source).map_err(io_err(&source))?;
            Ok(1)
        },
        FixId::RenumberIds => {
            let Some(project) = project else {
                return Ok(0);
            };
            renumber_document_ids(project)
        },
        FixId::DiscardDrafts => {
            let Some(project) = project else {
                return Ok(0);
            };
            DraftStore::for_project(project.root()).clear()
        },
        FixId::ClearEnginePath => Ok(clear_setting(&mut settings.engine_path)),
        FixId::ClearChromePath => Ok(clear_setting(&mut settings.chrome_path)),
        FixId::ClearCalibrePath => Ok(clear_setting(&mut settings.calibre_path)),
        FixId::CleanRecentProjects => {
            let before = settings.recent_projects.len();
            settings.recent_projects.retain(|path| path.is_dir());
            Ok(before.saturating_sub(settings.recent_projects.len()))
        },
        FixId::ResetAppTheme => {
            if settings.app_theme == "paper" {
                Ok(0)
            } else {
                settings.app_theme = "paper".to_owned();
                Ok(1)
            }
        },
        FixId::RedetectEngine => Ok(0),
    }
}

/// Apply a set of unique fixes in order.
pub fn apply_fixes(
    project: Option<&Project>,
    fixes: &[FixId],
    settings: &mut Settings,
) -> Result<usize, DomainError> {
    let mut applied = 0;
    let mut seen: Vec<FixId> = Vec::new();
    for fix in fixes {
        if seen.contains(fix) {
            continue;
        }
        seen.push(*fix);
        applied += apply_fix(project, *fix, settings)?;
    }
    Ok(applied)
}

fn clear_setting(value: &mut String) -> usize {
    if value.trim().is_empty() {
        0
    } else {
        value.clear();
        1
    }
}

fn renumber_document_ids(project: &Project) -> Result<usize, DomainError> {
    let docs = project.list_documents()?;
    let mut max_major = docs
        .iter()
        .filter_map(|doc| DocumentId::parse(&doc.id))
        .map(|id| id.major)
        .max()
        .unwrap_or(0);
    let mut seen: Vec<String> = Vec::new();
    let mut changed = 0;

    for doc in docs {
        let raw = project.read_document(&doc.path)?;
        let Ok(split) = split_source(&raw) else {
            continue;
        };
        if let Some(frontmatter) = split.frontmatter {
            let valid_unique =
                frontmatter.doc_id().is_some() && !seen.contains(&frontmatter.id) && {
                    seen.push(frontmatter.id.clone());
                    true
                };
            if valid_unique {
                continue;
            }
            max_major += 1;
            let new_id = DocumentId {
                major: max_major,
                minor: 0,
                patch: 0,
            }
            .bracket();
            let mut updated_fm = frontmatter;
            updated_fm.id = new_id.clone();
            let updated = update_frontmatter(&raw, &updated_fm)?;
            project.write_document(&doc.path, &updated)?;
            seen.push(new_id);
            changed += 1;
        } else {
            let valid_unique = DocumentId::parse(&doc.id).is_some() && !seen.contains(&doc.id) && {
                seen.push(doc.id.clone());
                true
            };
            if valid_unique {
                continue;
            }
            max_major += 1;
            let new_id = DocumentId {
                major: max_major,
                minor: 0,
                patch: 0,
            }
            .bracket();
            let title = if doc.title.trim().is_empty() {
                doc.path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .map_or_else(|| "Untitled".to_owned(), humanize_title)
            } else {
                doc.title.clone()
            };
            let frontmatter = Frontmatter {
                id: new_id.clone(),
                title,
                ..Frontmatter::default()
            };
            let updated = update_frontmatter(&raw, &frontmatter)?;
            project.write_document(&doc.path, &updated)?;
            seen.push(new_id);
            changed += 1;
        }
    }
    Ok(changed)
}

fn relative_display(project: &Project, path: &Path) -> String {
    let root = project.root();
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::config::CONFIG_FILE;
    use crate::drafts::DraftStore;

    fn project_with_source() -> (tempfile::TempDir, Project) {
        let dir = tempfile::tempdir().unwrap();
        let project = Project::open_or_init_default(dir.path()).unwrap();
        std::fs::create_dir_all(project.source_dir()).unwrap();
        (dir, project)
    }

    fn doc(id: &str, title: &str) -> String {
        format!("---\nid: \"{id}\"\ntitle: {title}\n---\n\n# {title}\n\nBody\n")
    }

    fn options<'a>(
        settings: &'a Settings,
        project: Option<&'a Project>,
        engine_available: bool,
    ) -> DoctorOptions<'a> {
        DoctorOptions {
            settings,
            project,
            engine_available,
            omarchy_available: true,
            theme_available: true,
        }
    }

    #[test]
    fn healthy_project_has_no_findings() {
        let (_dir, project) = project_with_source();
        std::fs::write(
            project.source_dir().join("01-intro.mdx"),
            doc("[1.0.0]", "Intro"),
        )
        .unwrap();
        let settings = Settings::default();
        let findings = diagnose(&options(&settings, Some(&project), true));
        assert!(findings.is_empty(), "unexpected findings: {findings:?}");
    }

    #[test]
    fn detects_missing_config_and_recreates_it() {
        let (dir, project) = project_with_source();
        std::fs::write(project.source_dir().join("01-intro.mdx"), "# Intro\n").unwrap();
        std::fs::remove_file(dir.path().join(CONFIG_FILE)).unwrap();

        let mut settings = Settings::default();
        let findings = diagnose(&options(&settings, Some(&project), true));
        assert!(
            findings
                .iter()
                .any(|f| matches!(f.kind, FindingKind::ConfigMissing)
                    && f.fix == Some(FixId::CreateConfig))
        );

        let changed = apply_fix(Some(&project), FixId::CreateConfig, &mut settings).unwrap();
        assert_eq!(changed, 1);
        assert!(dir.path().join(CONFIG_FILE).is_file());
        let reopened = Project::open(dir.path()).unwrap();
        assert_eq!(
            reopened.config().title,
            crate::adopt::folder_title(project.root())
        );
        let findings = diagnose(&options(&Settings::default(), Some(&reopened), true));
        assert!(
            !findings
                .iter()
                .any(|f| matches!(f.kind, FindingKind::ConfigMissing))
        );
    }

    #[test]
    fn creates_missing_source_directory() {
        let dir = tempfile::tempdir().unwrap();
        let project = Project::open_or_init_default(dir.path()).unwrap();
        let findings = diagnose(&options(&Settings::default(), Some(&project), true));
        assert!(
            findings
                .iter()
                .any(|f| matches!(f.kind, FindingKind::SourceMissing { .. }))
        );

        let mut settings = Settings::default();
        apply_fix(Some(&project), FixId::CreateSourceDir, &mut settings).unwrap();
        assert!(project.source_dir().is_dir());
        let findings = diagnose(&options(&Settings::default(), Some(&project), true));
        assert!(
            findings
                .iter()
                .any(|f| matches!(f.kind, FindingKind::NoDocuments))
        );
    }

    #[test]
    fn repairs_invalid_and_duplicate_document_ids_preserving_content() {
        let (_dir, project) = project_with_source();
        let source = project.source_dir();
        let a = source.join("01-a.mdx");
        let b = source.join("02-b.mdx");
        let c = source.join("03-c.mdx");
        let auto = source.join("04-auto.md");
        std::fs::write(
            &a,
            "---\nid: \"[1.0.0]\"\ntitle: A\ncustom: keep\n---\n\n# A\n\nBody A\n",
        )
        .unwrap();
        std::fs::write(&b, doc("[1.0.0]", "B")).unwrap();
        std::fs::write(&c, doc("not-an-id", "C")).unwrap();
        std::fs::write(&auto, "# Auto\n\nBody D\n").unwrap();

        let findings = diagnose(&options(&Settings::default(), Some(&project), true));
        assert!(
            findings
                .iter()
                .any(|f| matches!(f.kind, FindingKind::InvalidDocumentId { .. }))
        );
        assert!(
            findings
                .iter()
                .any(|f| matches!(f.kind, FindingKind::DuplicateDocumentIds { .. }))
        );

        let mut settings = Settings::default();
        let changed = apply_fix(Some(&project), FixId::RenumberIds, &mut settings).unwrap();
        assert_eq!(changed, 2);

        let reopened = Project::open(project.root()).unwrap();
        let docs = reopened.list_documents().unwrap();
        assert_eq!(docs.len(), 4);
        let mut ids: Vec<_> = docs.iter().map(|entry| entry.id.clone()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 4);
        assert_eq!(
            std::fs::read_to_string(&a)
                .unwrap()
                .matches("id: \"[1.0.0]\"")
                .count(),
            1
        );
        assert!(
            std::fs::read_to_string(&a)
                .unwrap()
                .contains("custom: keep")
        );
        assert!(std::fs::read_to_string(&a).unwrap().contains("Body A"));
        assert!(std::fs::read_to_string(&c).unwrap().contains("Body"));
        assert!(std::fs::read_to_string(&auto).unwrap().contains("# Auto"));
        assert!(std::fs::read_to_string(&b).unwrap().contains("Body"));

        let findings = diagnose(&options(&Settings::default(), Some(&reopened), true));
        assert!(
            !findings
                .iter()
                .any(|f| matches!(f.severity, Severity::Warning | Severity::Error))
        );
    }

    #[test]
    fn settings_and_environment_fixes_apply_cleanly() {
        let dir = tempfile::tempdir().unwrap();
        let recent_ok = dir.path().join("ok");
        std::fs::create_dir_all(&recent_ok).unwrap();
        let mut settings = Settings {
            engine_path: "/definitely/missing/engine".to_owned(),
            chrome_path: "/definitely/missing/chrome".to_owned(),
            calibre_path: "/definitely/missing/calibre".to_owned(),
            recent_projects: vec![recent_ok.clone(), dir.path().join("gone")],
            app_theme: "omarchy".to_owned(),
            ..Settings::default()
        };
        let findings = diagnose(&DoctorOptions {
            settings: &settings,
            project: None,
            engine_available: false,
            omarchy_available: false,
            theme_available: true,
        });
        let kinds: Vec<_> = findings.iter().map(|f| f.kind.clone()).collect();
        assert!(kinds.contains(&FindingKind::EngineMissing));
        assert!(kinds.contains(&FindingKind::EngineOverrideMissing {
            path: "/definitely/missing/engine".to_owned()
        }));
        assert!(kinds.contains(&FindingKind::ChromeOverrideMissing {
            path: "/definitely/missing/chrome".to_owned()
        }));
        assert!(kinds.contains(&FindingKind::CalibreOverrideMissing {
            path: "/definitely/missing/calibre".to_owned()
        }));
        assert!(kinds.contains(&FindingKind::RecentMissing { count: 1 }));
        assert!(kinds.contains(&FindingKind::OmarchyMissing));

        apply_fixes(
            None,
            &[
                FixId::ClearEnginePath,
                FixId::ClearChromePath,
                FixId::ClearCalibrePath,
                FixId::CleanRecentProjects,
                FixId::ResetAppTheme,
                FixId::RedetectEngine,
            ],
            &mut settings,
        )
        .unwrap();
        assert!(settings.engine_path.is_empty());
        assert!(settings.chrome_path.is_empty());
        assert!(settings.calibre_path.is_empty());
        assert_eq!(settings.recent_projects, vec![recent_ok]);
        assert_eq!(settings.app_theme, "paper");

        // A missing custom theme is reported and reset.
        let mut settings = Settings {
            app_theme: "gone-custom".to_owned(),
            ..Settings::default()
        };
        let findings = diagnose(&DoctorOptions {
            settings: &settings,
            project: None,
            engine_available: true,
            omarchy_available: true,
            theme_available: false,
        });
        assert!(findings.iter().any(|f| matches!(
            &f.kind,
            FindingKind::AppThemeMissing { theme } if theme == "gone-custom"
        )));
        apply_fix(None, FixId::ResetAppTheme, &mut settings).unwrap();
        assert_eq!(settings.app_theme, "paper");
    }

    #[test]
    fn reports_and_discards_pending_drafts() {
        let (_dir, project) = project_with_source();
        let intro = project.source_dir().join("01-intro.mdx");
        std::fs::write(&intro, doc("[1.0.0]", "Intro")).unwrap();
        DraftStore::for_project(project.root())
            .write(project.root(), &intro, "# Intro\n\nUnsaved\n")
            .unwrap();

        let findings = diagnose(&options(&Settings::default(), Some(&project), true));
        assert!(
            findings
                .iter()
                .any(|f| matches!(f.kind, FindingKind::DraftsPending { count: 1 }))
        );

        let mut settings = Settings::default();
        assert_eq!(
            apply_fix(Some(&project), FixId::DiscardDrafts, &mut settings).unwrap(),
            1
        );
        assert!(DraftStore::for_project(project.root()).list().is_empty());
    }

    #[test]
    fn findings_are_ordered_by_severity() {
        let (_dir, project) = project_with_source();
        let source = project.source_dir();
        std::fs::write(source.join("01-bad.mdx"), doc("[1.0.0]", "Bad")).unwrap();
        std::fs::write(
            source.join("02-broken.mdx"),
            "---\nid: [unterminated\n---\nBody\n",
        )
        .unwrap();
        let settings = Settings {
            engine_path: "/missing/engine".to_owned(),
            ..Settings::default()
        };
        let findings = diagnose(&options(&settings, Some(&project), false));
        let severities: Vec<_> = findings.iter().map(|f| f.severity).collect();
        let mut sorted = severities.clone();
        sorted.sort();
        assert_eq!(severities, sorted);
        assert_eq!(severities[0], Severity::Error);
    }
}
