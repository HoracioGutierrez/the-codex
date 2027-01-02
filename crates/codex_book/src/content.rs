use crate::catalog::Catalog;

#[cfg(test)]
pub(crate) const ALL_IDS: [&str; 17] = [
    "skill.hacker-mode",
    "skill.scanner",
    "skill.write-code",
    "html.element",
    "html.attribute",
    "html.id",
    "html.button",
    "html.div",
    "html.data-attribute",
    "finding.first-creation",
    "finding.sign-01",
    "css.unknown-property",
    "world.waiting-mechanisms",
    "result.syntax-error",
    "result.denied",
    "result.unsupported",
    "result.no-effect",
];

const SOURCES: [(&str, &str); 17] = [
    (
        "skill-hacker-mode.txt",
        include_str!("../content/skill-hacker-mode.txt"),
    ),
    (
        "skill-scanner.txt",
        include_str!("../content/skill-scanner.txt"),
    ),
    (
        "skill-write-code.txt",
        include_str!("../content/skill-write-code.txt"),
    ),
    (
        "html-element.txt",
        include_str!("../content/html-element.txt"),
    ),
    (
        "html-attribute.txt",
        include_str!("../content/html-attribute.txt"),
    ),
    ("html-id.txt", include_str!("../content/html-id.txt")),
    (
        "html-button.txt",
        include_str!("../content/html-button.txt"),
    ),
    ("html-div.txt", include_str!("../content/html-div.txt")),
    (
        "html-data-attribute.txt",
        include_str!("../content/html-data-attribute.txt"),
    ),
    (
        "finding-first-creation.txt",
        include_str!("../content/finding-first-creation.txt"),
    ),
    (
        "finding-sign-01.txt",
        include_str!("../content/finding-sign-01.txt"),
    ),
    (
        "css-unknown-property.txt",
        include_str!("../content/css-unknown-property.txt"),
    ),
    (
        "world-waiting-mechanisms.txt",
        include_str!("../content/world-waiting-mechanisms.txt"),
    ),
    (
        "result-syntax-error.txt",
        include_str!("../content/result-syntax-error.txt"),
    ),
    (
        "result-denied.txt",
        include_str!("../content/result-denied.txt"),
    ),
    (
        "result-unsupported.txt",
        include_str!("../content/result-unsupported.txt"),
    ),
    (
        "result-no-effect.txt",
        include_str!("../content/result-no-effect.txt"),
    ),
];

/// Un archivo mal formado es un error de arranque con el nombre del archivo.
pub fn catalog() -> Catalog {
    Catalog::from_sources(&SOURCES).unwrap_or_else(|e| panic!("Codex: contenido inválido en {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lo que las entradas dicen que se puede escribir es lo que se puede aprender (D-207).
    #[test]
    fn the_writable_attributes_are_the_ones_that_can_be_learned() {
        let catalog = catalog();
        let text = |id: &str| {
            let entry = catalog.get(id).unwrap();
            entry
                .sections
                .iter()
                .map(|(_, body)| body.as_str())
                .collect::<Vec<_>>()
                .join("\n")
        };
        for id in ["html.attribute", "result.unsupported"] {
            let body = text(id);
            assert!(!body.contains("class, type"), "{id}: {body}");
            assert!(body.contains("id y data-material"), "{id}: {body}");
            assert!(body.contains("ya viste en un objeto"), "{id}: {body}");
        }
        assert!(text("html.data-attribute").contains("solo data-material"));
    }

    #[test]
    fn every_embedded_entry_parses() {
        assert!(Catalog::from_sources(&SOURCES).is_ok());
    }

    #[test]
    fn ids_are_unique_and_match_all_ids() {
        let cat = catalog();
        let ids: Vec<&str> = cat.entries.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ALL_IDS);
    }

    #[test]
    fn the_initial_entries_are_the_three_skills_and_html_element() {
        let cat = catalog();
        let initial: Vec<&str> = cat
            .entries
            .iter()
            .filter(|e| e.initial)
            .map(|e| e.id.as_str())
            .collect();
        assert_eq!(
            initial,
            [
                "skill.hacker-mode",
                "skill.scanner",
                "skill.write-code",
                "html.element"
            ]
        );
    }

    #[test]
    fn the_only_teaser_is_the_css_entry() {
        let cat = catalog();
        let teasers: Vec<_> = cat.entries.iter().filter(|e| e.teaser).collect();
        assert_eq!(teasers.len(), 1);
        assert_eq!(teasers[0].id, "css.unknown-property");
    }

    #[test]
    fn every_concept_has_in_the_game_and_every_finding_has_what_it_is() {
        use crate::catalog::EntryKind;
        for e in &catalog().entries {
            let need = match e.kind {
                EntryKind::Concept => "En el juego",
                EntryKind::Finding => "Qué es",
                EntryKind::Skill => "Cómo se usa",
            };
            assert!(e.section(need).is_some(), "{}", e.id);
        }
    }

    #[test]
    fn no_entry_is_empty() {
        for e in &catalog().entries {
            for (name, text) in &e.sections {
                assert!(!text.is_empty(), "{}: sección vacía `{name}`", e.id);
            }
        }
    }
}
