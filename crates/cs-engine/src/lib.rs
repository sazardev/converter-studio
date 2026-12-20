//! Adapter around the `pretty-converter` Go sidecar.
//!
//! The engine is a separate process: it is discovered, invoked without a
//! shell, and kept on a pinned version (`ENGINE_VERSION`). This crate owns all
//! argument building and output parsing so the UI only sees typed data.

#![allow(
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
    clippy::module_name_repetitions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::too_many_arguments
)]

pub mod parse;
pub mod process;
pub mod themes;
pub mod types;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Instant;

use cs_domain::project::Project;
use serde::de::DeserializeOwned;

pub use process::CancelFlag;
pub use process::ProcessOutput;
pub use types::*;

/// Errors from discovering or running the engine.
#[derive(Debug)]
pub enum EngineError {
    NotFound(String),
    Spawn(String),
    Exit {
        code: Option<i32>,
        message: String,
        stderr: String,
    },
    InvalidJson(String),
    InvalidOutput(String),
    InvalidRequest(String),
    Cancelled,
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(message)
            | Self::Spawn(message)
            | Self::InvalidJson(message)
            | Self::InvalidOutput(message)
            | Self::InvalidRequest(message) => f.write_str(message),
            Self::Exit { code, message, .. } => match code {
                Some(code) => write!(f, "{message} (exit code {code})"),
                None => f.write_str(message),
            },
            Self::Cancelled => f.write_str("Cancelled"),
        }
    }
}

impl std::error::Error for EngineError {}

/// Path-wrapper for a discovered engine binary.
#[derive(Debug, Clone)]
pub struct Engine {
    binary: PathBuf,
}

impl Engine {
    /// Discover the engine binary.
    ///
    /// Order: explicit override -> `PRETTY_CONVERTER_BIN` -> bundled beside
    /// the executable (including macOS `.app` Resources) -> dev `target/engine`
    /// -> `pretty-converter` on `PATH`.
    pub fn discover(override_path: Option<&str>) -> Result<Self, EngineError> {
        let exe_name = if cfg!(windows) {
            "pretty-converter.exe"
        } else {
            "pretty-converter"
        };

        if let Some(path) = override_path.filter(|p| !p.trim().is_empty()) {
            let path = PathBuf::from(path.trim());
            return if path.is_file() {
                Ok(Self { binary: path })
            } else {
                Err(EngineError::NotFound(format!(
                    "engine binary not found at {}",
                    path.display()
                )))
            };
        }

        if let Ok(path) = std::env::var("PRETTY_CONVERTER_BIN")
            && !path.trim().is_empty()
        {
            let path = PathBuf::from(path.trim());
            return if path.is_file() {
                Ok(Self { binary: path })
            } else {
                Err(EngineError::NotFound(format!(
                    "PRETTY_CONVERTER_BIN points to a missing file: {}",
                    path.display()
                )))
            };
        }

        let mut candidates = Vec::new();
        if let Ok(current) = std::env::current_exe()
            && let Some(dir) = current.parent()
        {
            candidates.push(dir.join(exe_name));
            candidates.push(dir.join("engine").join(exe_name));
            candidates.push(dir.join("resources").join("bin").join(exe_name));
            candidates.push(dir.join("..").join("Resources").join("bin").join(exe_name));
        }
        candidates.push(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("..")
                .join("target")
                .join("engine")
                .join(exe_name),
        );
        if let Some(path_var) = std::env::var_os("PATH") {
            for dir in std::env::split_paths(&path_var) {
                candidates.push(dir.join(exe_name));
            }
        }

        for candidate in candidates {
            if candidate.is_file() {
                return Ok(Self { binary: candidate });
            }
        }
        Err(EngineError::NotFound(
            "could not find pretty-converter; run `make engine` or set the engine path in Settings"
                .to_owned(),
        ))
    }

    /// Wrap a known executable path (mainly tests).
    pub fn from_path(path: impl Into<PathBuf>) -> Self {
        Self {
            binary: path.into(),
        }
    }

    pub fn binary(&self) -> &Path {
        &self.binary
    }

    /// Return the engine version (`0.12.1`).
    pub fn version(&self) -> Result<String, EngineError> {
        let cancel = CancelFlag::new();
        let output = self.capture(&["version".into()], Path::new("."), &cancel)?;
        if !output.success {
            return Err(exit_error(&output));
        }
        Ok(parse::parse_version(&output.stdout))
    }

