# 004 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/` | `DatosProducto`, `ChoqueProducto`, 7 códigos (en el esqueleto) |
| `api/crates/dominio/src/` | nuevo `productos.rs`; `acceso.rs` comparte la limpieza de nombres |
| `api/crates/datos/` | `migrations/0004_productos.sql` y acciones (en el esqueleto); `src/productos.rs` |
| `api/crates/servidor/src/productos.rs` | `listar` por versión y `guardar` |
| `vectores/codigos.json` · `app/src/tests/` | casos compartidos; SQLite y cámara para Jest (en el esqueleto) |
| `cliente/src/acceso.ts` | `bajarProductos`, `guardarProducto` |
| `app/src/calculo/soles.ts` · `app/src/productos/` | `leerSoles` · código, barras, búsqueda, catálogo, tarjeta y barra |
| `app/src/app/` | `productos`, `escanear`, `producto/[id]`, `producto/nuevo`, `editar/[id]` |

## Contratos

`contrato/esqueleto.patch` se aplica con `git apply --3way`. Su OpenAPI es igual a `contrato/openapi.json`.

```ts
dibujoDe(nombre: string): string                     // nombre del archivo en docs/diseno/iconos/
leerSoles(texto: string): Centimos | 'vacio' | 'forma' | 'cero' | 'alto'
leerCodigo(texto: string): string | null
barras(codigo: string): string                       // '1' negro, '0' blanco
buscar(productos: Producto[], texto: string): Producto[]
bajarProductos(url: string, token: string, desde: number): Promise<Resultado<ListaProductos>>
guardarProducto(url: string, token: string, id: string, datos: DatosProducto): Promise<Resultado<Producto>>
// 'rechazado' gana `producto?: Producto`, solo en los 409 de guardar

// app/src/productos/catalogo.ts, definido por T3
type Catalogo = { productos: Producto[]; completo: boolean; bajando: boolean; perdido: boolean;
  fallo: Exclude<Resultado<unknown>, { estado: 'listo' }> | null }
verCatalogo(): Catalogo                              // la misma referencia si nada cambia
suscribirCatalogo(avisar: () => void): () => void
abrirCatalogo(sesion: SesionAbierta): Promise<void>  // lee, baja, sigue cada 30 s y al volver
actualizarCatalogo(): Promise<void>                  // nunca lanza
guardarEnCatalogo(token: string, producto: Producto): Promise<void>
cerrarCatalogo(): void
borrarCatalogo(): Promise<void>                      // «Salir» y sesion_cerrada; nunca lanza
```

La lista vive en memoria y SQLite la conserva; buscar y escanear no consultan el disco.

## Pantallas

Con el estilo de P3, P9, P10 y P11. Las dibuja otra persona antes de F2, marcadas «por revisar por el usuario».

**Barra de abajo** (P9 y P10): «Productos», el botón redondo «Escanear» y «Ajustes». No va en P3, P11 ni Ajustes.

**09b Productos** (`/productos`)
- «Productos», debajo el nombre de la bodega, y «+» («Producto nuevo»). Casilla «Buscar por nombre o código». Sin filtros ni botón de etiquetas.
- Tarjeta: dibujo según el nombre (`valores.md`, «Dibujo»), nombre, «Por unidad» o «Por kilo» (ahí irá el stock) y precio. Abre 10b.
- Vacía: «Todavía no tienes productos.», «Escanea el primero o escríbelo.» y botón «Agregar producto».
- Sin resultados: «No encontramos ese producto.» y «Prueba con otra palabra o con el número del código.»
- Primera bajada: «Bajando tus productos…». Sin internet y con catálogo, nota: «Sin internet. Estos son los productos guardados en tu celular.» Sin catálogo: el aviso de conexión y «Probar de nuevo».
- Catálogo dañado y sin internet: «Tu celular perdió la lista guardada. Conéctate a internet para bajarla otra vez.» y «Probar de nuevo».

**03b Escanear** (`/escanear`)
- «Volver», «Escanear» y el rayo: «Prender la luz» o «Apagar la luz». Marco y línea de P3.
- Ayuda sobre la cámara: «Apunta al código de barras». A los 8 segundos: «¿No lee? Acércalo, prende la luz o escribe el número.»
- Debajo, siempre, «Escribir el número»: abre la casilla «Número del código» y el botón «Buscar». Si está mal: «Ese número está incompleto o tiene una cifra mal. Revísalo.»
- Encontrado: tarjeta verde, nombre, «S/ 4.50 · por unidad» y flecha. Abre 10b. La cámara sigue.
- Buscando en el servidor: «Buscando…».
- No existe: «No está en tus productos», el número y botón «Crear producto».
- De otra tienda: «Ese código lo puso otra tienda», «Puede repetirse. Crea el producto y la app le pone uno.» y «Crear producto».
- Sin internet: «No está entre los productos guardados», «Para buscarlo o crearlo necesitas internet.» y «Probar de nuevo».
- Si el servidor no contesta en 3 segundos, se trata como sin internet.
- Lista a medio bajar: «Todavía estamos bajando tus productos. Espera un momento.»
- Permiso sin preguntar: el celular pregunta al entrar. Negado: «Para escanear, permite usar la cámara.» y «Permitir cámara». Negado para siempre: «Abre los ajustes de tu celular y permite la cámara a esta app.» y «Abrir ajustes».
- Sin permiso no hay rayo. Una lectura dañada no cuenta para los 8 segundos.
- Cámara que falla: «No pudimos abrir la cámara.» y «Probar de nuevo».
- Abierta desde el formulario, el primer código válido vuelve con él puesto; no muestra tarjetas.

