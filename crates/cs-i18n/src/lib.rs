//! Typed, compile-time-checked localization for Converter Studio.
//!
//! Every user-facing string lives in the [`Key`] catalog with an English and
//! Spanish variant. Missing translations are compile errors, not runtime
//! fallbacks. Lookups are zero-allocation for static strings; formatting
//! helpers only allocate when interpolation is required.

#![allow(clippy::module_name_repetitions, clippy::cast_precision_loss)]

/// Supported UI locales.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Locale {
    /// English.
    #[default]
    En,
    /// Spanish.
    Es,
}

impl Locale {
    /// Every supported locale, in menu order.
    pub const ALL: [Self; 2] = [Self::En, Self::Es];

    /// BCP-47 style short code (`en`, `es`).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
        }
    }

    /// Native display name for language pickers.
    #[must_use]
    pub const fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Es => "Español",
        }
    }

    /// Parse a locale tag such as `es`, `es-MX`, `en_US`.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        let lower = code.trim().to_ascii_lowercase();
        let primary = lower.split(['-', '_', '.']).next().unwrap_or("");
        match primary {
            "es" => Some(Self::Es),
            "en" => Some(Self::En),
            _ => None,
        }
    }

    /// Detect the preferred locale from the process environment.
    ///
    /// `LC_ALL` wins over `LC_MESSAGES`, which wins over `LANG`. Unknown or
    /// unset values fall back to English.
    #[must_use]
    pub fn detect() -> Self {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(value) = std::env::var(var)
                && let Some(locale) = Self::from_code(&value)
            {
                return locale;
            }
        }
        Self::En
    }
}

macro_rules! catalog {
    ($( $variant:ident => { en: $en:literal, es: $es:literal $(,)? } ),* $(,)?) => {
        /// Stable identifier for a localized message.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[allow(clippy::enum_glob_use)]
        pub enum Key {
            $( $variant, )*
        }

        impl Key {
            /// Every key, useful for catalog parity tests and tooling.
            pub const ALL: &'static [Self] = &[ $( Self::$variant, )* ];
        }

        /// Translate `key` for `locale`.
        #[must_use]
        pub const fn text(locale: Locale, key: Key) -> &'static str {
            match (locale, key) {
                $( (Locale::En, Key::$variant) => $en, (Locale::Es, Key::$variant) => $es, )*
            }
        }
    };
}

