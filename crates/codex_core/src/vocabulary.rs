//! Las piezas de HTML que el jugador ya conoce (D-205, D-207): se aprenden al verlas en un objeto
//! ya hecho y sin ellas no se puede escribir. El registro solo crece, así que morir o rehacer la
//! sala no lo toca (D-026).

use std::collections::HashSet;

use bevy::prelude::*;

/// Una pieza que se puede aprender mirando un objeto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HtmlPiece {
    Button,
    Div,
    Id,
    DataMaterial,
}

impl HtmlPiece {
    pub const ALL: [HtmlPiece; 4] = [Self::Button, Self::Div, Self::Id, Self::DataMaterial];

    /// La pieza que enseña la etiqueta `name`, en minúsculas.
    pub fn from_tag(name: &str) -> Option<HtmlPiece> {
        match name {
            "button" => Some(Self::Button),
            "div" => Some(Self::Div),
            _ => None,
        }
    }

    /// La pieza que enseña el atributo `name`, en minúsculas.
    pub fn from_attr(name: &str) -> Option<HtmlPiece> {
        match name {
            "id" => Some(Self::Id),
            "data-material" => Some(Self::DataMaterial),
            _ => None,
        }
    }
}

/// Lo que el jugador ya conoce. No tiene operación de borrado.
#[derive(Resource, Default, Debug)]
pub struct Vocabulary(HashSet<HtmlPiece>);

impl Vocabulary {
    /// Con todas las piezas conocidas.
    pub fn all() -> Vocabulary {
        Vocabulary(HtmlPiece::ALL.into_iter().collect())
    }

    /// `true` solo la primera vez que se aprende `piece`.
    pub fn learn(&mut self, piece: HtmlPiece) -> bool {
        self.0.insert(piece)
    }

    pub fn knows(&self, piece: HtmlPiece) -> bool {
        self.0.contains(&piece)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_is_learned_once_and_stays() {
        let mut known = Vocabulary::default();
        assert!(!known.knows(HtmlPiece::Button));
        assert!(known.learn(HtmlPiece::Button));
        assert!(!known.learn(HtmlPiece::Button));
        assert!(known.knows(HtmlPiece::Button) && !known.knows(HtmlPiece::Id));
    }

    #[test]
    fn only_four_names_can_be_learned() {
        assert_eq!(HtmlPiece::from_tag("button"), Some(HtmlPiece::Button));
        assert_eq!(HtmlPiece::from_tag("div"), Some(HtmlPiece::Div));
        assert_eq!(HtmlPiece::from_attr("id"), Some(HtmlPiece::Id));
        assert_eq!(
            HtmlPiece::from_attr("data-material"),
            Some(HtmlPiece::DataMaterial)
        );
        for other in ["class", "type", "data-behavior", "button"] {
            assert_eq!(HtmlPiece::from_attr(other), None, "{other}");
        }
        assert_eq!(HtmlPiece::from_tag("p"), None);
    }

    #[test]
    fn all_knows_every_piece() {
        let known = Vocabulary::all();
        assert!(HtmlPiece::ALL.iter().all(|p| known.knows(*p)));
    }
}