**10b Detalle** (`/producto/[id]`)
- «Volver» y lápiz («Editar producto»). El dibujo grande, nombre, «Se vende por unidad» o «Se vende por kilo», y precio; por kilo agrega «el kilo».
- Tarjeta con las barras, el número y «Código creado por la app» si empieza en 2, o «Código de fábrica».
- Sin cuadros de stock, costo y ganancia, «Llegó más», «Corregir» ni «Imprimir etiqueta».
- Al llegar de guardar, aviso verde: «Listo. Guardamos tu producto.»
- Si no está guardado: «No encontramos ese producto en tu celular.» y «Ver mis productos».

**11b Producto nuevo · Editar producto** (`/producto/nuevo`, `/editar/[id]`)
- «Código de barras» («Escanea o escribe») con botón «Escanear código». Ayuda: «¿No tiene código? Déjalo vacío y la app crea uno.»
- «Nombre». «Por unidad» o «Por kilo». «Precio de venta» con «S/» y al lado «cada uno» o «el kilo». Botón «Guardar producto».
- Sin foto, «Te costó» ni «¿Cuántos tienes ahora?».
- Sin internet: aviso «Necesitas internet para guardar.» y botón apagado; se comprueba cada 5 segundos.
- Avisos sobre el botón, sin borrar nada: los de `valores.md`. Se van al corregir cualquier casilla, salvo el de producto cambiado. Sin respuesta: «No hay conexión con el servidor. Toca «Guardar producto» otra vez: no se va a repetir.»
- Código repetido: «Ese código ya es de «Leche Gloria 400 g».» y «Ver ese producto». Se dice al salir de la casilla si el celular lo sabe, o al guardar.
- Producto cambiado: su mensaje y «Ahora está así: Leche Gloria 400 g, por unidad, S/ 4.80.»
- Volver a mitad de un envío: la persona se entera de si se guardó, donde esté: «Listo. Guardamos tu producto.» o el aviso del fallo. También vale no dejar salir hasta la respuesta.
- Tras editar, un solo «Volver» llega a la lista. «Ver ese producto» y volver conserva lo escrito. Con un producto que no está guardado, no hay formulario: el mismo aviso que en Detalle.

## Decisiones y alternativas descartadas

- **Una sola ruta para crear y editar**, con `edicion`: un reintento y un choque se distinguen por los datos. No se usa `version` para eso porque la 005 y la 006 la suben al mover stock, y toda edición chocaría.
- **Memoria y no SQL para buscar**: 3 000 nombres toman 0.2 ms en Node, y SQLite no quita tildes.
- **Sin paquete de conexión**: la última bajada ya dice si hay internet y si el servidor responde.
- **El código y los avisos pasan entre pantallas en memoria**, no en la dirección: un enlace ajeno podría ponerlos.

## Lo que enseñó la sonda

- PostgreSQL 16: 20 creaciones a la vez, 20 códigos; 10 con el mismo código, una. Bajar 3 000 mientras otro crea 60: ninguno perdido, 13 ms la peor página, con `FETCH FIRST … WITH TIES` para los empates.
- La documentación del SDK 58 lista `expo-camera` y `expo-sqlite` en Expo Go, y la app compila para Android con ambos.
- iPhone quita el cero de todo EAN-13 que empieza en 0. La cámara repite cada lectura.
- `expo-camera` pide micrófono si no se apaga en `app.json` (K2).
- `withTransactionAsync` no aparta: otra escritura cayó dentro y se deshizo con ella. Por eso van en fila.
- La versión web leyó un EAN-13, un UPC-A y un EAN-8 de un video en Chromium: V1 escanea sin celular. Necesita `wasm` en Metro y las cabeceras COEP y COOP.

## Listo para lo que sigue

- 005: agrega sus casillas a P11 y sus cuadros a P10; mover stock sube `version`, no `edicion`. Debe decidir qué pasa al cambiar unidad por kilo con stock.
- 006: la barra sale de una lista; suma «Inicio» y mueve «Ajustes». 007: la cola va en otro archivo, que «Salir» no borra.
- 017 y 018: filtros y botón de etiquetas en P9. 026: ocultar viaja como un cambio más.
- Publicación: tras restaurar un respaldo hay que cerrar las sesiones, para que cada celular baje todo otra vez.

## Riesgos

- Leer en menos de 1 segundo (RNF-01) solo se mide en un celular.
- `expo-camera` no dice si el celular tiene luz: en uno sin ella, el rayo no hace nada. La ayuda ofrece escribir el número.
- Si se deja el formulario tras un corte y se crea de nuevo sin código, quedan dos productos. Se ven los dos en la lista.
- Dos bodegas comparten sus 5 cifras una vez cada 100 000.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? No: usa el envoltorio. La ruta nueva suma su caso a la prueba de aislamiento.
- [x] ¿Sin internet? Ver, buscar y escanear funcionan; guardar avisa antes.
- [x] ¿Dinero? Precio en céntimos, leído sin decimales: CA-10.
- [x] ¿Espera algo de afuera? Base: 503 en 3 s. Servidor: 10 s, y 3 s al escanear.
- [x] ¿Texto de una persona? Nombre: 60 caracteres, sin marcas invisibles.
- [x] ¿Secretos? No.
- [x] ¿Datos en la dirección? Solo el identificador, que se busca en el celular: CA-20.