catalog! {
    AppName => { en: "Converter Studio", es: "Converter Studio" },

    // Navigation
    NavDocuments => { en: "Documents", es: "Documentos" },
    NavConvert => { en: "Convert", es: "Convertir" },
    NavHistory => { en: "History", es: "Historial" },
    NavThemes => { en: "Themes", es: "Temas" },
    NavSettings => { en: "Settings", es: "Ajustes" },

    // Shared actions
    CommonSave => { en: "Save", es: "Guardar" },
    CommonCancel => { en: "Cancel", es: "Cancelar" },
    CommonOpen => { en: "Open", es: "Abrir" },
    CommonClose => { en: "Close", es: "Cerrar" },
    CommonDelete => { en: "Delete", es: "Eliminar" },
    CommonRetry => { en: "Retry", es: "Reintentar" },
    CommonRefresh => { en: "Refresh", es: "Actualizar" },
    CommonLoading => { en: "Loading…", es: "Cargando…" },
    CommonError => { en: "Error", es: "Error" },
    CommonWarning => { en: "Warning", es: "Aviso" },
    CommonReady => { en: "Ready", es: "Listo" },
    CommonBrowse => { en: "Browse…", es: "Examinar…" },
    CommonReveal => { en: "Show in folder", es: "Mostrar en carpeta" },
    CommonOpenExternally => { en: "Open in editor", es: "Abrir en editor" },
    CommonCreate => { en: "Create", es: "Crear" },
    CommonNew => { en: "New", es: "Nuevo" },
    CommonRename => { en: "Rename", es: "Renombrar" },
    CommonRunning => { en: "Running", es: "En curso" },
    CommonDone => { en: "Done", es: "Listo" },
    CommonFailed => { en: "Failed", es: "Falló" },
    CommonQueued => { en: "Queued", es: "En cola" },
    CommonCancelled => { en: "Cancelled", es: "Cancelado" },
    CommonOptional => { en: "Optional", es: "Opcional" },
    CommonLanguage => { en: "Language", es: "Idioma" },
    CommonTheme => { en: "Theme", es: "Tema" },
    CommonYes => { en: "Yes", es: "Sí" },
    CommonNo => { en: "No", es: "No" },

    // Welcome / project
    WelcomeTitle => { en: "Books, built fast.", es: "Libros, hechos rápido." },
    WelcomeSubtitle => {
        en: "Open a project folder to edit MDX and export print-ready PDF, EPUB, and Kindle files.",
        es: "Abre una carpeta de proyecto para editar MDX y exportar PDF, EPUB y Kindle listos para imprimir."
    },
    WelcomeProjectPath => { en: "Project folder", es: "Carpeta del proyecto" },
    WelcomeProjectPathPlaceholder => { en: "/path/to/your/book", es: "/ruta/a/tu/libro" },
    WelcomeOpenProject => { en: "Open project", es: "Abrir proyecto" },
    WelcomeNewProject => { en: "New project", es: "Nuevo proyecto" },
    WelcomeRecent => { en: "Recent projects", es: "Proyectos recientes" },
    WelcomeNoRecent => { en: "No recent projects yet.", es: "Todavía no hay proyectos recientes." },
    WelcomeEngineMissing => { en: "Engine not found", es: "Motor no encontrado" },
    WelcomeEngineMissingHint => {
        en: "Set the engine binary in Settings or run `make engine` in the repository.",
        es: "Configura el binario del motor en Ajustes o ejecuta `make engine` en el repositorio."
    },
    WelcomeOpenError => { en: "Could not open project", es: "No se pudo abrir el proyecto" },
    WelcomeNewProjectName => { en: "Project title", es: "Título del proyecto" },
    WelcomeNewProjectDir => { en: "Destination folder", es: "Carpeta de destino" },
    WelcomeNewProjectCreate => { en: "Create project", es: "Crear proyecto" },

    // Sidebar / chrome
    SidebarProject => { en: "Project", es: "Proyecto" },
    SidebarNoProject => { en: "No project open", es: "Sin proyecto abierto" },
    SidebarEngine => { en: "Engine", es: "Motor" },
    SidebarEngineReady => { en: "Engine ready", es: "Motor listo" },
    SidebarEngineMissing => { en: "Engine missing", es: "Motor ausente" },
    HeaderChangeProject => { en: "Change project", es: "Cambiar proyecto" },

    // Documents
    DocumentsTitle => { en: "Documents", es: "Documentos" },
    DocumentsEmpty => { en: "No documents yet", es: "Aún no hay documentos" },
    DocumentsEmptyHint => {
        en: "Create an MDX file or import Markdown, MDX, or plain text.",
        es: "Crea un archivo MDX o importa Markdown, MDX o texto plano."
    },
    DocumentsNew => { en: "New document", es: "Nuevo documento" },
    DocumentsImport => { en: "Import files", es: "Importar archivos" },
    DocumentsFormatTxt => { en: "Format .txt", es: "Formatear .txt" },
    DocumentsSaved => { en: "Saved", es: "Guardado" },
    DocumentsUnsaved => { en: "Unsaved changes", es: "Cambios sin guardar" },
    DocumentsSaving => { en: "Saving…", es: "Guardando…" },
    DocumentsSaveError => { en: "Could not save the document", es: "No se pudo guardar el documento" },
    DocumentsConflict => {
        en: "This file changed on disk while you were editing.",
        es: "Este archivo cambió en disco mientras lo editabas."
    },
    DocumentsReload => { en: "Reload from disk", es: "Recargar desde disco" },
    DocumentsKeepMine => { en: "Overwrite with mine", es: "Sobrescribir con el mío" },
    DocumentsDeleteConfirm => { en: "Delete document?", es: "¿Eliminar documento?" },
    DocumentsSearchPlaceholder => { en: "Filter documents…", es: "Filtrar documentos…" },
    DocumentsNoResults => { en: "No matching documents.", es: "Sin coincidencias." },
    DocumentsDiagnostics => { en: "Diagnostics", es: "Diagnósticos" },
    DocumentsNoDiagnostics => { en: "No issues found.", es: "Sin problemas." },
    DocumentsAnalyze => { en: "Analyze", es: "Analizar" },
    DocumentsWords => { en: "{count} words", es: "{count} palabras" },
    DocumentsSelectHint => { en: "Select a document to edit.", es: "Selecciona un documento para editar." },
    DocumentsFrontmatter => { en: "Frontmatter", es: "Frontmatter" },
    DocumentsRaw => { en: "Source", es: "Fuente" },
    DocumentsOutline => { en: "Outline", es: "Índice" },
    DocumentsPath => { en: "File", es: "Archivo" },
    DocumentsMissingFile => { en: "The selected file no longer exists.", es: "El archivo seleccionado ya no existe." },
    DocumentsNewPlaceholder => { en: "New document", es: "Nuevo documento" },
    DocumentsDiagnosticsCount => {
        en: "{errors} errors · {warnings} warnings · {improvements} improvements",
        es: "{errors} errores · {warnings} avisos · {improvements} mejoras"
    },

    // Frontmatter fields
    FmId => { en: "ID", es: "ID" },
    FmTitle => { en: "Title", es: "Título" },
    FmSubtitle => { en: "Subtitle", es: "Subtítulo" },
    FmTags => { en: "Tags", es: "Etiquetas" },
    FmDifficulty => { en: "Difficulty", es: "Dificultad" },
    FmStatus => { en: "Status", es: "Estado" },
    FmCompleteness => { en: "Completeness", es: "Completitud" },
    FmDependsOn => { en: "Depends on", es: "Depende de" },

    // Convert
    ConvertTitle => { en: "Convert", es: "Convertir" },
    ConvertSubtitle => {
        en: "Turn the project into print-ready PDF, EPUB, or Kindle files.",
        es: "Convierte el proyecto en PDF listo para imprimir, EPUB o Kindle."
    },
    ConvertFormats => { en: "Formats", es: "Formatos" },
    ConvertFormatPdf => { en: "PDF", es: "PDF" },
    ConvertFormatPdfHint => { en: "Print-ready with quality audit", es: "Listo para imprimir con auditoría de calidad" },
    ConvertFormatEpub => { en: "EPUB", es: "EPUB" },
    ConvertFormatEpubHint => { en: "Reflowable EPUB 3, no browser needed", es: "EPUB 3 reflowable, sin navegador" },
    ConvertFormatKindle => { en: "Kindle", es: "Kindle" },
    ConvertFormatKindleHint => { en: "MOBI or AZW3 through Calibre", es: "MOBI o AZW3 mediante Calibre" },
    ConvertKindleExt => { en: "Kindle file type", es: "Tipo de archivo Kindle" },
    ConvertOutput => { en: "Output", es: "Salida" },
    ConvertOutputDir => { en: "Output folder", es: "Carpeta de salida" },
    ConvertBaseName => { en: "Base name", es: "Nombre base" },
    ConvertTheme => { en: "Document theme", es: "Tema del documento" },
    ConvertPresets => { en: "Quick presets", es: "Ajustes rápidos" },
    ConvertPresetFast => { en: "Fast", es: "Rápido" },
    ConvertPresetPrint => { en: "Print", es: "Imprenta" },
    ConvertPresetEbook => { en: "Ebook", es: "Ebook" },
    ConvertAdvanced => { en: "Advanced", es: "Avanzado" },
    ConvertSections => { en: "Sections", es: "Secciones" },
    ConvertSectionCover => { en: "Cover", es: "Portada" },
    ConvertSectionToc => { en: "Table of contents", es: "Índice" },
    ConvertSectionPageNumbers => { en: "Page numbers", es: "Números de página" },
    ConvertSectionHeader => { en: "Running header", es: "Cabecera de página" },
    ConvertDensity => { en: "Density", es: "Densidad" },
    ConvertDensityCompact => { en: "Compact", es: "Compacta" },
    ConvertDensityNormal => { en: "Normal", es: "Normal" },
    ConvertDensityRelaxed => { en: "Relaxed", es: "Amplia" },
    ConvertPaper => { en: "Paper", es: "Papel" },
    ConvertMargins => { en: "Margins", es: "Márgenes" },
    ConvertCoverImage => { en: "Cover image", es: "Imagen de portada" },
    ConvertLanguage => { en: "Book language", es: "Idioma del libro" },
    ConvertFastHint => {
        en: "Skips header, page numbers, outline, and tagged PDF for large books.",
        es: "Omite cabecera, números de página, marcadores y PDF etiquetado en libros grandes."
    },
    ConvertAllowNetworkFonts => { en: "Allow network fonts", es: "Permitir fuentes de red" },
    ConvertAllowNetworkFontsHint => {
        en: "Lets headless Chrome fetch Google Fonts declared by the theme.",
        es: "Permite que Chrome headless descargue las Google Fonts declaradas por el tema."
    },
    ConvertTrustHint => {
        en: "MDX may contain HTML that runs in headless Chrome. Only build sources you trust.",
        es: "El MDX puede contener HTML que se ejecuta en Chrome headless. Solo compila fuentes de confianza."
    },
    ConvertRun => { en: "Convert now", es: "Convertir ahora" },
    ConvertRunning => { en: "Converting…", es: "Convirtiendo…" },
    ConvertCancel => { en: "Cancel", es: "Cancelar" },
    ConvertSelectFormat => { en: "Select at least one format.", es: "Selecciona al menos un formato." },
    ConvertNotProject => { en: "Open a project before converting.", es: "Abre un proyecto antes de convertir." },
    ConvertSuccess => { en: "Conversion finished", es: "Conversión terminada" },
    ConvertDuration => { en: "Duration", es: "Duración" },
    ConvertDocuments => { en: "Documents", es: "Documentos" },
    ConvertWarnings => { en: "Warnings", es: "Avisos" },
    ConvertNoWarnings => { en: "No warnings", es: "Sin avisos" },
    ConvertLogs => { en: "Engine output", es: "Salida del motor" },
    ConvertFailed => { en: "Conversion failed", es: "La conversión falló" },
    ConvertCompleted => { en: "{format} finished in {duration}", es: "{format} terminado en {duration}" },
    ConvertStagePreparing => { en: "Preparing project…", es: "Preparando proyecto…" },
    ConvertStageRunning => { en: "Running {format}…", es: "Ejecutando {format}…" },
    ConvertRecent => { en: "Last runs", es: "Últimas ejecuciones" },

    // History
    HistoryTitle => { en: "History", es: "Historial" },
    HistoryEmpty => { en: "No exports yet", es: "Aún no hay exportaciones" },
    HistoryEmptyHint => {
        en: "Every conversion is recorded here with its artifacts so you can reopen or restore it.",
        es: "Cada conversión queda aquí con sus artefactos para reabrirla o restaurarla."
    },
    HistoryVersion => { en: "Version", es: "Versión" },
    HistoryStatus => { en: "Status", es: "Estado" },
    HistoryFormats => { en: "Formats", es: "Formatos" },
    HistoryDuration => { en: "Duration", es: "Duración" },
    HistorySize => { en: "Size", es: "Tamaño" },
    HistoryTheme => { en: "Theme", es: "Tema" },
    HistoryDocuments => { en: "Documents", es: "Documentos" },
    HistoryWarnings => { en: "Warnings", es: "Avisos" },
    HistoryCreatedAt => { en: "Created", es: "Fecha" },
    HistoryNote => { en: "Note", es: "Nota" },
    HistoryPin => { en: "Pin", es: "Fijar" },
    HistoryUnpin => { en: "Unpin", es: "Quitar" },
    HistoryReopen => { en: "Open output", es: "Abrir salida" },
    HistoryReveal => { en: "Show artifact", es: "Mostrar artefacto" },
    HistoryReexport => { en: "Re-export", es: "Re-exportar" },
    HistoryRestoreConfig => { en: "Restore config", es: "Restaurar configuración" },
    HistoryDeleteConfirm => { en: "Delete this revision and its artifacts?", es: "¿Eliminar esta revisión y sus artefactos?" },
    HistoryArtifacts => { en: "Artifacts", es: "Artefactos" },
    HistoryRevision => { en: "Revision", es: "Revisión" },
    HistorySelectHint => { en: "Select a revision to inspect it.", es: "Selecciona una revisión para inspeccionarla." },
    HistoryRefresh => { en: "Refresh history", es: "Actualizar historial" },

    // Themes
    ThemesTitle => { en: "Themes", es: "Temas" },
    ThemesAppTab => { en: "App appearance", es: "Apariencia de la app" },
    ThemesEngineTab => { en: "Document themes", es: "Temas del documento" },
    ThemesLight => { en: "Paper (light)", es: "Papel (claro)" },
    ThemesDark => { en: "Ink (dark)", es: "Tinta (oscuro)" },
    ThemesBuiltin => { en: "Built in", es: "Integrados" },
    ThemesCustom => { en: "Custom", es: "Personalizados" },
    ThemesCreate => { en: "Create theme", es: "Crear tema" },
    ThemesImport => { en: "Import", es: "Importar" },
    ThemesExport => { en: "Export", es: "Exportar" },
    ThemesDuplicate => { en: "Duplicate", es: "Duplicar" },
    ThemesDeleteConfirm => { en: "Delete this custom theme?", es: "¿Eliminar este tema personalizado?" },
    ThemesPreview => { en: "Preview", es: "Vista previa" },
    ThemesAppHint => {
        en: "Flat surfaces, no shadows, no gradients, no decorative borders. Theme tokens are versioned JSON files.",
        es: "Superficies planas, sin sombras, gradientes ni bordes decorativos. Los tokens son archivos JSON versionados."
    },
    ThemesEngineHint => {
        en: "These themes style the generated PDF, EPUB, and Kindle files using the engine's theme system.",
        es: "Estos temas dan estilo a los PDF, EPUB y Kindle generados con el sistema de temas del motor."
    },
    ThemesSampleTitle => { en: "A clean page", es: "Una página limpia" },
    ThemesSampleBody => {
        en: "The quick brown fox jumps over the lazy dog.",
        es: "El veloz murciélago hindú comía feliz cardillo y kiwi."
    },
    ThemesSelectHint => { en: "Click a theme to apply it.", es: "Haz clic en un tema para aplicarlo." },
    ThemesActive => { en: "Active", es: "Activo" },

    // Settings
    SettingsTitle => { en: "Settings", es: "Ajustes" },
    SettingsGeneral => { en: "General", es: "General" },
    SettingsLanguage => { en: "Interface language", es: "Idioma de la interfaz" },
    SettingsLanguageHint => {
        en: "Changes apply immediately to every screen.",
        es: "Los cambios se aplican al instante en todas las pantallas."
    },
    SettingsEditor => { en: "Editor", es: "Editor" },
    SettingsAutosave => { en: "Autosave", es: "Guardado automático" },
    SettingsAutosaveHint => {
        en: "Saves after a short pause while you type.",
        es: "Guarda tras una pausa breve mientras escribes."
    },
    SettingsWordWrap => { en: "Word wrap", es: "Ajuste de línea" },
    SettingsLineNumbers => { en: "Line numbers", es: "Números de línea" },
    SettingsFolding => { en: "Code folding", es: "Plegado de código" },
    SettingsRetention => { en: "History retention", es: "Retención del historial" },
    SettingsRetentionMaxVersions => { en: "Versions to keep", es: "Versiones a conservar" },
    SettingsRetentionHint => {
        en: "Older unpinned revisions and their artifacts are pruned after each conversion.",
        es: "Las revisiones antiguas sin fijar y sus artefactos se depuran tras cada conversión."
    },
    SettingsEngine => { en: "Engine", es: "Motor" },
    SettingsEnginePath => { en: "Engine binary", es: "Binario del motor" },
    SettingsEnginePathHint => {
        en: "Leave empty to auto-detect the bundled binary or `pretty-converter` on PATH.",
        es: "Déjalo vacío para detectar el binario empaquetado o `pretty-converter` en PATH."
    },
    SettingsEngineAutoPlaceholder => { en: "Auto-detect", es: "Detección automática" },
    SettingsEngineStatus => { en: "Engine status", es: "Estado del motor" },
    SettingsChromePath => { en: "Chrome / Chromium", es: "Chrome / Chromium" },
    SettingsCalibrePath => { en: "Calibre ebook-convert", es: "Calibre ebook-convert" },
    SettingsPathsHint => {
        en: "Optional. The engine auto-detects Chrome and downloads a headless build when missing.",
        es: "Opcional. El motor detecta Chrome y descarga una versión headless si falta."
    },
    SettingsAbout => { en: "About", es: "Acerca de" },
    SettingsVersion => { en: "Version {version}", es: "Versión {version}" },
    SettingsSave => { en: "Save settings", es: "Guardar ajustes" },
    SettingsSaved => { en: "Settings saved", es: "Ajustes guardados" },

    // Engine / errors
    EngineNotFound => { en: "Could not find the pretty-converter engine binary.", es: "No se encontró el binario pretty-converter del motor." },
    EngineVersionUnknown => { en: "unknown", es: "desconocida" },
    EngineExited => { en: "Engine exited with code {code}.", es: "El motor terminó con código {code}." },
    EngineInvalidJson => { en: "The engine returned invalid JSON.", es: "El motor devolvió JSON inválido." },
    EngineSpawnFailed => { en: "Could not start the engine process.", es: "No se pudo iniciar el proceso del motor." },
    ErrorDetail => { en: "Details", es: "Detalles" },
    FormatBytes => { en: "{value} {unit}", es: "{value} {unit}" },
    UnitBytes => { en: "B", es: "B" },
    UnitKilobytes => { en: "KB", es: "KB" },
    UnitMegabytes => { en: "MB", es: "MB" },
    UnitGigabytes => { en: "GB", es: "GB" },
    UnitSeconds => { en: "s", es: "s" },
    UnitMilliseconds => { en: "ms", es: "ms" },
}

