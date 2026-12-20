//! Builtin document theme metadata.
//!
//! The engine exposes theme names/descriptions through `theme list`; category
//! and palette hints are carried here for fast, offline UI previews. Names and
//! descriptions are verified against the engine in contract tests.

use crate::types::{ThemeSections, ThemeSummary, ThemeSwatch};

const ALL_SECTIONS: ThemeSections = ThemeSections {
    cover: true,
    toc: true,
    page_numbers: true,
    header: true,
};
const RESUME_SECTIONS: ThemeSections = ThemeSections {
    cover: false,
    toc: false,
    page_numbers: false,
    header: false,
};

struct BuiltinMeta {
    name: &'static str,
    description: &'static str,
    category: &'static str,
    background: &'static str,
    text: &'static str,
    primary: &'static str,
    accent: &'static str,
    dark: bool,
    resume: bool,
}

const BUILTINS: [BuiltinMeta; 17] = [
    BuiltinMeta {
        name: "default",
        description: "Clean, professional look that fits any technical document.",
        category: "professional",
        background: "#fafafa",
        text: "#1a1a1a",
        primary: "#4a6cf7",
        accent: "#f7a84a",
        dark: false,
        resume: false,
    },
    BuiltinMeta {
        name: "minimal",
        description: "Stripped down: smaller type, no borders, maximum simplicity.",
        category: "minimal",
        background: "#fafafa",
        text: "#222222",
        primary: "#4a6cf7",
        accent: "#f7a84a",
        dark: false,
        resume: false,
    },
    BuiltinMeta {
        name: "modern",
        description: "Sans-serif with generous whitespace and bold accent underlines.",
        category: "professional",
        background: "#f8fafc",
        text: "#0f172a",
        primary: "#6366f1",
        accent: "#e2e8f0",
        dark: false,
        resume: false,
    },
    BuiltinMeta {
        name: "classic",
        description: "Serif, traditional book layout — ink on paper.",
        category: "editorial",
        background: "#fffdf8",
        text: "#1c1c1c",
        primary: "#7a4a2b",
        accent: "#d8cfba",
        dark: false,
        resume: false,
    },
    BuiltinMeta {
        name: "corporate",
        description: "Structured blue/gray palette for client-facing reports.",
        category: "professional",
        background: "#ffffff",
        text: "#0b2545",
        primary: "#1a56db",
        accent: "#eef2f8",
        dark: false,
        resume: false,
    },
    BuiltinMeta {
        name: "dark",
        description: "Dark background with light text. Best for on-screen PDFs.",
        category: "dark",
        background: "#111827",
        text: "#f5f5f5",
        primary: "#7aa2ff",
        accent: "#ffb454",
        dark: true,
        resume: false,
    },
    BuiltinMeta {
        name: "academic",
        description: "Formal serif layout for theses, papers, and reports.",
        category: "academic",
        background: "#f4f4f2",
        text: "#14171a",
        primary: "#3b5b8c",
        accent: "#5f6368",
        dark: false,
        resume: false,
    },
    BuiltinMeta {
        name: "editorial",
        description: "Magazine-style display headings and pull-quote blockquotes.",
        category: "editorial",
        background: "#ffffff",
        text: "#1a1a1a",
        primary: "#d1495b",
        accent: "#f1f1f1",
        dark: false,
        resume: false,
    },
    BuiltinMeta {
        name: "sepia",
        description: "Warm, sepia-toned palette for long, comfortable reading sessions.",
        category: "warm",
        background: "#f2e8d5",
        text: "#3b2a1a",
        primary: "#8a5a2b",
        accent: "#cbb894",
        dark: false,
        resume: false,
    },
    BuiltinMeta {
        name: "terminal",
        description: "All-monospace, terminal-inspired look for technical references.",
        category: "technical",
        background: "#f7f7f5",
        text: "#0a0a0a",
        primary: "#158443",
        accent: "#cfd4c8",
        dark: false,
        resume: false,
    },
    BuiltinMeta {
        name: "blueprint",
        description: "Dark technical blueprint palette with monospace type and cyan highlights.",
        category: "technical",
        background: "#0f1b2d",
        text: "#eaf4fb",
        primary: "#5fd4d6",
        accent: "#f0a868",
        dark: true,
        resume: false,
    },
    BuiltinMeta {
        name: "ivy",
        description: "Classic Ivy League university letterhead: forest green and gold on cream.",
        category: "institutional",
        background: "#ffffff",
        text: "#1b3a2b",
        primary: "#2f5233",
        accent: "#a6802a",
        dark: false,
        resume: false,
    },
    BuiltinMeta {
        name: "government",
        description: "Formal official-document palette: navy and bronze, centered headings.",
        category: "institutional",
        background: "#ffffff",
        text: "#14213d",
        primary: "#14213d",
        accent: "#a6862c",
        dark: false,
        resume: false,
    },
    BuiltinMeta {
        name: "resume",
        description: "Clean, ATS-friendly sans-serif for CVs and one-pagers — no cover or TOC.",
        category: "resume",
        background: "#ffffff",
        text: "#1f2937",
        primary: "#0d9488",
        accent: "#f3f4f6",
        dark: false,
        resume: true,
    },
    BuiltinMeta {
        name: "legal",
        description: "Stark, formal brief style: black ink, no color as decoration.",
        category: "formal",
        background: "#ffffff",
        text: "#000000",
        primary: "#2b3a67",
        accent: "#bbbbbb",
        dark: false,
        resume: false,
    },
    BuiltinMeta {
        name: "latex",
        description: "Mathematical/scientific paper look with automatic section numbering.",
        category: "academic",
        background: "#ffffff",
        text: "#000000",
        primary: "#2757b0",
        accent: "#ececec",
        dark: false,
        resume: false,
    },
    BuiltinMeta {
        name: "gruvbox",
        description: "Retro warm dark palette inspired by the popular Gruvbox editor theme.",
        category: "technical",
        background: "#282828",
        text: "#ebdbb2",
        primary: "#fe8019",
        accent: "#fabd2f",
        dark: true,
        resume: false,
    },
];