    fn capture(
        &self,
        args: &[OsString],
        cwd: &Path,
        cancel: &CancelFlag,
    ) -> Result<ProcessOutput, EngineError> {
        self.run_with_lines(args, cwd, cancel, &mut |_, _| {})
    }

    fn run_with_lines(
        &self,
        args: &[OsString],
        cwd: &Path,
        cancel: &CancelFlag,
        on_line: &mut dyn FnMut(StreamKind, String),
    ) -> Result<ProcessOutput, EngineError> {
        process::run_process(&self.binary, args, cwd, cancel, on_line).map_err(|err| {
            EngineError::Spawn(format!("failed to start {}: {err}", self.binary.display()))
        })
    }

    fn run_json<T: DeserializeOwned>(
        &self,
        args: &[OsString],
        cwd: &Path,
        cancel: &CancelFlag,
    ) -> Result<T, EngineError> {
        let output = self.capture(args, cwd, cancel)?;
        if output.cancelled {
            return Err(EngineError::Cancelled);
        }
        if let Some(parsed) = parse_json_stdout(&output.stdout) {
            return parsed;
        }
        if !output.success {
            return Err(exit_error(&output));
        }
        if let Ok(value) = parse::strip_ansi(&output.stdout)
            .trim()
            .parse::<serde_json::Value>()
        {
            return serde_json::from_value(value).map_err(|e| {
                EngineError::InvalidJson(format!("unexpected engine JSON shape: {e}"))
            });
        }
        Err(EngineError::InvalidJson(format!(
            "engine produced invalid JSON: {}",
            preview(&output.stdout)
        )))
    }

    /// Run `analyze --json`. Exit code 1 with valid JSON (findings present)
    /// still returns the parsed report.
    pub fn analyze(
        &self,
        project: &Project,
        options: &AnalyzeOptions,
        cancel: &CancelFlag,
    ) -> Result<AnalyzeReport, EngineError> {
        let mut args = self.base_global_args(project, false);
        args.extend(os_args(&["analyze", "--json"]));
        if options.strict {
            args.push("--strict".into());
        }
        push_num(&mut args, "--max-table-columns", options.max_table_columns);
        push_num(
            &mut args,
            "--max-code-line-length",
            options.max_code_line_length,
        );
        push_num(&mut args, "--max-list-depth", options.max_list_depth);
        push_num(
            &mut args,
            "--long-chapter-words",
            options.long_chapter_words,
        );

        let output = self.capture(&args, project.root(), cancel)?;
        if output.cancelled {
            return Err(EngineError::Cancelled);
        }
        if let Some(parsed) = parse_json_stdout(&output.stdout) {
            return parsed;
        }
        if !output.success {
            return Err(exit_error(&output));
        }
        Err(EngineError::InvalidJson(format!(
            "analyze returned invalid JSON: {}",
            preview(&output.stdout)
        )))
    }

    /// Run `check --no-color` and parse its human output.
    ///
    /// The report is returned even when validation failed (exit code 1) as
    /// long as the output looked like a check report.
    pub fn check(
        &self,
        project: &Project,
        strict: bool,
        cancel: &CancelFlag,
    ) -> Result<CheckReport, EngineError> {
        let mut args = self.base_global_args(project, false);
        args.extend(os_args(&["check"]));
        if strict {
            args.push("--strict".into());
        }
        let output = self.capture(&args, project.root(), cancel)?;
        if output.cancelled {
            return Err(EngineError::Cancelled);
        }
        if let Some(report) = parse::parse_check(&output.stdout, &output.stderr) {
            return Ok(report);
        }
        if !output.success {
            return Err(exit_error(&output));
        }
        Err(EngineError::InvalidOutput(
            "check produced no recognizable report".to_owned(),
        ))
    }

    /// Run `format` (raw `.txt` -> structured `.mdx`).
    pub fn format_text(
        &self,
        request: &FormatRequest,
        cwd: &Path,
        cancel: &CancelFlag,
    ) -> Result<FormatResult, EngineError> {
        let mut args = os_args(&["--no-color", "format"]);
        args.push(request.input.as_os_str().to_owned());
        args.extend(os_args(&["--out"]));
        args.push(request.out_dir.as_os_str().to_owned());
        args.extend(os_args(&["--json"]));
        if !request.title.trim().is_empty() {
            args.extend(os_args(&["--title"]));
            args.push(request.title.clone().into());
        }
        if !request.author.trim().is_empty() {
            args.extend(os_args(&["--author"]));
            args.push(request.author.clone().into());
        }
        if request.force {
            args.push("--force".into());
        }
        if !request.verify {
            args.push("--no-verify".into());
        }
        self.run_json(&args, cwd, cancel)
    }

