# Diseño — lenguaje *Marea*

Vela no busca parecerse a otros IDE. Busca parecer un instrumento: silencioso, preciso y con
una sola fuente de luz.

## La idea

Trabajar de noche frente a una pantalla es mirar el fondo del mar. Todo es profundo y quieto,
salvo un organismo que emite luz. Esa bioluminiscencia es la interfaz: el acento menta marca
dónde está el foco, qué está vivo, qué necesita tu atención. El resto se aparta.

De ahí salen tres reglas:

1. **El color no decora: señala.** El acento aparece en foco, selección y estado activo.
   Si algo es menta, es porque importa ahora.
2. **El contraste se gana.** Superficies casi negras, texto claro, líneas apenas visibles.
   Nada de bordes gritones ni degradados. La jerarquía la hace el espaciado.
3. **La interfaz no se mueve sin motivo.** Sin rebotes, sin escalados, sin animaciones de
   adorno. El movimiento comunica cambio de estado; si no, no existe.

## Paleta

| Token | Marea | Papel |
|---|---|---|
| `bg` | `#060a10` | Fondo del abismo |
| `bg_panel` | `#0a1118` | Paneles |
| `bg_elev` | `#0e1822` | Superficies elevadas, menús |
| `bg_input` | `#0b141d` | Campos |
| `bg_hover` | `#13222f` | Hover |
| `line` | `#1b2b3a` | Separadores |
| `text` | `#dce9f4` | Texto principal |
| `text_muted` | `#8fa6b9` | Texto secundario |
| `text_faint` | `#5b7183` | Metadatos |
| `accent` | `#4fe3b8` | Foco y estado vivo |
| `accent_soft` | `#1b3a36` | Fondo del acento |
| `blue` | `#7fb4ff` | Enlaces, información |
| `amber` | `#ffb86b` | Advertencia |
| `red` | `#ff6b7a` | Error, destructivo |
| `green` | `#4fe3b8` | Éxito |
| `sel` | `#1e4a44` | Selección |
| `gutter` | `#51677a` | Números de línea |
| `editor_bg` | `#070d13` | Lienzo de edición |

Los temas **Abismo**, **Amanecer** y **Alto contraste** son variaciones del mismo sistema, no
paletas independientes. Un tema propio cambia valores, nunca estructura.

## Tipografía

- **Interfaz:** fuente proporcional del sistema (Segoe UI en Windows, SF en macOS, DejaVu en
  Linux). 12,5 px de cuerpo, 17 px de título, 11 px de metadatos.
- **Código:** fuente monoespaciada del sistema (Cascadia Mono, Consola, DejaVu Sans Mono).
  13 px por defecto, ajustable de 9 a 30.
- Si no hay fuentes del sistema, se usan las integradas de egui. Vela no empaqueta fuentes.

La escala es deliberadamente corta: tres tamaños y el ajuste del usuario. Un IDE no necesita
siete niveles tipográficos.

## Geometría

| Token | Valor | Uso |
|---|---|---|
| `R_SM` | 4 px | Chips, insignias |
| `R_MD` | 8 px | Botones, campos, pestañas |
| `R_LG` | 12 px | Ventanas, menús, tarjetas |

- Espaciado entre elementos: 8 × 6 px.
- Relleno de botón: 10 × 6 px. Área interactiva mínima: 28 × 24 px.
- Sangría de árbol: 14 px por nivel.
- Barra de desplazamiento: 9 px, flotante.

Todo es plano con radios suaves. Sin sombras difusas grandes: solo una sombra funcional en
ventanas elevadas, derivada de `shadow`.

## Composición

```
┌──────────────────────────────────────────────────────────────┐
│ barra superior: marca · proyecto · acciones · estado          │
├────┬────────────────────┬───────────────────────┬────────────┤
│rail│ panel lateral       │ pestañas + migas      │  dock IA   │
│    │ explorador/búsqueda │                       │  chat      │
│    │ sesión/plugins      │       editor          │  ledger    │
│    │ consola             │                       │            │
├────┴────────────────────┴───────────────────────┴────────────┤
│ barra de estado: ruta · lenguaje · cursor · perfil · IA       │
└──────────────────────────────────────────────────────────────┘
```

- El **rail** es una columna de iconos sin texto: cambiar de contexto sin robar espacio.
- El **panel lateral** se oculta con `Ctrl+B`; recuerda su vista y su ancho.
- El **dock** de IA se abre con `Ctrl+J` y se puede arrastrar en ancho.
- La **constelación** sustituye al editor, no lo tapa.
- En **Brisa** el dock y la constelación siguen disponibles, pero sin animaciones.

## El Notch

Una franja compacta, sin decoración, siempre encima. No es un panel: es un instrumento de
vigilancia. Muestra lo que cambia sin que tengas que mirar: rama, estado sucio, resultado de
la última tarea, perfil de rendimiento. Se abre con `Ctrl+Shift+N` y se cierra igual.

Su estética es la misma que la del IDE: fondo abisal, texto claro, un punto menta cuando todo
está en orden, ámbar cuando hay algo pendiente.

## Constelación: diseño de la metáfora

- Cada archivo es un nodo. Tamaño por nivel de actividad, no por líneas de código.
- Las aristas son importaciones reales, no similitud difusa.
- Las carpetas se siembran en ángulos áureos para que el mapa tenga forma reconocible.
- El calor va del azul frío al ámbar según recencia de edición.
- Al pasar el cursor, se resalta el nodo y sus vecinos; al hacer clic, se abre el archivo.

Es un mapa para orientarse, no un adorno para capturas de pantalla.

## Accesibilidad

- Tema de alto contraste con negro puro y acento amarillo.
- `reduce_motion` desactiva animaciones.
- Todo atajo tiene equivalente en la paleta de comandos.
- Las áreas interactivas respetan un mínimo de 28 × 24 px.
- El texto no depende solo del color: los estados llevan palabra o icono.

## Lo que evitamos a propósito

- Iconos de colores múltiples: el rail usa trazos monocromos.
- Fondos con imágenes o degradados llamativos.
- Animaciones de carga giratorias infinitas: una barra fina o un texto es suficiente.
- Notificaciones persistentes: los toasts desaparecen solos.
- Sonidos. Ninguno.

## Marca

El nombre **Vela** viene de la vela de un barco y de la luz que se enciende en la oscuridad.
El icono es una vela con tres estrellas: tres modos de trabajo (explorar, escribir, revisar)
bajo una misma luz.

Autor: **Juan Marcos Bravo Medina (JMarc)**, Santiago de Cuba.