/// Static catalog of builtin themes in engine order.
pub fn builtin_themes() -> Vec<ThemeSummary> {
    BUILTINS
        .iter()
        .map(|meta| ThemeSummary {
            name: meta.name.to_owned(),
            description: meta.description.to_owned(),
            category: meta.category.to_owned(),
            swatch: ThemeSwatch {
                background: meta.background.to_owned(),
                text: meta.text.to_owned(),
                primary: meta.primary.to_owned(),
                accent: meta.accent.to_owned(),
                dark: meta.dark,
            },
            sections: if meta.resume {
                RESUME_SECTIONS.clone()
            } else {
                ALL_SECTIONS.clone()
            },
        })
        .collect()
}

/// Find builtin metadata by name.
pub fn builtin_theme(name: &str) -> Option<ThemeSummary> {
    BUILTINS
        .iter()
        .find(|meta| meta.name == name)
        .map(|meta| ThemeSummary {
            name: meta.name.to_owned(),
            description: meta.description.to_owned(),
            category: meta.category.to_owned(),
            swatch: ThemeSwatch {
                background: meta.background.to_owned(),
                text: meta.text.to_owned(),
                primary: meta.primary.to_owned(),
                accent: meta.accent.to_owned(),
                dark: meta.dark,
            },
            sections: if meta.resume {
                RESUME_SECTIONS.clone()
            } else {
                ALL_SECTIONS.clone()
            },
        })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn catalog_has_all_engine_builtins() {
        let names: Vec<_> = builtin_themes().into_iter().map(|t| t.name).collect();
        assert_eq!(names.len(), 17);
        assert_eq!(names.first().map(String::as_str), Some("default"));
        assert_eq!(names.last().map(String::as_str), Some("gruvbox"));
        assert!(!builtin_theme("resume").unwrap().sections.cover);
        assert!(builtin_theme("nonexistent").is_none());
    }
}