    /// Scaffold a new project with `init --bare` (human mode).
    ///
    /// The engine's `init --json` mode prints paths with `fmt.Printf` instead of
    /// `encoding/json`, which produces invalid JSON for Windows paths containing
    /// backslashes. We run the human mode instead and build the typed result
    /// from the validated inputs; project creation itself is identical.
    pub fn init_project(
        &self,
        directory: &Path,
        title: &str,
        author: &str,
        theme: &str,
        cancel: &CancelFlag,
    ) -> Result<InitResult, EngineError> {
        let theme = if theme.trim().is_empty() {
            "default"
        } else {
            theme.trim()
        };
        let mut args = os_args(&["--no-color", "init"]);
        args.push(directory.as_os_str().to_owned());
        args.extend(os_args(&[
            "--bare", "--title", title, "--author", author, "--theme", theme,
        ]));
        let cwd = directory
            .parent()
            .filter(|p| p.is_dir())
            .unwrap_or(Path::new("."));
        let output = self.capture(&args, cwd, cancel)?;
        if output.cancelled {
            return Err(EngineError::Cancelled);
        }
        if !output.success {
            return Err(exit_error(&output));
        }
        let absolute = if directory.is_absolute() {
            directory.to_path_buf()
        } else {
            cwd.join(directory)
        };
        Ok(InitResult {
            directory: absolute.to_string_lossy().into_owned(),
            book_title: title.to_owned(),
            author: author.to_owned(),
            theme: theme.to_owned(),
            source: "book".to_owned(),
        })
    }

    /// List builtin + custom themes visible from `cwd`.
    pub fn theme_list(&self, cwd: &Path, cancel: &CancelFlag) -> Result<ThemeList, EngineError> {
        let args = os_args(&["--no-color", "theme", "list"]);
        let output = self.capture(&args, cwd, cancel)?;
        if output.cancelled {
            return Err(EngineError::Cancelled);
        }
        if !output.success {
            return Err(exit_error(&output));
        }
        Ok(parse::parse_theme_list(&output.stdout))
    }

    /// Return the fully resolved CSS for a theme.
    pub fn theme_show(
        &self,
        cwd: &Path,
        name: &str,
        cancel: &CancelFlag,
    ) -> Result<String, EngineError> {
        let mut args = os_args(&["--no-color", "theme", "show"]);
        args.push(name.into());
        let output = self.capture(&args, cwd, cancel)?;
        if output.cancelled {
            return Err(EngineError::Cancelled);
        }
        if !output.success {
            return Err(exit_error(&output));
        }
        Ok(output.stdout)
    }

    /// Scaffold a custom theme file.
    pub fn theme_new(
        &self,
        cwd: &Path,
        name: &str,
        from: &str,
        global: bool,
        cancel: &CancelFlag,
    ) -> Result<String, EngineError> {
        let mut args = os_args(&["--no-color", "theme", "new"]);
        args.push(name.into());
        args.extend(os_args(&["--from", from]));
        if global {
            args.push("--global".into());
        }
        let output = self.capture(&args, cwd, cancel)?;
        if output.cancelled {
            return Err(EngineError::Cancelled);
        }
        if !output.success {
            return Err(exit_error(&output));
        }
        Ok(output.stdout)
    }

    /// Import an existing theme file (`.theme.yml` or `.css`).
    pub fn theme_add(
        &self,
        cwd: &Path,
        path: &Path,
        as_name: Option<&str>,
        global: bool,
        cancel: &CancelFlag,
    ) -> Result<String, EngineError> {
        let mut args = os_args(&["--no-color", "theme", "add"]);
        args.push(path.as_os_str().to_owned());
        if let Some(name) = as_name.filter(|n| !n.trim().is_empty()) {
            args.extend(os_args(&["--as", name]));
        }
        if global {
            args.push("--global".into());
        }
        let output = self.capture(&args, cwd, cancel)?;
        if output.cancelled {
            return Err(EngineError::Cancelled);
        }
        if !output.success {
            return Err(exit_error(&output));
        }
        Ok(output.stdout)
    }

