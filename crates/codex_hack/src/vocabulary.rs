//! Aprender piezas de HTML al mirar un objeto (D-205, D-207).

use bevy::prelude::*;
use codex_core::{Discovered, Happened, HtmlPiece, HtmlSource, Inspected, Unscanned, Vocabulary};
use codex_html::{Element, TokenKind, highlight};

use crate::{HackMode, editor::apply_code};

/// Las piezas que muestra `html`, sin repetir y en orden de aparición. Usa el coloreado y no el
/// parser: parte del HTML del mundo está incompleto a propósito (`???`).
pub fn pieces_in(html: &str) -> Vec<HtmlPiece> {
    let html = html.to_lowercase();
    let mut pieces = Vec::new();
    for token in highlight(&html) {
        let found: Vec<HtmlPiece> = match token.kind {
            // Un tramo puede juntar `>` con la etiqueta siguiente: `><button`.
            TokenKind::Tag => token
                .text
                .split('<')
                .skip(1)
                .filter_map(|rest| {
                    let end = rest
                        .find(|c: char| !c.is_ascii_alphanumeric())
                        .unwrap_or(rest.len());
                    HtmlPiece::from_tag(&rest[..end])
                })
                .collect(),
            TokenKind::Attr => token
                .text
                .split(|c: char| c.is_whitespace() || c == '=')
                .filter_map(HtmlPiece::from_attr)
                .collect(),
            _ => Vec::new(),
        };
        for piece in found {
            if !pieces.contains(&piece) {
                pieces.push(piece);
            }
        }
    }
    pieces
}

/// La entrada del Codex de cada pieza.
fn codex_entry(piece: HtmlPiece) -> &'static str {
    match piece {
        HtmlPiece::Button => "html.button",
        HtmlPiece::Div => "html.div",
        HtmlPiece::Id => "html.id",
        HtmlPiece::DataMaterial => "html.data-attribute",
    }
}

/// Por qué no se puede escribir `element`: la primera pieza que falta, primero la etiqueta y
/// después los atributos en el orden escrito. `None` si el jugador las conoce todas.
pub(crate) fn locked_message(element: &Element, known: &Vocabulary) -> Option<String> {
    let find =
        |name: &str| format!("Todavía no conocés {name}. Buscá uno ya hecho y miralo por dentro.");
    if let Some(piece) = HtmlPiece::from_tag(&element.tag)
        && !known.knows(piece)
    {
        return Some(find(&format!("<{}>", element.tag)));
    }
    element
        .attrs
        .iter()
        .find_map(|(name, _)| match HtmlPiece::from_attr(name) {
            Some(piece) if known.knows(piece) => None,
            Some(_) => Some(find(name)),
            // Lo que no se aprende mirando no manda a buscar nada.
            None => Some(format!(
                "Todavía no conocés {name}. Por ahora no hace falta."
            )),
        })
}

/// El objeto marcado, si ya está ubicado.
type Card<'w, 's> = Query<'w, 's, &'static HtmlSource, (With<Inspected>, Without<Unscanned>)>;

/// Con el modo abierto, aprende las piezas del HTML que muestra la tarjeta.
pub(crate) fn learn_from_card(
    card: Card,
    mut known: ResMut<Vocabulary>,
    mut discovered: MessageWriter<Discovered>,
    mut happened: MessageWriter<Happened>,
) {
    let mut learned = false;
    for html in &card {
        for piece in pieces_in(&html.0) {
            if !known.knows(piece) {
                known.learn(piece);
                discovered.write(Discovered::new(codex_entry(piece)));
                learned = true;
            }
        }
    }
    if learned {
        happened.write(Happened::PieceLearned);
    }
}

pub(crate) struct VocabularyPlugin;

impl Plugin for VocabularyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Vocabulary>()
            .add_message::<Discovered>()
            .add_message::<Happened>()
            .add_systems(
                Update,
                learn_from_card
                    .before(apply_code)
                    .run_if(resource_equals(HackMode::Open)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use codex_core::{HtmlSource, Inspected, Unscanned};

    #[test]
    fn pieces_come_from_tags_and_attribute_names_only() {
        use HtmlPiece::*;
        for (html, expected) in [
            (
                r#"<div id="A" data-material="wood"></div>"#,
                vec![Div, Id, DataMaterial],
            ),
            (
                r#"<div id="A"><button id="b"></button></div>"#,
                vec![Div, Id, Button],
            ),
            (r#"<div id="GATE_01">???</div>"#, vec![Div, Id]),
            (r#"<p id="SIGN_01" ???>"#, vec![Id]),
            (r#"<BUTTON ID="x"></BUTTON>"#, vec![Button, Id]),
            (r#"<p class="button">div id</p>"#, vec![]),
            ("???", vec![]),
        ] {
            assert_eq!(pieces_in(html), expected, "{html}");
        }
    }

    /// La sala de pruebas sin saber nada, con `html` en el objeto marcado.
    fn looking_at(html: &str) -> (App, Entity) {
        let mut app = app();
        crate::seen::watch(&mut app);
        app.insert_resource(Vocabulary::default());
        let world = app.world_mut();
        let object = world
            .query_filtered::<Entity, With<Inspected>>()
            .single(world)
            .unwrap();
        world
            .entity_mut(object)
            .insert(HtmlSource(html.to_string().into()));
        (app, object)
    }

    fn knows(app: &App, piece: HtmlPiece) -> bool {
        app.world().resource::<Vocabulary>().knows(piece)
    }

    #[derive(Resource, Default)]
    struct Told(usize);

    fn count(mut happened: MessageReader<Happened>, mut told: ResMut<Told>) {
        told.0 += happened
            .read()
            .filter(|h| **h == Happened::PieceLearned)
            .count();
    }

    #[test]
    fn opening_on_an_object_teaches_its_pieces() {
        let (mut app, _) = looking_at(r#"<button id="a">x</button>"#);
        tap(&mut app, KeyCode::Tab);
        assert!(knows(&app, HtmlPiece::Button) && knows(&app, HtmlPiece::Id));
        assert!(!knows(&app, HtmlPiece::Div));
        let ids = crate::seen::ids(&app);
        for id in ["html.button", "html.id"] {
            assert!(ids.iter().any(|i| i == id), "{id}: {ids:?}");
        }
    }

    #[test]
    fn nothing_is_learned_with_the_mode_closed() {
        let (mut app, _) = looking_at(r#"<button id="a">x</button>"#);
        app.update();
        app.update();
        assert!(!knows(&app, HtmlPiece::Button));
    }

    #[test]
    fn an_unscanned_object_teaches_nothing() {
        let (mut app, object) = looking_at(r#"<button id="a">x</button>"#);
        app.world_mut().entity_mut(object).insert(Unscanned);
        tap(&mut app, KeyCode::Tab);
        app.update();
        assert!(!knows(&app, HtmlPiece::Button));
    }

    #[test]
    fn learning_is_told_once() {
        let (mut app, _) = looking_at(r#"<button id="a">x</button>"#);
        app.init_resource::<Told>().add_systems(Last, count);
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Escape);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(app.world().resource::<Told>().0, 1);
    }

    #[test]
    fn behavior_is_not_learned_by_looking() {
        let (mut app, _) = looking_at(r#"<div data-behavior="kick"></div>"#);
        tap(&mut app, KeyCode::Tab);
        assert!(knows(&app, HtmlPiece::Div));
        assert!(!knows(&app, HtmlPiece::Id) && !knows(&app, HtmlPiece::DataMaterial));
    }
}
