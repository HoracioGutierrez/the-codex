# Registro de etiquetas desbloqueadas (N-4) — plan de implementación

> **Para quien lo ejecute:** SUB-SKILL OBLIGATORIA: superpowers:subagent-driven-development o superpowers:executing-plans, tarea por tarea. Los pasos usan casillas (`- [ ]`).

**Objetivo:** el jugador solo puede escribir las piezas de HTML que ya vio en un objeto hecho.

**Arquitectura:** `codex_core` guarda qué piezas se conocen. `codex_hack` las aprende del HTML del objeto elegido y las exige antes de `decide`, al aplicar y en la vista previa. El mundo suma el botón ya hecho y NAVI, una frase.

**Tecnología:** Rust, Bevy 0.17.3, sin dependencias nuevas.

**Diseño:** [2027-01-02-unlocked-tags-design.md](../specs/2027-01-02-unlocked-tags-design.md) · **Decisión:** [D-207](../../07-audit/decision-log.md#d-207)

## Restricciones globales

- Rama `feat/unlocked-tags`, desde el `dev` local. No se sube nada ni se abre el PR sin el visto bueno de Horacio.
- `codex_core` y `codex_world` son compartidos o del frente A: Arturo los revisa antes de integrar.
- Textos y comentarios en español; identificadores en inglés.
- Piezas que se aprenden al verlas: `button`, `div`, `id`, `data-material`. Ninguna otra.
- Lo bloqueado da `Unsupported`, cuesta 0 y no crea nada. `SyntaxError` y lo que el parser no admite conservan su mensaje.
- El registro solo crece; no se guarda en disco.
- Mensajes exactos:
  - Pieza que se aprende: `Todavía no conocés <button>. Buscá uno ya hecho y miralo por dentro.` Los atributos van sin `<>`: `Todavía no conocés id. …`
  - Otro atributo: `Todavía no conocés class. Por ahora no hace falta.`
  - NAVI: `Mirá cómo está escrito. Si lo leíste, lo podés escribir.`

## Foco de revisión

1. **Una línea que quedó escrita antes de aprender la pieza:** al aprenderla, la vista previa aparece sin volver a escribir (tarea 3).
2. **Sin Energy y con la pieza bloqueada:** el mensaje habla de la pieza, no de la Energy (tarea 3).
3. **Mayúsculas** (`<BUTTON ID="x">`): valen igual que en minúsculas (tareas 2 y 3).
4. **Nombres dentro de un texto o un valor** (`<p class="button">div id</p>`): no enseñan nada (tarea 2).
5. **Morir:** lo aprendido sigue (tarea 5).

## Archivos

| Archivo | Cambio |
|---|---|
| `crates/codex_core/src/vocabulary.rs` | Nuevo: `HtmlPiece` y `Vocabulary` |
| `crates/codex_core/src/lib.rs` | Exporta el módulo; `Happened::PieceLearned` |
| `crates/codex_hack/src/vocabulary.rs` | Nuevo: leer piezas, aprenderlas y buscar la bloqueada |
| `crates/codex_hack/src/editor.rs`, `preview.rs`, `lib.rs`, `testing.rs` | Usan el registro |
| `crates/codex_navi/src/lines.rs`, `script.rs` | La frase |
| `crates/codex_world/src/lib.rs` | El botón del pasillo |
| `crates/codex_game/src/main.rs` | Pruebas de punta a punta |

---

### Tarea 1: el registro compartido

**Archivos:** crear `crates/codex_core/src/vocabulary.rs`; modificar `crates/codex_core/src/lib.rs`.

**Produce:**
- `pub enum HtmlPiece { Button, Div, Id, DataMaterial }`, con `Copy`, `Eq`, `Hash` y `Debug`
- `HtmlPiece::ALL: [HtmlPiece; 4]`
- `HtmlPiece::from_tag(name: &str) -> Option<HtmlPiece>` y `HtmlPiece::from_attr(name: &str) -> Option<HtmlPiece>`, con nombres en minúscula
- `#[derive(Resource, Default)] pub struct Vocabulary`, con `learn(&mut self, piece: HtmlPiece) -> bool` (`true` solo la primera vez), `knows(&self, piece: HtmlPiece) -> bool` y `all() -> Vocabulary`
- `Happened::PieceLearned`

- [ ] **Paso 1: pruebas que fallan**, en `vocabulary.rs`

```rust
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
    assert_eq!(HtmlPiece::from_attr("data-material"), Some(HtmlPiece::DataMaterial));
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
```

- [ ] **Paso 2:** `cargo test -p codex_core vocabulary`. Falla: no existen los tipos.
- [ ] **Paso 3:** implementar y exportar desde `lib.rs`. `Vocabulary` no ofrece ninguna operación de borrado.
- [ ] **Paso 4:** `cargo test -p codex_core vocabulary` pasa y `cargo check --workspace --all-targets` no da errores por la variante nueva.
- [ ] **Paso 5:** commit `N-4: registro compartido de piezas de HTML`.

### Tarea 2: aprender del objeto elegido

**Archivos:** crear `crates/codex_hack/src/vocabulary.rs`; modificar `crates/codex_hack/src/lib.rs` y `testing.rs`.

**Consume:** la tarea 1 y `codex_html::highlight`.

**Produce:**
- `pub fn pieces_in(html: &str) -> Vec<HtmlPiece>`, sin repetidos, en orden de aparición; exportada por el crate
- `pub(crate) struct VocabularyPlugin`, que inicia `Vocabulary`
- `pub(crate) fn learn_from_card(...)`, en `Update`, con el modo abierto y antes de `apply_code`

`pieces_in` recorre los tramos de `highlight` y no usa `parse`, porque hay HTML incompleto a propósito (`???`). `highlight` une tramos vecinos: un `Tag` puede traer `><button`, así que se buscan todos los `<nombre` de cada tramo; los `Attr` se cortan por espacios y `=`. Todo se pasa a minúsculas.

`learn_from_card` mira `(With<Inspected>, Without<Unscanned>)` con `HtmlSource`. Por cada pieza nueva emite `Discovered` (`html.button`, `html.div`, `html.id` o `html.data-attribute`); si aprendió algo, un solo `Happened::PieceLearned` en ese cuadro.

- [ ] **Paso 1: pruebas que fallan**, en `vocabulary.rs`

```rust
#[test]
fn pieces_come_from_tags_and_attribute_names_only() {
    use HtmlPiece::*;
    for (html, expected) in [
        (r#"<div id="A" data-material="wood"></div>"#, vec![Div, Id, DataMaterial]),
        (r#"<div id="A"><button id="b"></button></div>"#, vec![Div, Id, Button]),
        (r#"<div id="GATE_01">???</div>"#, vec![Div, Id]),
        (r#"<p id="SIGN_01" ???>"#, vec![Id]),
        (r#"<BUTTON ID="x"></BUTTON>"#, vec![Button, Id]),
        (r#"<p class="button">div id</p>"#, vec![]),
        ("???", vec![]),
    ] {
        assert_eq!(pieces_in(html), expected, "{html}");
    }
}
```

Con `testing::app()` y `Vocabulary::default()` insertado antes de abrir, poniendo `HtmlSource` al objeto `Inspected`:

| Prueba | Comprueba |
|---|---|
| `opening_on_an_object_teaches_its_pieces` | Tras `Tab` sobre `<button id="a">`: conoce `Button` e `Id`, no `Div`; se emitieron `html.button` y `html.id` |
| `nothing_is_learned_with_the_mode_closed` | Sin `Tab`, varios `update`: no conoce nada |
| `an_unscanned_object_teaches_nothing` | Con `Unscanned` en el objeto: no conoce nada |
| `learning_is_told_once` | Dos piezas nuevas dan un solo `PieceLearned`; cerrar y reabrir no da otro |
| `behavior_is_not_learned_by_looking` | `<div data-behavior="kick">` enseña solo `Div` |

- [ ] **Paso 2:** `cargo test -p codex_hack vocabulary`. Falla: no existe `pieces_in`.
- [ ] **Paso 3:** implementar y sumar `VocabularyPlugin` a `HackPlugin`.
- [ ] **Paso 4:** en `testing::app()` y en los `app()` propios de `editor.rs`, `button.rs`, `feedback.rs` y `hud.rs`, insertar `Vocabulary::all()` después de `HackPlugin`. Las pruebas que ya existen no cambian de intención.
- [ ] **Paso 5:** `cargo test -p codex_hack` pasa completo.
- [ ] **Paso 6:** commit `N-4: mirar un objeto enseña sus piezas`.

### Tarea 3: exigir la pieza al escribir

**Archivos:** modificar `crates/codex_hack/src/vocabulary.rs`, `editor.rs` y `preview.rs`.

**Produce:**
- `pub(crate) fn locked_message(element: &codex_html::Element, known: &Vocabulary) -> Option<String>`: primero la etiqueta, después los atributos en el orden escrito
- `pub(crate) fn decide_known(source: &str, energy: u32, stock: &Stock, known: &Vocabulary) -> Decision`, en `editor.rs`
- `plan(line: &str, energy: u32, stock: &Stock, known: &Vocabulary) -> Option<Planned>`

`decide_known` solo interviene si `parse` devuelve exactamente un elemento y `locked_message` da algo; en los demás casos devuelve `decide(...)` tal cual. `decide` y sus pruebas no cambian. `apply_code` y `refresh_preview` pasan a usar el registro.

**Atención:** `apply_code` ya tiene 16 parámetros, el máximo de Bevy. Agrupar `Res<Facing>` y `Res<Vocabulary>` en una tupla para no pasarse.

- [ ] **Paso 1: pruebas que fallan**, en `editor.rs`

```rust
#[test]
fn a_locked_tag_is_unsupported_free_and_named() {
    let d = decide_known(r#"<button id="a">x</button>"#, 0, &Stock::default(), &Vocabulary::default());
    assert_eq!((d.result, d.cost), (Some(CodeResult::Unsupported), 0));
    assert!(d.element.is_none());
    assert_eq!(
        d.message.as_deref(),
        Some("Todavía no conocés <button>. Buscá uno ya hecho y miralo por dentro.")
    );
}

#[test]
fn attributes_are_checked_after_the_tag_in_written_order() {
    let mut known = Vocabulary::default();
    known.learn(HtmlPiece::Button);
    let message = |source: &str, known: &Vocabulary| {
        decide_known(source, 10, &Stock::default(), known).message
    };
    assert_eq!(
        message(r#"<button id="a" class="b"></button>"#, &known).as_deref(),
        Some("Todavía no conocés id. Buscá uno ya hecho y miralo por dentro.")
    );
    assert_eq!(
        message(r#"<button class="b" id="a"></button>"#, &known).as_deref(),
        Some("Todavía no conocés class. Por ahora no hace falta.")
    );
}

#[test]
fn known_pieces_and_other_errors_behave_as_before() {
    for source in [
        r#"<BUTTON ID="a">x</BUTTON>"#,
        "<button",
        "<p>x</p>",
        "<div></div><div></div>",
        "",
    ] {
        let (a, b) = (
            decide_known(source, 10, &Stock::default(), &Vocabulary::all()),
            decide(source, 10, &Stock::default()),
        );
        assert_eq!((a.result, a.cost, a.message), (b.result, b.cost, b.message), "{source}");
    }
    let broken = decide_known("<button", 10, &Stock::default(), &Vocabulary::default());
    assert_eq!(broken.result, Some(CodeResult::SyntaxError));
}
```

Con la aplicación montada:

| Prueba | Comprueba |
|---|---|
| `a_locked_line_creates_nothing_and_keeps_the_energy` (`editor.rs`) | Con `Vocabulary::default()`, aplicar `SPEC_EXAMPLE`: sin botones, Energy en 10, resultado `Unsupported` |
| `learning_the_piece_shows_the_preview_of_the_same_line` (`preview.rs`) | Con la línea escrita no hay vista previa; al aprender `Button` e `Id`, aparece en el `update` siguiente |

- [ ] **Paso 2:** `cargo test -p codex_hack`. Falla: no existe `decide_known`.
- [ ] **Paso 3:** implementar. Las llamadas a `plan` de las pruebas existentes reciben `&Vocabulary::all()`.
- [ ] **Paso 4:** `a_49_char_button_applies_fully` escribe `type="button"`, que ahora queda bloqueado. Su línea pasa a `<button id="light-btn">Luz del pasillo 1</button>`, también de 49 caracteres.
- [ ] **Paso 5:** `cargo test -p codex_hack` pasa completo.
- [ ] **Paso 6:** commit `N-4: una pieza sin desbloquear no se puede escribir`.

### Tarea 4: la frase de NAVI

**Archivos:** modificar `crates/codex_navi/src/lines.rs` y `script.rs`.

**Consume:** `Happened::PieceLearned`. **Produce:** `LineId::FirstPiece`, también en `LineId::all()`.

La línea espera su turno: no se agrega a `of_the_moment`.

- [ ] **Paso 1: prueba que falla**, en `script.rs`

```rust
#[test]
fn the_first_piece_is_told_once() {
    let mut script = Script::new(7);
    script.react(Trigger::Happened(Happened::PieceLearned));
    script.react(Trigger::Happened(Happened::PieceLearned));
    assert_eq!(said(&mut script), [LineId::FirstPiece]);
    script.react(Trigger::Happened(Happened::PieceLearned));
    assert!(said(&mut script).is_empty());
}
```

- [ ] **Paso 2:** `cargo test -p codex_navi`. Falla: no existe `FirstPiece`.
- [ ] **Paso 3:** agregar la línea con el texto exacto y su rama en `react`. Si la tarea 1 dejó una rama vacía, reemplazarla.
- [ ] **Paso 4:** `cargo test -p codex_navi` pasa, incluidas las pruebas de tamaño.
- [ ] **Paso 5:** commit `N-4: NAVI comenta la primera pieza leída`.

### Tarea 5: el botón del pasillo y el recorrido completo

**Archivos:** modificar `crates/codex_world/src/lib.rs` y `crates/codex_game/src/main.rs`.

**Produce:** `pub const HALL_BUTTON_ID: &str = "hall-btn"` y `fn spawn_hall_button(commands: Commands)`, en `Startup`.

El objeto lleva `Inspectable` (`id` `hall-btn`, material `Circuito`, dureza 10) y `HtmlSource` `<button id="hall-btn">Luz</button>`. Sprite liso de 28×28 en `(-270, FLOOR_TOP + 14, 3)`: `z` 3 lo deja por encima del velo oscuro. **No** lleva `RoomObject`, `Solid`, `Burnable`, `Breakable`, `Unscanned` ni `Listens`. El material no puede ser `Interfaz`: las pruebas cuentan así los botones creados.

Desde el arranque (`x = -400`) queda a 130 px, dentro de los 280 del Scanner: es lo primero que se puede inspeccionar.

- [ ] **Paso 1:** en `codex_game`, `scene()` inserta `Vocabulary::all()`. Agregar `fn beginner_scene() -> App`, igual pero con `Vocabulary::default()`.
- [ ] **Paso 2: pruebas que fallan**, en el módulo `editor` de `main.rs`

| Prueba | Comprueba |
|---|---|
| `every_mechanism_can_be_solved_with_what_is_in_sight` | En `beginner_scene`, juntar `pieces_in` de los `HtmlSource` sin `Unscanned` ni `Visibility::Hidden`, sin contar objetos con `Listens`: si hay algún `Listens`, están `Button` e `Id` |
| `looking_at_the_hall_button_lets_you_open_the_gate` | Sin Naranjoso y con el jugador en `x = 360`, escribir `GATE_RIGHT` muestra `Todavía no conocés <button>` y deja la Energy en 10. Con el jugador en `x = -400`, abrir y cerrar el modo, escribir `GATE_RIGHT` y pulsar `E`: la compuerta se abre y quedan 9 |
| `the_hall_button_solves_nothing` | `hall-btn` es distinto de `GATE_BUTTON_ID` y `LIGHT_BUTTON_ID` |
| `what_was_learned_survives_dying` | Aprender, emitir `RoomReset`, 5 `update`: sigue conociendo `Button` e `Id`, y el botón del pasillo sigue en la sala |

- [ ] **Paso 3:** `cargo test -p codex_game`. Fallan por falta del botón.
- [ ] **Paso 4:** implementar `spawn_hall_button`. Corregir el comentario de `restarting_the_room_with_the_mode_open_leaves_nothing_behind`: desde el arranque el Scanner ahora sí alcanza algo.
- [ ] **Paso 5:** `cargo test --workspace --locked` pasa. Si otra prueba dependía de no tener nada al alcance, mover al jugador en ella, no el botón.
- [ ] **Paso 6:** commit `N-4: el botón ya hecho del pasillo`.

### Tarea 6: cierre

- [ ] **Paso 1:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked` sin avisos y `cargo test --workspace --locked`.
- [ ] **Paso 2:** `cargo run --locked -p codex_game` y probar a mano: el botón se ve a oscuras; al inspeccionarlo habla NAVI y avisa el Codex; una línea con `class` muestra su mensaje entero, sin cortarse.
- [ ] **Paso 3:** con la skill `doc-audit`, actualizar lo que corresponda. Como mínimo: N-4 hecho en `slice-plan` y `creatures-plan`, la regla en `hacker-mode` y `editor-grammar`, y `CHANGELOG` en `[Sin publicar]`.
- [ ] **Paso 4:** commit `N-4: documentación` y avisar a Horacio antes de subir la rama.
