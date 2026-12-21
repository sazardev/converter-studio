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
    NavDocuments => { en: "Notebook", es: "Cuaderno" },
    NavConvert => { en: "Convert", es: "Convertir" },
    NavHistory => { en: "History", es: "Historial" },
    NavThemes => { en: "Themes", es: "Temas" },
    NavDoctor => { en: "Doctor", es: "Doctor" },
    NavSettings => { en: "Settings", es: "Ajustes" },

    // Shared actions
    CommonSave => { en: "Save", es: "Guardar" },
    CommonCancel => { en: "Cancel", es: "Cancelar" },
    CommonOpen => { en: "Open", es: "Abrir" },
    CommonBack => { en: "Back", es: "Atrás" },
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
    CommandSwitchLanguage => { en: "Switch language", es: "Cambiar idioma" },
    CommandPalettePlaceholder => { en: "Type a command…", es: "Escribe un comando…" },
    CommandPaletteAria => { en: "Command palette", es: "Paleta de comandos" },
    CommonTheme => { en: "Theme", es: "Tema" },
    CommonYes => { en: "Yes", es: "Sí" },
    CommonNo => { en: "No", es: "No" },

    // Welcome / project
    WelcomeTitle => { en: "Books, built fast.", es: "Libros, hechos rápido." },
    WelcomeSubtitle => {
        en: "Start a notebook, write chapter by chapter, and export print-ready PDF, EPUB, and Kindle files.",
        es: "Crea un cuaderno, escribe capítulo a capítulo y exporta PDF, EPUB y Kindle listos para imprimir."
    },
    WelcomeProjectPath => { en: "Notebook folder", es: "Carpeta del cuaderno" },
    WelcomeProjectPathPlaceholder => { en: "/path/to/your/book", es: "/ruta/a/tu/libro" },
    WelcomeOpenProject => { en: "Open notebook", es: "Abrir cuaderno" },
    WelcomeNewProject => { en: "New notebook", es: "Nuevo cuaderno" },
    WelcomeImportProject => { en: "Import folder", es: "Importar carpeta" },
    WelcomeRecent => { en: "Recent notebooks", es: "Cuadernos recientes" },
    WelcomeNoRecent => { en: "No recent notebooks yet.", es: "Todavía no hay cuadernos recientes." },
    WelcomeEngineMissing => { en: "Engine not found", es: "Motor no encontrado" },
    WelcomeEngineMissingHint => {
        en: "Set the engine binary in Settings or run `make engine` in the repository.",
        es: "Configura el binario del motor en Ajustes o ejecuta `make engine` en el repositorio."
    },
    WelcomeOpenError => { en: "Could not open notebook", es: "No se pudo abrir el cuaderno" },
    WelcomeNewProjectName => { en: "Book title", es: "Título del libro" },
    WelcomeNewProjectDir => { en: "Notebook folder", es: "Carpeta del cuaderno" },
    WelcomeNewProjectCreate => { en: "Create notebook", es: "Crear cuaderno" },

    // Sidebar / chrome
    SidebarWorkspace => { en: "Workspace", es: "Espacio" },
    SidebarToggle => { en: "Toggle sidebar", es: "Mostrar u ocultar barra lateral" },
    SidebarProject => { en: "Notebook", es: "Cuaderno" },
    SidebarNoProject => { en: "No notebook open", es: "Sin cuaderno abierto" },
    SidebarEngine => { en: "Engine", es: "Motor" },
    SidebarEngineReady => { en: "Engine ready", es: "Motor listo" },
    SidebarEngineMissing => { en: "Engine missing", es: "Motor ausente" },
    HeaderChangeProject => { en: "Switch notebook", es: "Cambiar cuaderno" },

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

    // Notebook / chapters
    NotebookChapters => { en: "Chapters", es: "Capítulos" },
    NotebookStats => {
        en: "{chapters} chapters · {words} words · {minutes} min read",
        es: "{chapters} capítulos · {words} palabras · {minutes} min de lectura"
    },
    NotebookProgress => { en: "Writing progress", es: "Progreso de escritura" },
    NotebookDoneCount => {
        en: "{done} of {total} chapters done",
        es: "{done} de {total} capítulos listos"
    },
    NotebookNewChapter => { en: "New chapter", es: "Nuevo capítulo" },
    NotebookAddChapter => { en: "Add", es: "Añadir" },
    NotebookChapterTitlePlaceholder => { en: "Chapter title", es: "Título del capítulo" },
    NotebookTemplateLabel => { en: "Template", es: "Plantilla" },
    NotebookEmptyTitle => { en: "No chapters yet", es: "Aún no hay capítulos" },
    NotebookEmptyHint => {
        en: "Create one below.",
        es: "Crea uno abajo."
    },
    NotebookTemplateBlank => { en: "Blank", es: "En blanco" },
    NotebookTemplateBlankHint => {
        en: "Just a title, ready for your own words.",
        es: "Solo un título, listo para tus palabras."
    },
    NotebookTemplateChapter => { en: "Chapter", es: "Capítulo" },
    NotebookTemplateChapterHint => {
        en: "Overview, key ideas, and a closing summary.",
        es: "Panorama, ideas clave y un resumen de cierre."
    },
    NotebookTemplateEssay => { en: "Essay", es: "Ensayo" },
    NotebookTemplateEssayHint => {
        en: "Introduction, arguments, conclusion, and references.",
        es: "Introducción, argumentos, conclusión y referencias."
    },
    NotebookTemplateNotes => { en: "Study notes", es: "Apuntes" },
    NotebookTemplateNotesHint => {
        en: "Key ideas, definitions, review questions, and summary.",
        es: "Ideas clave, definiciones, preguntas de repaso y resumen."
    },
    NotebookTemplateBlog => { en: "Blog post", es: "Artículo" },
    NotebookTemplateBlogHint => {
        en: "Hook, main points, and a closing thought.",
        es: "Gancho, puntos principales y un cierre."
    },
    NotebookTemplateTutorial => { en: "Tutorial", es: "Tutorial" },
    NotebookTemplateTutorialHint => {
        en: "What you will learn, numbered steps, tips, and next steps.",
        es: "Qué vas a aprender, pasos numerados, consejos y siguientes pasos."
    },

    // Chapter status
    ChapterStatusLabel => { en: "Chapter status", es: "Estado del capítulo" },
    ChapterStatusDraft => { en: "Draft", es: "Borrador" },
    ChapterStatusInProgress => { en: "In progress", es: "En progreso" },
    ChapterStatusDone => { en: "Done", es: "Listo" },
    ChapterDefaultTitle => { en: "Chapter {number}", es: "Capítulo {number}" },

    // Writer editor
    EditorPlaceholder => {
        en: "Start writing your chapter…",
        es: "Empieza a escribir tu capítulo…"
    },
    EditorModeWrite => { en: "Write", es: "Escribir" },
    EditorModeSplit => { en: "Split", es: "Dividir" },
    EditorModeRead => { en: "Preview", es: "Vista previa" },
    EditorPublish => { en: "Publish", es: "Publicar" },
    EditorRename => { en: "Rename", es: "Renombrar" },
    EditorRenamePlaceholder => { en: "Chapter title", es: "Título del capítulo" },
    EditorMoveUp => { en: "Move up", es: "Subir" },
    EditorMoveDown => { en: "Move down", es: "Bajar" },
    EditorReadingTime => { en: "{minutes} min read", es: "{minutes} min de lectura" },
    EditorFontSmaller => { en: "Smaller text", es: "Texto más pequeño" },
    EditorFontLarger => { en: "Larger text", es: "Texto más grande" },
    EditorActionHeading1 => { en: "Heading 1", es: "Título 1" },
    EditorActionHeading2 => { en: "Heading 2", es: "Título 2" },
    EditorActionHeading3 => { en: "Heading 3", es: "Título 3" },
    EditorActionBold => { en: "Bold", es: "Negrita" },
    EditorActionItalic => { en: "Italic", es: "Cursiva" },
    EditorActionCode => { en: "Code", es: "Código" },
    EditorActionQuote => { en: "Quote", es: "Cita" },
    EditorActionBulletList => { en: "Bullet list", es: "Lista con viñetas" },
    EditorActionNumberedList => { en: "Numbered list", es: "Lista numerada" },
    EditorActionLink => { en: "Link", es: "Enlace" },
    EditorActionDivider => { en: "Divider", es: "Separador" },
    EditorSlashHint => { en: "Type '/' for commands", es: "Escribe '/' para comandos" },
    EditorAddBlock => { en: "Add block", es: "Añadir bloque" },
    SlashText => { en: "Text", es: "Texto" },
    SlashCallout => { en: "Callout", es: "Aviso" },
    SlashNoResults => { en: "No matches", es: "Sin coincidencias" },
    SlashMenuAria => { en: "Block commands", es: "Comandos de bloque" },
    EditorPropertyStatus => { en: "Status", es: "Estado" },
    EditorPropertyDetails => { en: "Details", es: "Detalles" },
    EditorEmptyHint => {
        en: "Pick a chapter in the sidebar, or create a new one to start writing.",
        es: "Elige un capítulo en la barra lateral o crea uno nuevo para empezar a escribir."
    },
    EditorDraftRecovered => {
        en: "Recovered unsaved changes from local memory",
        es: "Cambios sin guardar recuperados de la memoria local"
    },
    EditorPreviewEmpty => {
        en: "Nothing to preview yet — start writing and it will appear here.",
        es: "Aún no hay nada que mostrar: empieza a escribir y aparecerá aquí."
    },
    EditorAria => { en: "Chapter editor", es: "Editor del capítulo" },
    EditorCalloutTip => { en: "Tip", es: "Consejo" },
    EditorCalloutNote => { en: "Note", es: "Nota" },
    EditorCalloutWarning => { en: "Warning", es: "Aviso" },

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
    ConvertTheme => { en: "Theme", es: "Tema" },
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
    ConvertTrustShort => { en: "Trusted sources only.", es: "Solo fuentes de confianza." },
    ConvertRun => { en: "Convert", es: "Convertir" },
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
        en: "Conversions appear here.",
        es: "Las conversiones aparecen aquí."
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
    HistoryReopen => { en: "Open", es: "Abrir" },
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
    SettingsAppearance => { en: "Appearance", es: "Apariencia" },
    SettingsAppTheme => { en: "App theme", es: "Tema de la app" },
    SettingsOmarchyInherit => {
        en: "Inherits your current Omarchy UI theme, adapted for light and dark.",
        es: "Hereda tu tema UI actual de Omarchy, adaptado para claro y oscuro."
    },
    SettingsOmarchyDetected => { en: "{name} · {mode}", es: "{name} · {mode}" },
    SettingsOmarchyDark => { en: "dark", es: "oscuro" },
    SettingsOmarchyLight => { en: "light", es: "claro" },
    SettingsOmarchyMissing => {
        en: "Omarchy theme not detected — using Paper fallback",
        es: "Tema de Omarchy no detectado — usando Paper"
    },
    SettingsOmarchyReload => { en: "Reload theme", es: "Recargar tema" },
    SettingsLanguage => { en: "Interface language", es: "Idioma de la interfaz" },
    SettingsLanguageHint => {
        en: "Changes apply immediately to every screen.",
        es: "Los cambios se aplican al instante en todas las pantallas."
    },
    SettingsEditor => { en: "Editor", es: "Editor" },
    SettingsEditorSize => { en: "Editor text size", es: "Tamaño del texto del editor" },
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

    // Custom file explorer & folder adoption
    ExplorerModeOpen => { en: "Open", es: "Abrir" },
    ExplorerModeNew => { en: "New", es: "Nuevo" },
    ExplorerModeImport => { en: "Import", es: "Importar" },
    ExplorerUp => { en: "Up", es: "Subir" },
    ExplorerHome => { en: "Home", es: "Inicio" },
    ExplorerPathPlaceholder => {
        en: "Type a folder path and press Enter",
        es: "Escribe una ruta y pulsa Enter"
    },
    ExplorerEmpty => { en: "No subfolders here", es: "No hay subcarpetas aquí" },
    ExplorerProjectBadge => { en: "Notebook", es: "Cuaderno" },
    ExplorerLoading => { en: "Reading folder…", es: "Leyendo carpeta…" },
    ExplorerCurrentProject => { en: "Notebook detected", es: "Cuaderno detectado" },
    ExplorerCurrentNotProject => { en: "Not a notebook yet", es: "Aún no es un cuaderno" },
    ExplorerCurrentDocs => { en: "{count} documents", es: "{count} documentos" },
    ExplorerOpenAction => { en: "Open this notebook", es: "Abrir este cuaderno" },
    ExplorerOpenNotProject => {
        en: "This folder has no notebook config. Switch to Import to turn it into one.",
        es: "Esta carpeta no tiene config de cuaderno. Cambia a Importar para convertirla."
    },
    ExplorerNewNameLabel => { en: "Notebook name", es: "Nombre del cuaderno" },
    ExplorerNewNamePlaceholder => { en: "My Book", es: "Mi libro" },
    ExplorerNewDestination => {
        en: "Will be created at {path}",
        es: "Se creará en {path}"
    },
    ExplorerNewNameRequired => {
        en: "Enter a notebook name",
        es: "Escribe un nombre de cuaderno"
    },
    ExplorerTargetExists => {
        en: "A folder with that name already exists here.",
        es: "Ya existe una carpeta con ese nombre aquí."
    },
    ExplorerImportAdopt => { en: "Adopt here", es: "Adoptar aquí" },
    ExplorerImportCopy => { en: "Copy to new notebook", es: "Copiar a nuevo cuaderno" },
    ExplorerImportAdoptHint => {
        en: "Keeps documents in place and creates go-pretty-converter.yml.",
        es: "Mantiene los documentos y crea go-pretty-converter.yml."
    },
    ExplorerImportCopyHint => {
        en: "Copies documents into a new notebook folder next to this one.",
        es: "Copia los documentos a un cuaderno nuevo junto a esta carpeta."
    },
    ExplorerImportAdoptAction => { en: "Turn into notebook", es: "Convertir en cuaderno" },
    ExplorerImportCopyAction => { en: "Copy into new notebook", es: "Copiar a nuevo cuaderno" },
    ExplorerImportNoDocs => {
        en: "No .md, .mdx or .txt documents found here.",
        es: "No hay documentos .md, .mdx o .txt aquí."
    },
    ExplorerImportAlreadyProject => {
        en: "Already a notebook — it will open as-is.",
        es: "Ya es un cuaderno — se abrirá tal cual."
    },

    // Workspace Doctor
    DoctorHint => {
        en: "Checks the engine, settings and notebook health, and adjusts safe issues.",
        es: "Revisa el motor, los ajustes y la salud del cuaderno, y ajusta lo seguro."
    },
    DoctorRunAgain => { en: "Check again", es: "Revisar de nuevo" },
    DoctorFix => { en: "Adjust", es: "Ajustar" },
    DoctorFixAll => { en: "Adjust all", es: "Ajustar todo" },
    DoctorRunning => { en: "Checking…", es: "Revisando…" },
    DoctorAllGood => { en: "All checks passed", es: "Todo en orden" },
    DoctorAllGoodHint => {
        en: "Engine, settings and notebook look healthy.",
        es: "Motor, ajustes y cuaderno se ven saludables."
    },
    DoctorSummary => {
        en: "{errors} errors · {warnings} warnings · {fixable} adjustable",
        es: "{errors} errores · {warnings} avisos · {fixable} ajustables"
    },
    DoctorFixed => {
        en: "Applied {count} adjustment(s)",
        es: "Se aplicaron {count} ajuste(s)"
    },
    DoctorEngineMeta => { en: "Engine {version} · {path}", es: "Motor {version} · {path}" },
    DoctorEngineMissing => { en: "Engine not found", es: "Motor no encontrado" },
    DoctorEngineMissingDetail => {
        en: "Install the engine or set its path in Settings › Engine.",
        es: "Instala el motor o configura su ruta en Ajustes › Motor."
    },
    DoctorEngineOverrideMissing => { en: "Engine path not found", es: "Ruta del motor no encontrada" },
    DoctorChromeOverrideMissing => { en: "Chrome path not found", es: "Ruta de Chrome no encontrada" },
    DoctorCalibreOverrideMissing => { en: "Calibre path not found", es: "Ruta de Calibre no encontrada" },
    DoctorOverrideMissingDetail => { en: "{path} does not exist.", es: "{path} no existe." },
    DoctorRecentMissing => { en: "Missing recent notebooks", es: "Cuadernos recientes ausentes" },
    DoctorRecentMissingDetail => {
        en: "{count} recent folder(s) no longer exist.",
        es: "{count} carpeta(s) reciente(s) ya no existen."
    },
    DoctorOmarchyMissing => { en: "Omarchy theme not detected", es: "Tema de Omarchy no detectado" },
    DoctorOmarchyMissingDetail => {
        en: "The app follows Omarchy, but colors.toml was not found.",
        es: "La app hereda de Omarchy, pero no se encontró colors.toml."
    },
    DoctorAppThemeMissing => { en: "App theme unavailable", es: "Tema de la app no disponible" },
    DoctorAppThemeMissingDetail => {
        en: "Theme {theme} is not installed.",
        es: "El tema {theme} no está instalado."
    },
    DoctorConfigMissing => { en: "Notebook config missing", es: "Falta la config del cuaderno" },
    DoctorConfigMissingDetail => {
        en: "Create go-pretty-converter.yml to make this folder a notebook.",
        es: "Crea go-pretty-converter.yml para convertir esta carpeta en un cuaderno."
    },
    DoctorSourceMissing => { en: "Source folder missing", es: "Falta la carpeta de origen" },
    DoctorSourceMissingDetail => {
        en: "{path} does not exist yet.",
        es: "{path} todavía no existe."
    },
    DoctorNoDocuments => { en: "No chapters yet", es: "Aún no hay capítulos" },
    DoctorNoDocumentsDetail => {
        en: "Add .mdx files or create a chapter in the notebook.",
        es: "Añade archivos .mdx o crea un capítulo en el cuaderno."
    },
    DoctorDocumentParse => { en: "Unreadable chapter", es: "Capítulo ilegible" },
    DoctorDocumentParseDetail => { en: "{file}: {message}", es: "{file}: {message}" },
    DoctorInvalidId => { en: "Invalid chapter ID", es: "ID de capítulo inválido" },
    DoctorInvalidIdDetail => {
        en: "{file} has id {id}; expected [X.Y.Z].",
        es: "{file} tiene el id {id}; se esperaba [X.Y.Z]."
    },
    DoctorDuplicateIds => { en: "Duplicate chapter IDs", es: "IDs de capítulo duplicados" },
    DoctorDuplicateIdsDetail => {
        en: "{id} is shared by {files}.",
        es: "{id} lo comparten {files}."
    },
    DoctorDraftsPending => { en: "Unsaved drafts", es: "Borradores sin guardar" },
    DoctorDraftsPendingDetail => {
        en: "{count} local draft(s) waiting to be saved.",
        es: "{count} borrador(es) local(es) esperando guardarse."
    },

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
/// assert_eq!(t(Locale::Es, Key::NavDocuments), "Cuaderno");
/// assert_eq!(t(Locale::En, Key::NavDocuments), "Notebook");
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
        assert_eq!(t(Locale::En, Key::NavDocuments), "Notebook");
        assert_eq!(t(Locale::Es, Key::NavDocuments), "Cuaderno");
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