/// Translate a static message in `locale`.
///
/// ```
/// use cs_i18n::{Key, Locale, t};
/// assert_eq!(t(Locale::Es, Key::NavDocuments), "Documentos");
/// assert_eq!(t(Locale::En, Key::NavDocuments), "Documents");
/// ```
#[must_use]
pub const fn t(locale: Locale, key: Key) -> &'static str {
    text(locale, key)
}

/// Translate `key` and replace `{name}` placeholders with the supplied values.
///
/// Unmatched placeholders are left intact so missing arguments are visible in
/// the UI instead of silently disappearing.
#[must_use]
pub fn t_args(locale: Locale, key: Key, args: &[(&str, &str)]) -> String {
    let template = text(locale, key);
    if args.is_empty() || !template.contains('{') {
        return template.to_owned();
    }
    let mut out = template.to_owned();
    for (name, value) in args {
        let placeholder = format!("{{{name}}}");
        if out.contains(&placeholder) {
            out = out.replace(&placeholder, value);
        }
    }
    out
}

/// Format a byte count with locale-aware decimal separators.
#[must_use]
pub fn format_bytes(locale: Locale, bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    let (value, unit) = if bytes < 1024 {
        return t_args(
            locale,
            Key::FormatBytes,
            &[
                ("value", &bytes.to_string()),
                ("unit", t(locale, Key::UnitBytes)),
            ],
        );
    } else if (bytes as f64) < KIB * KIB {
        (bytes as f64 / KIB, Key::UnitKilobytes)
    } else if (bytes as f64) < KIB * KIB * KIB {
        (bytes as f64 / (KIB * KIB), Key::UnitMegabytes)
    } else {
        (bytes as f64 / (KIB * KIB * KIB), Key::UnitGigabytes)
    };
    let formatted = format_decimal(locale, value, 1);
    t_args(
        locale,
        Key::FormatBytes,
        &[("value", &formatted), ("unit", t(locale, unit))],
    )
}

