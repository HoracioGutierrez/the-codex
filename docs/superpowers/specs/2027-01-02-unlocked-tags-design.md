# Registro de etiquetas desbloqueadas (N-4, diseño corto)

> Estado: aprobado por Horacio el 2027-01-02 ([D-207](../../07-audit/decision-log.md#d-207)) · [plan](../plans/2027-01-02-unlocked-tags.md) · Frente B, Horacio · Fuentes: [D-205](../../07-audit/decision-log.md#d-205), [D-199](../../07-audit/decision-log.md#d-199), [D-026](../../07-audit/decision-log.md#d-026), [I-63](../../07-audit/ideas.md#i-63), [creatures-plan](../../06-production/creatures-plan.md), [vertical-slice-spec](../../06-production/vertical-slice-spec.md)

## Intención

Para escribir una etiqueta o un atributo, el jugador primero lo encuentra en un objeto ya hecho. Así aprende a leer el mundo antes de escribir, y cambiar una criatura con código se vuelve un logro.

## Qué ve el jugador

1. Abre el Hacker Mode y elige un objeto con el Scanner. Lo que su tarjeta muestra y se puede aprender queda desbloqueado.
2. La primera vez que desbloquea algo, NAVI dice una sola frase. El Codex avisa de cada entrada nueva, como hoy.
3. Si escribe algo que no desbloqueó, no se crea nada ni se gasta Energy:

```text
ESCRIBIR
> <button id="gate-btn">Abrir</button>
Todavía no conocés <button>. Buscá uno ya hecho y miralo por dentro.
```

## Qué se desbloquea

| Pieza | Dónde se ve primero |
|---|---|
| `button`, `id` | El botón ya hecho del pasillo oscuro |
| `div`, `id`, `data-material` | La caja de madera |

- No hay un orden obligatorio: cualquier objeto cuyo HTML muestre una de estas cuatro piezas la enseña.
- `class`, `type` y los demás `data-*` quedan bloqueados, aunque se vean. Hoy se aceptan sin efecto.
- `data-behavior` no se desbloquea con solo verlo: si no, el atajo del Naranjoso saldría gratis. Cómo se consigue se define en N-3.
- Lo oculto (`???`, o un objeto que falta ubicar con `/scan`) no enseña nada.

## Reglas

- **Resultado:** `Unsupported`, sin costo. Si el código está mal escrito, gana `SyntaxError`; si la pieza no existe en la slice, se mantiene el mensaje de hoy. Lo bloqueado se revisa antes que la Energy y los materiales.
- **Lo que no se aprende mirando** (`class`, `type`, los demás `data-*`) no manda a buscar nada: «Todavía no conocés class. Por ahora no hace falta.»
- **Varias piezas bloqueadas:** el mensaje nombra la primera: la etiqueta y después los atributos, en el orden escrito.
- **Vista previa:** una línea con algo bloqueado no tiene vista previa, como hoy cualquier línea que no se puede aplicar. El mensaje aparece al aplicarla.
- **Al morir:** el registro se conserva ([D-026](../../07-audit/decision-log.md#d-026)), igual que al rehacer la sala. Guardarlo entre partidas queda fuera.

## El botón del pasillo

Un `<button>` ya hecho, con un `id` que no sirve para la compuerta ni para el panel de luz. Se agrega a la **sala de pruebas** con un rectángulo provisorio, siempre a la vista. No se rompe ni se quema, para que nadie pierda la única fuente de `button`.

En este PR **solo se inspecciona**. Que encienda una luz al tocarlo, como pide la [pantalla 1](../../06-production/vertical-slice-spec.md), se hace con esa pantalla. El objeto es del frente A: Arturo lo revisa y lo ubica en el mapa.

## Que nadie quede trabado ([R-55](../../07-audit/game-breaking-risks.md#r-55))

- Una prueba automática recorre los mecanismos de la sala y comprueba que `button` e `id` se puedan aprender de objetos visibles desde el principio.
- `data-material` solo hace falta para soluciones alternativas. Si la caja se rompe o se quema sin que la miren, vuelve al rehacer la sala.

## Enfoques

| Enfoque | A favor | En contra |
|---|---|---|
| **1. Registro propio en `codex_core` (elegido)** | El editor, N-3 y las criaturas leen lo mismo sin depender entre sí | Un tipo compartido nuevo, que hay que acordar con Arturo |
| 2. Usar las entradas del Codex | No agrega un registro | `codex_book` ya depende de `codex_hack`, así que el editor no puede leerlo sin un ciclo. Además, sus entradas son más gruesas: `html.data-attribute` cubre todos los `data-*` |
| 3. Limitarlo en el parser | El rechazo está en un solo lugar | Mezcla las reglas del juego con la validez del HTML |

Horacio eligió la experiencia (el botón en el pasillo); el enfoque técnico es propuesta de este documento.

## Partes

- **`codex_core`:** el registro de piezas conocidas. Solo crece.
- **`codex_hack`:** aprende de la tarjeta, bloquea al aplicar y en la vista previa, y avisa al Codex con los mensajes que ya existen.
- **`codex_navi`:** la frase, una sola vez. Propuesta, que revisa Arturo: «Mirá cómo está escrito. Si lo leíste, lo podés escribir.»
- **`codex_world`:** el botón ya hecho.

## Fuera de alcance

El código para completar (B-ED2, en el PR siguiente), editar `data-behavior` (N-3), el estudio de criaturas (N-5), `p` y `span` (B-ED1) y guardar la partida en disco.

## Pruebas

- Cada pieza se aprende al ver un objeto que la muestra, y no antes; lo oculto no enseña.
- Una pieza bloqueada da `Unsupported`, no crea y no cobra; aprendida, el mismo código funciona.
- `SyntaxError` gana sobre lo bloqueado, y la vista previa coincide con lo que pasa al aplicar.
- El registro sobrevive a la muerte; NAVI habla una sola vez.
- De punta a punta: mirar el botón del pasillo, escribir `gate-btn` y abrir la compuerta.
- Las pruebas que hoy escriben código sin mirar nada arrancan con las cuatro piezas conocidas.

## Queda para quien lo construya

Posición, tamaño e `id` del botón del pasillo, y los nombres de los tipos.
