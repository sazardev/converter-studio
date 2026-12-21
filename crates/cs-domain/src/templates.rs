//! Writer-friendly starter templates for new chapters.
//!
//! Bodies are localized so students and writers get a calm, ready-to-fill
//! structure in their own language without leaving the editor.

use cs_i18n::Locale;

/// Starter template offered when creating a chapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TemplateKind {
    /// Title only.
    Blank,
    /// Structured book chapter.
    #[default]
    Chapter,
    /// Student essay with references.
    Essay,
    /// Class or study notes.
    Notes,
    /// Short blog post.
    Blog,
    /// Step-by-step tutorial.
    Tutorial,
}

impl TemplateKind {
    /// Every template in picker order.
    pub const ALL: [Self; 6] = [
        Self::Blank,
        Self::Chapter,
        Self::Essay,
        Self::Notes,
        Self::Blog,
        Self::Tutorial,
    ];

    /// Stable identifier used for persistence and UI keys.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Blank => "blank",
            Self::Chapter => "chapter",
            Self::Essay => "essay",
            Self::Notes => "notes",
            Self::Blog => "blog",
            Self::Tutorial => "tutorial",
        }
    }
}

/// Render the starter body for `title` in `locale`.
pub fn body(locale: Locale, kind: TemplateKind, title: &str) -> String {
    let title = title.trim();
    let title = if title.is_empty() { "Untitled" } else { title };
    let heading = format!("# {title}\n");
    match (locale, kind) {
        (_, TemplateKind::Blank) => format!("{heading}\n"),
        (Locale::En, TemplateKind::Chapter) => {
            format!("{heading}\n## Overview\n\n## Key ideas\n\n- \n\n## Summary\n")
        },
        (Locale::Es, TemplateKind::Chapter) => {
            format!("{heading}\n## Panorama\n\n## Ideas clave\n\n- \n\n## Resumen\n")
        },
        (Locale::En, TemplateKind::Essay) => format!(
            "{heading}\n## Introduction\n\n## Arguments\n\n1. \n2. \n3. \n\n## Conclusion\n\n## References\n"
        ),
        (Locale::Es, TemplateKind::Essay) => format!(
            "{heading}\n## Introducción\n\n## Argumentos\n\n1. \n2. \n3. \n\n## Conclusión\n\n## Referencias\n"
        ),
        (Locale::En, TemplateKind::Notes) => format!(
            "{heading}\n## Key ideas\n\n- \n\n## Definitions\n\n- **Term**: definition\n\n## Questions to review\n\n- \n\n## Summary\n"
        ),
        (Locale::Es, TemplateKind::Notes) => format!(
            "{heading}\n## Ideas clave\n\n- \n\n## Definiciones\n\n- **Término**: definición\n\n## Preguntas de repaso\n\n- \n\n## Resumen\n"
        ),
        (Locale::En, TemplateKind::Blog) => {
            format!("{heading}\n## Hook\n\n## Main points\n\n## Closing thought\n")
        },
        (Locale::Es, TemplateKind::Blog) => {
            format!("{heading}\n## Gancho\n\n## Puntos principales\n\n## Cierre\n")
        },
        (Locale::En, TemplateKind::Tutorial) => format!(
            "{heading}\n## What you will learn\n\n## Steps\n\n1. \n2. \n3. \n\n## Tips\n\n## Next steps\n"
        ),
        (Locale::Es, TemplateKind::Tutorial) => format!(
            "{heading}\n## Qué vas a aprender\n\n## Pasos\n\n1. \n2. \n3. \n\n## Consejos\n\n## Siguientes pasos\n"
        ),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn every_template_starts_with_the_title_heading() {
        for locale in Locale::ALL {
            for kind in TemplateKind::ALL {
                let text = body(locale, kind, "My Chapter");
                assert!(text.starts_with("# My Chapter\n"), "{locale:?} {kind:?}");
                assert!(text.len() > "# My Chapter\n".len(), "{locale:?} {kind:?}");
            }
        }
    }

    #[test]
    fn templates_are_localized() {
        let chapter_en = body(Locale::En, TemplateKind::Chapter, "T");
        let chapter_es = body(Locale::Es, TemplateKind::Chapter, "T");
        assert!(chapter_en.contains("## Key ideas"));
        assert!(chapter_es.contains("## Ideas clave"));
        assert_ne!(chapter_en, chapter_es);
        let essay_en = body(Locale::En, TemplateKind::Essay, "Essay");
        let essay_es = body(Locale::Es, TemplateKind::Essay, "Ensayo");
        assert!(essay_en.contains("## References"));
        assert!(essay_es.contains("## Referencias"));
    }

    #[test]
    fn blank_title_falls_back_to_untitled_and_ids_are_stable() {
        assert!(body(Locale::En, TemplateKind::Blank, "  ").starts_with("# Untitled\n"));
        let ids: Vec<&str> = TemplateKind::ALL.iter().map(|kind| kind.id()).collect();
        assert_eq!(
            ids,
            ["blank", "chapter", "essay", "notes", "blog", "tutorial"]
        );
    }
}
