# 019 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/`, `api/Cargo.toml` y el de `servidor`, `servidor/src/{fallo,filas,lib}.rs`, `app/app.json` | Vienen en el esqueleto |
| `api/crates/datos/` | Del esqueleto: `migrations/0016_fotos.sql` y `foto` en cuatro consultas. `src/fotos.rs`, nuevo |
| `api/crates/servidor/src/` | `fotos.rs` y `archivos.rs`, nuevos; `lib.rs`: el cuerpo de una foto; `main.rs`: `FOTOS_CARPETA` |
| `infra/`, `.github/`, `README.md` | Carpeta y volumen; comprobaciones |
| `cliente/src/acceso.ts` | Tres funciones, cinco códigos y `foto` en `esProducto` |
| `app/src/fotos/` | Nuevo: `reducir.ts`, `guardadas.ts`, `FotoDeProducto.tsx`, `CajaDeFoto.tsx`, `textos.ts` |
| `app/src/` | `app/foto.tsx`, nueva; `productos/{Formulario,TarjetaProducto,catalogo,recados}`; `app/{inicio,escanear,producto/[id]}` |

## Contratos

`contrato/openapi.json`. La base:

```sql
ALTER TABLE productos ADD COLUMN foto uuid;
CREATE UNIQUE INDEX productos_foto ON productos (bodega_id, foto) WHERE foto IS NOT NULL;
GRANT UPDATE (foto) ON productos TO mb_tienda;   -- sin INSERT: nadie nace con foto
```

```rust
// servidor · `Ajustes` suma `archivos: Arc<dyn Archivos>`; `Filas`, `de_fotos` y `de_ver_fotos`
pub trait Archivos: Send + Sync {
    fn guardar(&self, bodega: Uuid, foto: Uuid, jpeg: &[u8]) -> io::Result<()>;
    fn leer(&self, bodega: Uuid, foto: Uuid) -> io::Result<Vec<u8>>;
    fn dejar_solo(&self, bodega: Uuid, en_uso: &[Uuid]) -> io::Result<()>;
    fn libre(&self) -> io::Result<u64>;
}
impl Carpeta { pub fn abrir(ruta: &Path) -> io::Result<Self> }        // prueba a escribir
pub fn rehacer(jpeg: &[u8]) -> Option<Vec<u8>>;                       // «Qué se acepta»
// datos
pub enum ConFoto { Lista(Producto), Igual(Producto), Cambiada(Producto), NoExiste }
Escritura::fotos_en_uso(producto) -> (Option<Producto>, Vec<Uuid>)    // con candado, sin confirmar
Escritura::poner_foto(producto, foto, antes) -> ConFoto
Escritura::quitar_foto(producto, foto) -> ConFoto
Lectura::hay_foto(foto) -> bool
```

```ts
// cliente · `foto` es el identificador
ponerFoto(url, token, producto, foto, antes: string | null, jpeg: Uint8Array): Promise<Resultado<Producto>>
quitarFoto(url, token, producto, foto): Promise<Resultado<Producto>>
bajarFoto(url, token, foto): Promise<Resultado<Uint8Array>>
// app/src/fotos/
reducir(origen: string | PictureRef): Promise<{ estado: 'lista'; id: string; uri: string } | { estado: 'no_se_abre' | 'sin_espacio' | 'sin_modulo' }>
useFoto(id?: string): string | null     // la dirección del archivo; si falta, la pide
```

**Ojo: esto compila y dice mentira.**
- `recibir_cuerpo` lee el cuerpo **antes** de mirar la sesión y exige `{`. En esta ruta no lo toca: lo lee la ruta, con sesión, fila, tope y plazo.
- Si se rechaza antes de leerlo, se sigue leyendo y botando. Si no, a quien sube despacio se le corta (20 de 20 en la sonda) y la app diría «sin conexión».
- Un JPEG cortado a la mitad se abre sin error. Lo frena la regla de los dos últimos bytes.
- Los turnos de disco se sueltan al terminar el trabajo, no al vencer el plazo, como en `pines.rs`. Si no, un disco congelado ocupa los hilos de los PIN. La fila de fotos de la bodega, igual: ver «En el disco».
- `expo-image-picker` solo, sin `app.json`, pide el micrófono (comprobado). Va con `microphonePermission: false`, en el esqueleto. Con `cameraPermission: false` **quitaría la cámara al escáner**.
- Los módulos nuevos se cargan con `import()`: arriba del archivo, la app ya instalada puede no abrir.

## Dependencias

| Cuál | Versión | Licencia | Para |
| --- | --- | --- | --- |
| `image`, solo `jpeg` | 0.25.10 | MIT o Apache-2.0 | Abrir y rehacer; trae 8 más, todas permisivas |
| `fs4` | 1.1.1 | MIT o Apache-2.0 | Espacio libre |
| `expo-image-picker` · `expo-image-manipulator` | 58.0.10 · 58.0.16 | MIT | Galería · achicar |

Vistas el 2026-12-27 en crates.io, npm y OSV. Las de Expo son las que fija el SDK 58. En desarrollo, `image` y `zune-jpeg` van con `opt-level = 3`.

## Pantallas

A 390 × 844, menos donde se dice:

- **Producto nuevo** (11g), 5: sin foto y con foto, también a 360 × 640; y guardado pero falta la foto, a 360 × 640. La caja es la de P11, de 104: con foto, ella a la izquierda y dos botones de 48 a la derecha.
- **Foto** (38), 4: cámara con cuadro, también a 360 × 640; sin permiso; preparando.
- **Detalle** (10g), 1: la foto donde iba el dibujo, sin hojas.
- **Productos** (09h), **Inicio** (02k) y **Escanear** (03g), 1 cada una: fotos y dibujos mezclados.

## Decisiones y alternativas descartadas

- **ADR 0013**: rehacer la imagen, y el disco antes que la base.
- **Ruta propia** y no un campo al guardar: una app anterior la borraría, como hoy el mínimo.

## Listo para lo que sigue

- **022**: en «solo ver» se miran. **023**: el vendedor pone y quita.
- **026**: ocultar conserva la foto, que cuenta en el tope y vuelve con el producto.
- **027**: borrar la bodega en la base y después su carpeta; y las carpetas sin bodega, con la orden de mantenimiento.
- **Publicación**: respaldar la base y enseguida `FOTOS_CARPETA`. El proxy deja pasar 200 KB. Vigilar el disco: más espacio cuesta dinero y se pregunta.

## Riesgos

- Una foto puede mostrar a una persona, y va a los respaldos.
- Hay que instalar otra vez la app: una vez sirve para la 018 y la 019.

## Checklist de la fábrica

- [x] ¿Acceso nuevo? CA-6. ¿Sin internet? Tomar sí; guardar no, y lo dice. ¿Dinero? No.
- [x] ¿Espera algo de afuera? El disco: CA-10. ¿Texto de una persona? No. ¿Secretos? CA-14.
- [x] ¿Enlace? No hace nada. ¿Qué crece? Una foto por producto: CA-7 y CA-8.
- [x] ¿Versión anterior? CA-12 y CA-23. ¿Función con permisos propios? No.
- [x] ¿Dato que cambia mientras tanto? `antes`: CA-5. ¿Algo al lado de un nombre? La foto mide lo mismo que el dibujo.