    /// Convert every selected format sequentially, emitting events.
    ///
    /// The engine is invoked once per format so each format gets its own
    /// lifecycle, duration, warnings, and cancellation boundary while keeping
    /// the same preflight/validation semantics.
    pub fn convert(
        &self,
        project: &Project,
        request: &ConvertRequest,
        cancel: &CancelFlag,
        mut on_event: Option<&mut dyn FnMut(ConvertEvent)>,
    ) -> Result<ConvertOutcome, EngineError> {
        if request.formats.is_empty() {
            return Err(EngineError::InvalidRequest(
                "select at least one output format".to_owned(),
            ));
        }
        let mut formats = Vec::new();
        for format in &request.formats {
            if !formats.contains(format) {
                formats.push(*format);
            }
        }
        let total = formats.len();
        let mut outputs = Vec::with_capacity(total);

        for (index, format) in formats.into_iter().enumerate() {
            if cancel.is_cancelled() {
                if let Some(cb) = on_event.as_deref_mut() {
                    cb(ConvertEvent::Finished { cancelled: true });
                }
                return Ok(ConvertOutcome {
                    outputs,
                    cancelled: true,
                });
            }
            let base_output = request
                .output
                .clone()
                .filter(|o| !o.trim().is_empty())
                .unwrap_or_else(|| project.config().output.clone());
            let output_path = resolve_output_path(
                project.root(),
                &base_output,
                request.output_dir.as_deref(),
                format,
                request.kindle_extension.as_deref(),
            );
            if let Some(parent) = output_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Some(cb) = on_event.as_deref_mut() {
                cb(ConvertEvent::FormatStarted {
                    format,
                    index,
                    total,
                    output_path: output_path.clone(),
                });
            }
            let args = self.build_args(project, request, format, &output_path);
            let started = Instant::now();
            let cb_ref = &mut on_event;
            let mut on_line = |stream: StreamKind, line: String| {
                if let Some(cb) = cb_ref.as_deref_mut() {
                    cb(ConvertEvent::FormatLog {
                        format,
                        stream,
                        line,
                    });
                }
            };
            let run = self.run_with_lines(&args, project.root(), cancel, &mut on_line);
            let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
            let result = match run {
                Ok(output) if output.cancelled => {
                    outputs.push(FormatOutcome {
                        format,
                        output_path,
                        result: Err("Cancelled".to_owned()),
                        duration_ms,
                    });
                    if let Some(cb) = on_event.as_deref_mut() {
                        cb(ConvertEvent::Finished { cancelled: true });
                    }
                    return Ok(ConvertOutcome {
                        outputs,
                        cancelled: true,
                    });
                },
                Ok(output) => {
                    if let Some(parsed) = parse_json_stdout::<BuildResult>(&output.stdout) {
                        parsed.map_err(|err| err.to_string())
                    } else if output.success {
                        Err(format!(
                            "engine returned invalid JSON: {}",
                            preview(&output.stdout)
                        ))
                    } else {
                        Err(exit_error(&output).to_string())
                    }
                },
                Err(err) => Err(err.to_string()),
            };
            if let Some(cb) = on_event.as_deref_mut() {
                cb(ConvertEvent::FormatFinished {
                    format,
                    output_path: output_path.clone(),
                    result: result.clone(),
                    duration_ms,
                });
            }
            outputs.push(FormatOutcome {
                format,
                output_path,
                result,
                duration_ms,
            });
        }

        let cancelled = cancel.is_cancelled();
        if let Some(cb) = on_event {
            cb(ConvertEvent::Finished { cancelled });
        }
        Ok(ConvertOutcome { outputs, cancelled })
    }