/// Format a duration in milliseconds as seconds or milliseconds.
#[must_use]
pub fn format_duration(locale: Locale, millis: u64) -> String {
    if millis < 1000 {
        t_args(
            locale,
            Key::FormatBytes,
            &[
                ("value", &millis.to_string()),
                ("unit", t(locale, Key::UnitMilliseconds)),
            ],
        )
    } else {
        let seconds = format_decimal(locale, millis as f64 / 1000.0, 1);
        t_args(
            locale,
            Key::FormatBytes,
            &[("value", &seconds), ("unit", t(locale, Key::UnitSeconds))],
        )
    }
}

fn format_decimal(locale: Locale, value: f64, decimals: usize) -> String {
    let raw = format!("{value:.decimals$}");
    if locale == Locale::Es {
        raw.replace('.', ",")
    } else {
        raw
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn every_key_is_non_empty_in_both_locales() {
        for &key in Key::ALL {
            for locale in Locale::ALL {
                assert!(
                    !t(locale, key).trim().is_empty(),
                    "{locale:?} {key:?} is empty"
                );
            }
        }
    }

    #[test]
    fn spanish_and_english_differ_where_expected() {
        assert_eq!(t(Locale::En, Key::NavDocuments), "Documents");
        assert_eq!(t(Locale::Es, Key::NavDocuments), "Documentos");
        assert_eq!(t(Locale::Es, Key::CommonSave), "Guardar");
    }

    #[test]
    fn parses_locale_tags() {
        assert_eq!(Locale::from_code("es-MX"), Some(Locale::Es));
        assert_eq!(Locale::from_code("en_US.UTF-8"), Some(Locale::En));
        assert_eq!(Locale::from_code("fr"), None);
        assert_eq!(Locale::from_code(""), None);
    }

    #[test]
    fn interpolates_named_arguments_without_touching_missing_ones() {
        let out = t_args(
            Locale::Es,
            Key::ConvertCompleted,
            &[("format", "PDF"), ("duration", "0,3 s")],
        );
        assert_eq!(out, "PDF terminado en 0,3 s");
        let missing = t_args(Locale::En, Key::DocumentsWords, &[]);
        assert_eq!(missing, "{count} words");
        let half = t_args(Locale::En, Key::DocumentsWords, &[("count", "42")]);
        assert_eq!(half, "42 words");
    }

    #[test]
    fn formats_bytes_and_durations() {
        assert_eq!(format_bytes(Locale::En, 512), "512 B");
        assert_eq!(format_bytes(Locale::En, 2048), "2.0 KB");
        assert_eq!(format_bytes(Locale::Es, 2048), "2,0 KB");
        assert_eq!(format_bytes(Locale::En, 5 * 1024 * 1024), "5.0 MB");
        assert_eq!(format_duration(Locale::En, 250), "250 ms");
        assert_eq!(format_duration(Locale::Es, 1500), "1,5 s");
    }

    #[test]
    fn native_names_and_codes_cover_every_locale() {
        for locale in Locale::ALL {
            assert_eq!(Locale::from_code(locale.code()), Some(locale));
            assert!(
                !locale.native_name().is_empty(),
                "native name should not be empty"
            );
        }
    }
}
