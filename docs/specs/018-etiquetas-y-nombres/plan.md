# 018 · Plan

La base no cambia.

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/`, `api/Cargo.toml` y el de `servidor`, `api/deny.toml`, `servidor/src/{fallo,filas,lib}.rs` | Vienen en el esqueleto |
| `api/crates/dominio/src/` | `barras.rs`, `nombre_de_fuera.rs` y `cupo.rs`, nuevos |
| `api/crates/datos/src/productos.rs` | `productos_por_id`, con `productos_de` |
| `api/crates/servidor/` | `src/etiquetas.rs`, `src/nombres.rs`; `src/main.rs`: la variable; `fuentes/`: las dos Poppins y su licencia |
| `infra/` | `servidor.Dockerfile`: certificados; `docker-compose.yml`: `NOMBRES_CONTACTO: ${NOMBRES_CONTACTO:-}` |
| `cliente/src/acceso.ts` | `crearEtiquetas`, `buscarNombre` y el código nuevo |
| `app/src/etiquetas/` | Nuevo: `cuantas.ts`, `compartir.ts`, `textos.ts`, `FilaEtiqueta.tsx`, `Muestra.tsx` |
| `app/src/productos/` | `useNombre.ts`, nuevo; `Formulario.tsx` |
| `app/src/acceso/` | `preferencias.ts`, nuevo; `Iconos.tsx`: etiqueta |
| `app/src/app/` | `etiquetas.tsx`, nueva; `productos`, `producto/[id]`, `ajustes` |

## Contratos

Las dos rutas, en `contrato/openapi.json`. Firmas:

```rust
// dominio · puras
pub fn barras(codigo: &Codigo) -> String;                      // '1' es negro
pub struct DeFuera<'a> { pub en_espanol: Option<&'a str>, pub general: Option<&'a str>, pub marcas: Option<&'a str>, pub cantidad: Option<&'a str> }
pub fn nombre_de_fuera(datos: DeFuera<'_>) -> Option<NombreProducto>;
pub fn tomar(cupo: &mut Cupo, bodega: u128, segundo: u64) -> bool;   // los tres topes
// datos · `None` si falta alguno
pub async fn productos_por_id(&mut self, ids: &[Uuid]) -> Result<Option<Vec<Producto>>, Error>;
// servidor · `Ajustes` suma `nombres: Option<Fuente>`; `Filas`, `de_etiquetas`
pub struct Fuente { pub direccion: String, pub contacto: String }    // las pruebas ponen la del simulador
```

```ts
// app/src/etiquetas/ y app/src/productos/useNombre.ts
compartirPdf(pdf: Uint8Array): Promise<'cerrado' | 'sin_espacio' | 'sin_modulo'>
useNombre(codigo: string, puede: boolean): { estado: 'nada' | 'buscando' | 'no_esta' } | { estado: 'llego'; nombre: string }
```

**Etiquetas**: sesión, fila propia `Etiquetas(bodega)` (de uno en uno, 5 s), mirar otra vez la sesión (`ya_no_puede`, como el resumen), leer, y dibujar con `spawn_blocking` y dos turnos para todo el servidor, como los PIN. No frena ventas ni retiene una conexión al dibujar: 200 tardaron 0.08 s.

**Nombres**: sesión, código, memoria, cupo, y afuera. Nunca con una transacción abierta.

**Ojo: esto compila y dice mentira.**
- `printpdf` va sin sus funciones por defecto: así incrusta la letra entera y no parte renglones. Lo que la letra no tiene se omite antes.
- El cupo mira los últimos 60 segundos. Por minuto de reloj saldrían 24 seguidos.
- `expo-sharing` se carga con `import()` al tocar el botón. Arriba del archivo, puede no abrir la app ya instalada.

## Dependencias

| Cuál | Versión | Licencia | Para |
| --- | --- | --- | --- |
| `printpdf`, sin extras | 0.14.0 | MIT y BSD-3 | El PDF (ADR 0010) |
| `reqwest`, solo `rustls` | 0.13.5 | MIT o Apache-2.0 | Preguntar afuera (arquitectura) |
| `expo-sharing` · `expo-file-system` | 58.0.25 · 58.0.18 | MIT | Compartir y guardar (ya en la arquitectura) |
| Pruebas: `hayro` · `zxing-cpp` (`bundled`) | 0.10.0 · 0.5.6 | Apache-2.0 o MIT · Apache-2.0 | Dibujar el PDF y leerlo |

Vistas el 2026-12-27 en crates.io, npm y OSV. `cargo deny` pasa si acepta `ISC` y `CDLA-Permissive-2.0`, permisivas. `serde_json` pasa de pruebas a uso. Letra: Poppins 4.004, OFL.

La imagen del servidor no trae certificados: sin ellos todo nombre falla.

## Pantallas

- **Etiquetas** (13b), 6: con 24; en 0; con el que vino de «Detalle»; sin códigos propios; sin internet; 360×640 con teclado y más de 200.
- **Productos** (09g), 1: la etiqueta de P9 junto al «+», de 48.
- **Detalle** (10f), 1: «Imprimir etiqueta» en la tarjeta del código.
- **Producto nuevo** (11f), 2: nombre encontrado; buscando, a 360×640.
- **Ajustes** (18f), 2: con las dos filas y la nota; apagado, a 360×640.
- **El papel**, 1: la hoja A4 con sus líneas, según «Medidas».

## Licencia

Open Food Facts exige nombrarlo, con enlace y licencia, y que una base derivada se comparta igual. Lo más prudente para construir: decirlo donde llega el nombre y en «Ajustes», pedir de a uno y no guardar una lista. No se marca cuáles vinieron de ahí: el código permite saberlo después.

**A confirmar con un abogado antes de publicar**: si miles de esos nombres, guardados entre todas las bodegas, son una «base derivada» que hay que compartir; y si la etiqueta impresa y el Excel (025) deben nombrar la fuente.

## Decisiones y alternativas descartadas

- **ADR 0012**: quién pregunta.
- **Compartir y no `expo-print`**: sirve para la librería y la app de cada etiquetera.
- **Módulo de 0.375 y no 0.33**: en una etiquetera de 203 puntos, 0.33 da barras disparejas.

## Listo para lo que sigue

- **019**: su foto va arriba en «Producto nuevo». **023**: un vendedor hace etiquetas. **025**: ver «Licencia». **026**: uno oculto no sale en la lista.
- **Publicación**: contacto, formulario y abogado. Con muchas bodegas, 12 por minuto no alcanza: recomiendan bajar su lista entera.

## Riesgos

- Barras más bajas que la norma, y ninguna impresora real probada: `POR-PROBAR.md`.
- Hay que instalar otra vez la app; Expo Go ya comparte ◐.
- Conoce sobre todo alimentos, y los nombres los escribe cualquiera.

## Checklist de la fábrica

- [x] ¿Acceso nuevo? No: CA-5 y CA-6. ¿Sin internet? CA-18. ¿Dinero? Solo se copia: CA-4.
- [x] ¿Espera algo de afuera? CA-11. ¿Texto de fuera? CA-8. ¿Secretos? No.
- [x] ¿Enlace? Uno fijo con el código. ¿Qué crece? 5 000 códigos, y un contador por bodega que vence en 24 horas: CA-12.
- [x] ¿Versión anterior? CA-22. ¿Dato que cambia? El PDF lleva el precio del momento.
