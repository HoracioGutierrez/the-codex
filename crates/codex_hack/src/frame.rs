//! El marco de documento: con el modo abierto, las zonas de la pantalla se ven como las etiquetas
//! de una página (D-208). Es solo dibujo: no se escriben ni se desbloquean.

use crate::HackMode;
use crate::theme::{BACKDROP, CODE_BORDER, CODE_TAG, HackFont, label};
use bevy::prelude::*;

/// Dónde empieza el `<footer>`: la cara de arriba del piso, en coordenadas de la interfaz.
pub const FOOTER_TOP: f32 = 366.;
/// Cada zona: su etiqueta, su rectángulo (izquierda, arriba, ancho, alto), la esquina donde va el
/// texto y su orden. El header y el main quedan debajo de las tarjetas; el footer y el body, encima
/// de la consola, que tapa el piso.
const ZONES: [(&str, [f32; 4], Corner, i32); 4] = [
    ("<body></body>", [0., 0., 960., 540.], Corner::Top, 8),
    (
        "<header></header>",
        [4., 4., 952., 88.],
        Corner::TopRight,
        6,
    ),
    ("<main></main>", [4., 96., 952., 266.], Corner::TopRight, 6),
    (
        "<footer></footer>",
        [4., FOOTER_TOP, 952., 170.],
        Corner::BottomRight,
        8,
    ),
];
const TAG_SIZE: f32 = 14.;

#[derive(Clone, Copy)]
enum Corner {
    Top,
    TopRight,
    BottomRight,
}

/// Un recuadro del documento.
#[derive(Component)]
struct Zone;

pub(crate) struct FramePlugin;

impl Plugin for FramePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, spawn_or_remove);
    }
}

fn spawn_or_remove(
    mut commands: Commands,
    mode: Res<HackMode>,
    font: Res<HackFont>,
    zones: Query<Entity, With<Zone>>,
) {
    if *mode != HackMode::Open {
        for zone in &zones {
            commands.entity(zone).despawn();
        }
        return;
    }
    if !zones.is_empty() {
        return;
    }
    for (tag, [left, top, width, height], corner, order) in ZONES {
        let mut text = Node {
            position_type: PositionType::Absolute,
            padding: UiRect::horizontal(Val::Px(4.)),
            ..default()
        };
        match corner {
            Corner::Top => {
                // Centrado sobre el borde de arriba.
                text.left = Val::Px(width / 2. - 60.);
                text.top = Val::Px(0.);
            }
            Corner::TopRight => {
                text.right = Val::Px(6.);
                text.top = Val::Px(2.);
            }
            Corner::BottomRight => {
                text.right = Val::Px(6.);
                text.bottom = Val::Px(2.);
            }
        }
        commands
            .spawn((
                Zone,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(left),
                    top: Val::Px(top),
                    width: Val::Px(width),
                    height: Val::Px(height),
                    border: UiRect::all(Val::Px(1.)),
                    ..default()
                },
                BorderColor::all(CODE_BORDER),
                GlobalZIndex(order),
            ))
            .with_children(|zone| {
                zone.spawn((
                    label(tag, TAG_SIZE, CODE_TAG, &font.0),
                    text,
                    BackgroundColor(BACKDROP),
                ));
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(mode: HackMode) -> App {
        let mut app = App::new();
        app.init_resource::<Assets<Font>>()
            .insert_resource(HackFont(Handle::default()))
            .insert_resource(mode)
            .add_plugins(FramePlugin);
        app.update();
        app
    }

    /// Cada zona con su texto y su rectángulo (izquierda, arriba, ancho, alto).
    fn zones(app: &mut App) -> Vec<(String, [f32; 4])> {
        let mut q = app
            .world_mut()
            .query_filtered::<(&Node, &Children), With<Zone>>();
        let found: Vec<(Node, Entity)> = q
            .iter(app.world())
            .map(|(node, children)| (node.clone(), children[0]))
            .collect();
        let px = |v: Val| match v {
            Val::Px(px) => px,
            other => panic!("no está en px: {other:?}"),
        };
        let mut zones: Vec<_> = found
            .into_iter()
            .map(|(n, label)| {
                let text = app.world().get::<Text>(label).unwrap().0.clone();
                (text, [px(n.left), px(n.top), px(n.width), px(n.height)])
            })
            .collect();
        zones.sort_by(|a, b| a.0.cmp(&b.0));
        zones
    }

    #[test]
    fn closed_the_screen_has_no_tags() {
        assert!(zones(&mut app(HackMode::Closed)).is_empty());
    }

    #[test]
    fn open_marks_body_header_main_and_footer() {
        let mut app = app(HackMode::Open);
        let zones = zones(&mut app);
        let tags: Vec<&str> = zones.iter().map(|z| z.0.as_str()).collect();
        assert_eq!(
            tags,
            [
                "<body></body>",
                "<footer></footer>",
                "<header></header>",
                "<main></main>"
            ]
        );
        let [body, footer, header, main] = [zones[0].1, zones[1].1, zones[2].1, zones[3].1];
        assert_eq!(body, [0., 0., 960., 540.]);
        // El header cubre los corazones y la barra de Energy; el footer empieza en el piso.
        assert!(header[1] + header[3] >= crate::place::HUD.max.y);
        assert_eq!(footer[1], FOOTER_TOP);
        // De arriba a abajo, sin pisarse, y todo dentro del body.
        assert!(header[1] + header[3] <= main[1]);
        assert!(main[1] + main[3] <= footer[1]);
        assert!(footer[1] + footer[3] <= body[3]);
    }

    #[test]
    fn the_tags_are_not_duplicated_and_leave_on_closing() {
        let mut app = app(HackMode::Open);
        app.update();
        assert_eq!(zones(&mut app).len(), 4);
        app.insert_resource(HackMode::Closed);
        app.update();
        assert!(zones(&mut app).is_empty());
        app.insert_resource(HackMode::Open);
        app.update();
        assert_eq!(zones(&mut app).len(), 4);
    }
}
