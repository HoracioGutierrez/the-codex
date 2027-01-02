# Hacker Mode y niveles de acceso

> Estado: `PROPUESTA` · Fuentes: [00 §11], [03 §9, §10], [05 §8]

Hacker Mode convierte el mundo en un **sistema observable y modificable**. **No es una pantalla de trucos**: es la **interfaz de investigación** que enseña a leer el estado del mundo y construir hipótesis.

El jugador selecciona un objeto y consulta su **ID, propiedades, capacidades, conexiones, scripts y estado**. Abrir el Hacker Mode pausa el mundo ([D-007](../07-audit/decision-log.md#d-007)).

## La consola

Se escribe en una consola debajo del suelo, así la sala queda a la vista ([D-206](../07-audit/decision-log.md#d-206)).

| Zona | Qué muestra |
|---|---|
| Caja de NAVI, abajo a la izquierda | El mismo diálogo que el globo, en renglones angostos; si calla, su retrato y su nombre. Con el modo cerrado habla el globo |
| `ESCRIBIR` | La línea con un color por tramo (etiqueta, atributo, valor, texto y `???`), desplazada para que el cursor quede a la vista |
| Debajo de la línea | La **vista previa** de lo que hará `Ctrl+Enter` y cuánto cuesta; si no hay, el último resultado con su ícono y el mensaje de error |
| Pie | Las teclas. `Ctrl+Enter` aparece cuando hay algo escrito |

La vista previa usa las mismas reglas que aplicar, solo aparece si la línea saldría bien y no cambia nada. Nunca dice si el `id` es el que espera un mecanismo.

La Energy se ve en el HUD: la barra, su número y, con una línea que cuesta, los puntos que se gastarían y `-n al aplicar`.

## La tarjeta, las conexiones y los nombres

Los datos se leen junto al objeto ([D-206](../07-audit/decision-log.md#d-206)).

| Pieza | Qué muestra |
|---|---|
| **Tarjeta** del objeto elegido | Su HTML con un atributo por renglón (sin HTML, su `id`), en un mecanismo `escucha id="…"` y `click → abrir`, `material`, `dureza`, `script ???` si tiene y su lugar en el orden de `↑ ↓`, unida al objeto por una línea |
| **Línea menta** entre un mecanismo y su control | Se dibuja cuando el control ya se pulsó y el mecanismo respondió |
| **Nombres** | El `id`, en letra chica, de los demás objetos de la sala, donde entra sin tapar la tarjeta, otro nombre, un objeto ni el HUD |

La tarjeta no tapa al jugador, a los objetos visibles ni al HUD, y queda sobre la consola. Lo que escucha un mecanismo se lee en su tarjeta; la línea menta aparece solo después de que respondió, así antes de pulsar las líneas y los nombres no dicen si el `id` es el correcto. El HTML de la tarjeta sí refleja el botón creado dentro del mecanismo que lo espera ([D-140](../07-audit/decision-log.md#d-140)). Un objeto oculto o sin escanear no tiene nombre ni línea, y no cambia dónde va la tarjeta.

## Objetos hechos de código

[D-206](../07-audit/decision-log.md#d-206). Con el modo abierto, todo lo visible en pantalla (objetos, enemigos y materiales, cerca o lejos) se ve normal 0,3 s y pasa a dibujarse con letras: las de su HTML y, si no tiene o no está escaneado, las de un `<div>`. Con el modo abierto se elige cualquier objeto visible de la sala con `↑ ↓`, del más cercano al más lejano ([D-209](../07-audit/decision-log.md#d-209)); con el modo cerrado se marca solo el que está cerca.

- Lo muy claro y lo muy oscuro del dibujo queda sólido (ojos, boca, herrajes); en el resto se leen las letras. Un objeto de un solo color va entero en letras.
- Un borde sigue la silueta. El elegido va en menta, y reemplaza al contorno que tiene con el modo cerrado.
- Los materiales se escriben en su propio color, para distinguir el agua de la arena.
- El jugador no se convierte ([D-086](../07-audit/decision-log.md#d-086)) y se dibuja delante. El fondo, los velos, lo oculto y los elementos sin material quedan como están.
- Detrás de materiales y objetos, el fondo se tiñe de violeta y cae una lluvia tenue de caracteres, también con el mundo en pausa.
- El velo de la sala a oscuras queda por encima: a oscuras el código se ve apagado.

## Niveles de acceso

| Nivel | Revela / permite | Mundo en que se desbloquea (inferido) |
|---|---|---|
| **Scanner** | Inspección básica: ID, tipo, propiedades básicas y estado. | World 0 |
| **HTML Access** | Lectura y modificación de estructura: nodos, jerarquía y conexiones. | World 1 |
| **CSS Override** | Reglas de presentación y layout. | World 2 |
| **JS Injection** | Lógica, eventos, automatización y llamadas a APIs. | World 3 |
| **Root Access** | Sistemas protegidos o de alto impacto, con riesgos y límites narrativos; vinculado a NULL. Ver [abajo](#root-access). | `PROPUESTA` ([D-074](../07-audit/decision-log.md#d-074)) |

Algunas propiedades no se revelan de entrada: pueden requerir una **herramienta de inspección más avanzada** [03 §10].

## La pantalla como documento

Con el modo abierto, la pantalla muestra sus partes con las etiquetas de una página ([D-208](../07-audit/decision-log.md#d-208)):

| Etiqueta | Qué marca |
|---|---|
| `<body>` | La pantalla entera |
| `<header>` | La franja de corazones y barra de Energy |
| `<main>` | El espacio donde está el personaje |
| `<footer>` | El piso, bajo la consola |

Es solo dibujo: no se escriben ni se desbloquean.

## Etiquetas y atributos desbloqueados

Para escribir una pieza de HTML, el jugador primero la ve en un objeto ya hecho ([D-205](../07-audit/decision-log.md#d-205), [D-207](../07-audit/decision-log.md#d-207)).

- **Se aprenden** al inspeccionar un objeto cuyo HTML las muestra: `button`, `div`, `id` y `data-material`. Lo oculto no enseña nada.
- **El primer `button`** es el botón ya hecho del pasillo; la caja de madera enseña `div`, `id` y `data-material`.
- **Sin desbloquear**, la línea da `Unsupported`, no crea nada y no gasta Energy. La vista previa no aparece.
- `class`, `type` y los demás `data-*` siguen bloqueados hasta que algo los enseñe.
- La primera vez, NAVI lo comenta; el Codex avisa de cada entrada nueva.
- Lo aprendido se conserva al morir ([D-026](../07-audit/decision-log.md#d-026)); no se guarda entre partidas.

## Conexión código ↔ mundo [05 §8]

- Al seleccionar una **línea de código**, resaltar el objeto afectado.
- Al seleccionar un **objeto**, mostrar las reglas que lo modifican.
- Al aplicar un cambio, mostrar una **comparación antes/después**.
- Ofrecer **vistas simplificadas** para evitar sobrecarga cognitiva [03 §12].
- Incluir **historial de eventos** y mensajes de diagnóstico para evitar resultados opacos [03 §12].

## Root Access

> `FIRME` [D-076](../07-audit/decision-log.md#d-076): **B + C + D**, con **F** en algún momento ([Q-65](../07-audit/open-questions.md#q-65))

| Parte | Cómo funciona |
|---|---|
| **D — Llega con NAVI** | Se desbloquea cuando NAVI recupera su nombre (al entrar a World 4, [D-069](../07-audit/decision-log.md#d-069)). Root es trabajo en equipo |
| **C — `sudo`** | Ventanas cortas y caras (Energy alta + enfriamiento) que ignoran los permisos de **una** propiedad. Por acá se tocan reglas del mundo (gravedad, tiempo de una sala) |
| **B — El código de NULL** | En el final, Root permite entrar al código de NULL y **depurarlo**: el jefe final es un examen de todo lo aprendido |
| **F — Crear tipos** | En pausa: guardada en [ideas](../07-audit/ideas.md) (I-01, [D-079](../07-audit/decision-log.md#d-079)) |

### Opciones para explorar

| # | Opción | Qué hace | A favor | En contra |
|---|---|---|---|---|
| A | **Reglas del mundo** (provisional) | Editar constantes de una sala: gravedad, velocidad del tiempo, viscosidad | Poderoso y vistoso | Riesgo de "modo dios" ([R-15](../07-audit/game-breaking-risks.md#r-15)) |
| B | **El código de NULL** | Leer y modificar los scripts de NULL: el enfrentamiento final es **depurar a NULL** | Cierre narrativo perfecto; el jefe final es un examen de todo lo aprendido | Solo sirve al final |
| C | **`sudo` temporal** | Una ventana corta (unos segundos de juego o una sola operación) donde se ignoran los permisos de una propiedad; luego enfriamiento | Fácil de balancear; momento épico | Puede usarse como atajo si es frecuente |
| D | **NAVI completa** | Cuando NAVI recupera su nombre ([D-069](../07-audit/decision-log.md#d-069)), juntos tienen permisos de administrador: Root es un **trabajo en equipo** | Une la historia de NAVI con la progresión | Depende de NAVI, que a veces no está |
| E | **El generador** | Elegir qué variantes de sala aparecen en el próximo tramo (el mismo poder que usa NULL, [D-071](../07-audit/decision-log.md#d-071)) | Pelear con las mismas armas que NULL; muy de roguelike | Abstracto; menos visual |
| F | **Crear tipos nuevos** | Definir una entidad nueva con sus capacidades (como crear una clase o un componente propio) | Lo más "programador" de todo; creatividad pura | Difícil de implementar y de balancear |
| G | **Privilegios por partes** | Root no llega de golpe: cada Mastery da un privilegio (gravedad, tiempo, generador, NULL) | Progresión gradual | Ya existen las letras de NAVI como progresión por Mastery |

**Elegido**: D + C + B ([D-076](../07-audit/decision-log.md#d-076)); F más adelante.

Cualquier opción respeta: nunca en Mastery, nunca sobre The Codex ni sobre el jugador mismo, siempre con costo, y todo lo que hace es reversible al regenerarse el tramo.

## Pendiente

- **Root Access F**: en pausa, ver [ideas](../07-audit/ideas.md)
- ¿Alcance de selección? ¿Puedo inspeccionar/modificar un objeto fuera de pantalla, detrás de una pared, en otra sala? — [R-04](../07-audit/game-breaking-risks.md#r-04)
- ¿Los niveles de acceso son **del jugador** (skills globales) o **del objeto** (cada objeto tiene un nivel de protección)? Probablemente ambos: el jugador tiene un nivel, el objeto requiere un nivel.