    fn build_args(
        &self,
        project: &Project,
        request: &ConvertRequest,
        format: Format,
        output_path: &Path,
    ) -> Vec<OsString> {
        let mut args = self.base_global_args(project, request.verbose);
        args.extend(os_args(&[
            "build",
            "--json",
            "--format",
            format.as_str(),
            "--out",
        ]));
        args.push(output_path.as_os_str().to_owned());
        push_opt(&mut args, "--title", request.title.as_deref());
        push_opt(&mut args, "--subtitle", request.subtitle.as_deref());
        push_opt(&mut args, "--author", request.author.as_deref());
        push_opt(&mut args, "--theme", request.theme.as_deref());
        push_opt(&mut args, "--css", request.css.as_deref());
        push_opt(&mut args, "--template", request.template.as_deref());
        push_opt(&mut args, "--cover-image", request.cover_image.as_deref());
        push_opt(&mut args, "--timeout", request.timeout.as_deref());
        push_opt(&mut args, "--language", request.language.as_deref());
        push_opt(
            &mut args,
            "--color-primary",
            request.color_primary.as_deref(),
        );
        push_opt(&mut args, "--color-accent", request.color_accent.as_deref());
        push_opt(&mut args, "--color-text", request.color_text.as_deref());
        push_opt(&mut args, "--color-muted", request.color_muted.as_deref());
        push_opt(&mut args, "--color-bg", request.color_bg.as_deref());
        push_opt(&mut args, "--font-heading", request.font_heading.as_deref());
        push_opt(&mut args, "--font-body", request.font_body.as_deref());
        push_opt(&mut args, "--font-code", request.font_code.as_deref());
        push_opt(&mut args, "--density", request.density.as_deref());
        push_opt(&mut args, "--chrome-path", request.chrome_path.as_deref());
        push_opt(&mut args, "--calibre-path", request.calibre_path.as_deref());
        for (flag, enabled) in [
            ("--fast", request.fast),
            ("--no-cover", request.no_cover),
            ("--no-toc", request.no_toc),
            ("--no-page-numbers", request.no_page_numbers),
            ("--no-header", request.no_header),
            ("--no-outline", request.no_outline),
            ("--no-tagged-pdf", request.no_tagged_pdf),
            ("--allow-network-fonts", request.allow_network_fonts),
        ] {
            if enabled {
                args.push(flag.into());
            }
        }
        args
    }

    fn base_global_args(&self, project: &Project, verbose: bool) -> Vec<OsString> {
        let mut args = os_args(&["--no-color", "--config"]);
        args.push(project.config_path().as_os_str().to_owned());
        if verbose {
            args.push("--verbose".into());
        }
        args
    }
}

/// Resolve the per-format output path exactly like the engine's `resolveOutputPaths`.
pub fn resolve_output_path(
    root: &Path,
    base_output: &str,
    output_dir: Option<&Path>,
    format: Format,
    kindle_extension: Option<&str>,
) -> PathBuf {
    let base = Path::new(base_output);
    let base = if base.is_absolute() {
        base.to_path_buf()
    } else {
        root.join(base)
    };
    let ext = base
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let known = matches!(ext.as_str(), "pdf" | "epub" | "mobi" | "azw3");
    let stem = if known {
        base.with_extension("")
    } else {
        base.clone()
    };

    let mut resolved = match format {
        Format::Pdf => {
            if ext == "pdf" {
                base.clone()
            } else if known {
                stem.with_extension("pdf")
            } else {
                append_extension(&base, "pdf")
            }
        },
        Format::Epub => {
            if ext == "epub" {
                base.clone()
            } else if known {
                stem.with_extension("epub")
            } else {
                append_extension(&base, "epub")
            }
        },
        Format::Kindle => {
            if matches!(ext.as_str(), "mobi" | "azw3") {
                let requested = normalize_ext(kindle_extension);
                if let Some(requested) = requested
                    && requested != ext
                {
                    stem.with_extension(requested)
                } else {
                    base.clone()
                }
            } else if known {
                let kindle_ext =
                    normalize_ext(kindle_extension).unwrap_or_else(|| "mobi".to_owned());
                stem.with_extension(kindle_ext)
            } else {
                let kindle_ext =
                    normalize_ext(kindle_extension).unwrap_or_else(|| "mobi".to_owned());
                append_extension(&base, &kindle_ext)
            }
        },
    };

    if let Some(dir) = output_dir {
        let dir = if dir.is_absolute() {
            dir.to_path_buf()
        } else {
            root.join(dir)
        };
        if let Some(name) = resolved.file_name() {
            resolved = dir.join(name);
        }
    }
    resolved
}

fn normalize_ext(raw: Option<&str>) -> Option<String> {
    let raw = raw?.trim().trim_start_matches('.').to_ascii_lowercase();
    match raw.as_str() {
        "mobi" | "azw3" => Some(raw),
        _ => None,
    }
}

fn append_extension(path: &Path, ext: &str) -> PathBuf {
    let mut raw = path.as_os_str().to_os_string();
    raw.push(".");
    raw.push(ext);
    PathBuf::from(raw)
}

fn os_args(parts: &[&str]) -> Vec<OsString> {
    parts.iter().map(OsString::from).collect()
}

fn push_opt(args: &mut Vec<OsString>, flag: &str, value: Option<&str>) {
    if let Some(value) = value.map(str::trim).filter(|v| !v.is_empty()) {
        args.push(flag.into());
        args.push(value.into());
    }
}

fn push_num(args: &mut Vec<OsString>, flag: &str, value: Option<u32>) {
    if let Some(value) = value {
        args.push(flag.into());
        args.push(value.to_string().into());
    }
}

fn parse_json_stdout<T: DeserializeOwned>(stdout: &str) -> Option<Result<T, EngineError>> {
    let clean = parse::strip_ansi(stdout);
    let trimmed = clean.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(value) = serde_json::from_str::<T>(trimmed) {
        return Some(Ok(value));
    }
    // Sometimes the engine prints JSON on the last line after human output.
    for line in trimmed.lines().rev() {
        let candidate = line.trim();
        if candidate.starts_with('{')
            && let Ok(value) = serde_json::from_str::<T>(candidate)
        {
            return Some(Ok(value));
        }
    }
    Some(Err(EngineError::InvalidJson(format!(
        "unexpected engine JSON shape: {}",
        preview(trimmed)
    ))))
}

fn exit_error(output: &ProcessOutput) -> EngineError {
    let stderr = parse::strip_ansi(&output.stderr);
    let message = stderr
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with("Exit code:"))
        .map(|line| line.strip_prefix("Error: ").unwrap_or(line).to_owned())
        .or_else(|| {
            parse::strip_ansi(&output.stdout)
                .lines()
                .map(str::trim)
                .find(|line| !line.is_empty())
                .map(|line| line.strip_prefix("Error: ").unwrap_or(line).to_owned())
        })
        .unwrap_or_else(|| match output.code {
            Some(code) => format!("engine exited with code {code}"),
            None => "engine terminated".to_owned(),
        });
    EngineError::Exit {
        code: output.code,
        message,
        stderr,
    }
}

fn preview(raw: &str) -> String {
    let trimmed = raw.trim();
    let mut out: String = trimmed.chars().take(240).collect();
    if trimmed.chars().count() > 240 {
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn resolves_output_paths_like_engine() {
        let root = Path::new("/book");
        assert_eq!(
            resolve_output_path(root, "out.pdf", None, Format::Pdf, None),
            PathBuf::from("/book/out.pdf")
        );
        assert_eq!(
            resolve_output_path(root, "out.pdf", None, Format::Epub, None),
            PathBuf::from("/book/out.epub")
        );
        assert_eq!(
            resolve_output_path(root, "out.pdf", None, Format::Kindle, None),
            PathBuf::from("/book/out.mobi")
        );
        assert_eq!(
            resolve_output_path(root, "out.pdf", None, Format::Kindle, Some(".azw3")),
            PathBuf::from("/book/out.azw3")
        );
        assert_eq!(
            resolve_output_path(root, "dist/book.azw3", None, Format::Kindle, Some("mobi")),
            PathBuf::from("/book/dist/book.mobi")
        );
        assert_eq!(
            resolve_output_path(root, "dist/book.azw3", None, Format::Kindle, None),
            PathBuf::from("/book/dist/book.azw3")
        );
        assert_eq!(
            resolve_output_path(root, "dist/book.azw3", None, Format::Pdf, None),
            PathBuf::from("/book/dist/book.pdf")
        );
        assert_eq!(
            resolve_output_path(root, "book-v2", None, Format::Epub, None),
            PathBuf::from("/book/book-v2.epub")
        );
        assert_eq!(
            resolve_output_path(root, "out.pdf", Some(Path::new("dist")), Format::Pdf, None),
            PathBuf::from("/book/dist/out.pdf")
        );
        assert_eq!(
            resolve_output_path(
                root,
                "out.pdf",
                Some(Path::new("/abs/out")),
                Format::Epub,
                None
            ),
            PathBuf::from("/abs/out/out.epub")
        );
    }

    #[test]
    fn discovers_explicit_override_and_rejects_missing() {
        let dir = tempfile::tempdir().unwrap();
        let fake = dir.path().join("pretty-converter");
        std::fs::write(&fake, "#!/bin/sh\n").unwrap();
        let engine = Engine::discover(Some(fake.to_str().unwrap())).unwrap();
        assert_eq!(engine.binary(), fake.as_path());
        let err = Engine::discover(Some("/definitely/missing/pretty-converter")).unwrap_err();
        assert!(matches!(err, EngineError::NotFound(_)));
    }

    #[test]
    fn display_error_includes_exit_code() {
        let output = ProcessOutput {
            success: false,
            code: Some(3),
            stdout: String::new(),
            stderr: "Error: validation failed\nExit code: 3\n".to_owned(),
            cancelled: false,
            duration_ms: 5,
        };
        let message = exit_error(&output).to_string();
        assert!(message.contains("validation failed"));
        assert!(message.contains("exit code 3"));
    }
}
