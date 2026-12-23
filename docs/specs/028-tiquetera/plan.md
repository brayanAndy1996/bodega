# 028 · Plan

El servidor, la base, el contrato de la API y `vectores/` no cambian. El papel exacto está en `contrato/papel.md`.

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `app/src/tiquetera/papel.ts` | Venta → renglones → bytes. Puro |
| `app/src/tiquetera/venta.ts` | De una venta del celular o del servidor a la del papel |
| `app/src/tiquetera/{elegida,nativo,imprimir}.ts` | La tiquetera guardada · el módulo y su permiso · la fila de impresión |
| `app/src/tiquetera/textos.ts` · `BotonImprimir.tsx` · `AvisoImpresion.tsx` | Lo que se dice y se toca, igual en «Venta lista» y en «Venta» |
| `app/src/app/tiquetera.tsx` | La pantalla nueva |
| `app/src/app/` | `ajustes`, `cobrar`, `venta-lista`, `ventas/[id]`, `inicio` |
| `app/src/productos/recados.ts` · `app/src/acceso/sesion.ts` | `Vendida` suma `lineas` · al salir y al entrar, `olvidarImpresiones()` |
| `app/modules/tiquetera/` | El módulo: `expo-module.config.json`, `android/build.gradle`, manifiesto y un archivo Kotlin |
| `app/app.json` · `app/package.json` · `package-lock.json` | `android.package` · `expo-dev-client` y dos comandos |
| `.gitignore` · `.github/workflows/apk.yml` · `README.md` | `app/android/` · el archivo para instalar · cómo se instala |

**De specs anteriores cambian**: las pruebas que arman un `Vendida` a mano suman `lineas`, y las de Ajustes, si cuentan filas. Ningún texto anterior cambia sin tiquetera elegida.

## Contratos (solo dentro de la app)

```ts
// app/src/tiquetera/papel.ts · puras
type Ancho = 32 | 48;  type Letras = 1 | 2 | 3                // 58 u 80 mm · PC850, Windows 1252, sin tildes
type VentaDePapel = { bodega: string; hora: number; anulada: number | null
  lineas: { cuanto: string | null; nombre: string; importe: Centimos }[]   // «3 x», «0.571 kg»; null: «Otro monto»
  montoExacto: Centimos; redondeo: Centimos; total: Centimos; pago: Pago; vuelto: Centimos | null }
type Renglon = { texto: string; negrita?: true; letras?: Letras }
limpiar(texto: string): string
renglonesDe(venta: VentaDePapel, ancho: Ancho): Renglon[]
renglonesDePrueba(bodega: string, ancho: Ancho): Renglon[]
aBytes(renglones: Renglon[], como: { ancho: Ancho; letras: Letras }): Uint8Array   // una letra fuera de la tabla: RangeError
// app/src/tiquetera/venta.ts
deEsteCelular(bodega: string, venta: Pick<PorEnviar, 'lineas' | 'pago' | 'total' | 'hora'>): VentaDePapel
delServidor(bodega: string, venta: VentaDetalle): VentaDePapel
// app/src/tiquetera/elegida.ts
type Tiquetera = { direccion: string; nombre: string; ancho: Ancho; letras: Letras; siempre: boolean }
useTiquetera(): Tiquetera | null                               // null también sin el módulo
guardarTiquetera(tiquetera: Tiquetera | null): Promise<'listo' | 'fallo'>
// app/src/tiquetera/nativo.ts
nativo: Nativo | null                                          // requireOptionalNativeModule('Tiquetera'), de 'expo'
type Nativo = {
  bluetooth(): 'prendido' | 'apagado' | 'no_hay'
  unidas(): Promise<{ direccion: string; nombre: string; impresora: boolean }[] | null>   // null: sin permiso
  enviar(direccion: string, bytes: Uint8Array, plazoMs: number, reposoMs: number): Promise<'enviado' | Falla> }
pedirPermiso(): Promise<'si' | 'no' | 'nunca'>                 // PermissionsAndroid; en Android 11 o menos, «si»
// app/src/tiquetera/imprimir.ts · nada de aquí lanza
type Falla = 'apagado' | 'sin_permiso' | 'olvidada' | 'no_conecta' | 'se_corto'
type Impresion = { id: string; total: Centimos; estado: 'imprimiendo' | 'enviado' | Falla; vista: boolean }
useImpresiones(): Impresion[]                                  // en memoria, una por venta, las 20 últimas
imprimir(id: string, venta: VentaDePapel): Promise<'enviado' | Falla>
imprimirPrueba(bodega: string): Promise<'enviado' | Falla>
imprimirAlCobrar(id: string, venta: VentaDePapel): void        // solo si «siempre» está encendido
marcarVista(id: string): void;  olvidarImpresiones(): void
```

- `Cobrar` llama a `imprimirAlCobrar` **después** de que `confirmar` contesta con un `id`, sin `await`, y sigue. Nadie más la llama.
- Los importes, el redondeo y el vuelto salen de `calculo/` y de `importeDe`; `papel.ts` solo los escribe.
- Un medio de pago nuevo no compila hasta que `renglonesDe` lo trate.

## Imprimir, por dentro

- **Una fila, de a una.** Si la venta ya está en la fila o imprimiéndose, `imprimir` devuelve la misma promesa.
- **Si una falla, las que esperaban fallan con ella**, sin probar: no sale un papel tardío para otro cliente.
- Plazos: conectar 10 s; cada trozo de 512 bytes, 10 s. **Reposo antes de cerrar: 1 000 ms + 60 por renglón** (CO-01, 1 900). Cerrar antes le corta el final a muchas ◐. La app da por cortado lo que pase de 10 s por paso (conectar y cada trozo) + 2 reposos (CO-01, 23.8 s; el más largo, unos 9 minutos), y caen también las que esperaban: el siguiente papel que se pida ya puede salir. Si contesta tarde, no cambia nada.
- El tope de 20 es de los avisos ya terminados: se olvida el más viejo. Una venta que espera no se quita por él. Sin tiquetera elegida o sin módulo, `imprimir` contesta `olvidada` y no deja aviso.
- La app nunca reintenta sola. `enviado` quiere decir que los bytes salieron, no que haya papel.

**El módulo**, sin lógica de la app: canal serie `00001101-0000-1000-8000-00805F9B34FB`, `createRfcommSocketToServiceRecord`, una conexión por papel y siempre se cierra. `connect` y `write` no aceptan plazo: se vence cerrando el enchufe desde otro hilo. `SecurityException` es `sin_permiso`; un `IOException`, `no_conecta` o `se_corto` según si ya había conectado; si no está entre las unidas, `olvidada`. No escribe nada en el registro del celular.

**Permisos** en el manifiesto del módulo: `BLUETOOTH` con `maxSdkVersion="30"`, `BLUETOOTH_CONNECT`, y `android.hardware.bluetooth` como no obligatorio. Nunca se busca ni se une desde la app: eso pediría más.

**Se guarda** en el almacén seguro, clave `tiquetera`, un JSON con esos cinco datos. Ilegible o con otra forma: como si no hubiera. Al elegir otra: ancho 32, letras 1, y `siempre` como estaba.

## Si no sale

| Falla | Qué pasó | Texto, tras **No se pudo imprimir.** | Botón |
| --- | --- | --- | --- |
| `apagado` | Bluetooth apagado | Prende el Bluetooth de tu celular. | «Abrir el Bluetooth» |
| `sin_permiso` | Permiso quitado | La app necesita tu permiso para usar la tiquetera. | «Dar permiso» |
| `olvidada` | El celular ya no la tiene unida | Tu celular ya no conoce a «Impresora 58». Conéctala otra vez en el Bluetooth. | «Abrir el Bluetooth» |
| `no_conecta` | Apagada, lejos u ocupada por otro celular: Android no distingue | Revisa que la tiquetera esté prendida y cerca, y que otro celular no la esté usando. | — |
| `se_corto` | Se alejó, se apagó o dejó de recibir, quizá por falta de papel | Se cortó a la mitad. Revisa que esté prendida, cerca y con papel. Al imprimir otra vez sale completo. | — |

- Al final, siempre: «Tu venta ya está guardada.» En una no aceptada, no.
- **Enviado**, en verde: «Enviado a tu tiquetera. Si no salió, revisa el papel.» Muchas guardan lo que falta y lo sueltan al ponerles papel: por eso no se dice «imprime otra vez».
- «Abrir el Bluetooth»: `Linking.sendIntent('android.settings.BLUETOOTH_SETTINGS')`; si falla, `Linking.openSettings()`.

## Pantallas

El borrador (08e, 26b, 18d, 27 y papel) sirve de base. **Lo que cambia y lo que falta dibujar:**

**Papel**: el nombre como está escrito, no en mayúsculas; «0.571 kg Papa amarilla», sin «x»; y otros dos: el de 48 letras y el de 677 g anulada.

**Venta lista** (08e)
- Dice «4 productos», no «10»: se cuentan líneas.
- Con tiquetera: «Nueva venta»; «Imprimir» e «Ir al inicio» en una fila; «Anular venta». Sin tiquetera, igual que 08d.
- Falta: **imprimiendo**, con giro y «Imprimiendo…» en el botón, apagado; **enviado**, con la nota verde; y **un fallo con botón** (`apagado`), que va dentro del recuadro rojo.
- En un celular bajo, el recuadro va antes que las filas, como los demás avisos.
- La nota «Guardada en tu celular…» y el recuadro pueden salir juntos: primero el recuadro rojo, que en un celular bajo no se vería detrás. Ahí, además, el visto va al lado del título.

**Venta** (26b)
- «Imprimir» sobre «Anular venta», y los mismos cuatro estados, con el recuadro encima del botón.
- Falta: **anulada**, con «Imprimir» solo; recién anulada, «Listo» y debajo «Imprimir»; por enviar, «Imprimir» debajo de «Ver ventas por enviar».
- Con la pregunta de anular abierta, «Imprimir» no se ve.

**Ajustes** (18d): fila «Tiquetera», «Conecta una para imprimir tus ventas»; elegida, «Impresora 58 · papel angosto» o «… · papel ancho». Abre sin internet. Va también en 18c.

**Tiquetera, elegir** (27, `/tiquetera`)
- Los tres pasos, «Abrir el Bluetooth» y «¿Cuál es tu tiquetera?», como el borrador. La lista se rehace al volver a la app. Un aparato sin nombre: «Sin nombre».
- En lugar de la lista, lo primero que se cumpla:

| Cuándo | Texto | Botón |
| --- | --- | --- |
| Sin el módulo; reemplaza todo | Esta app no puede imprimir. Para usar tu tiquetera, instala «Mi Bodega» con su archivo. Lo demás funciona igual. | «Volver» |
| Sin Bluetooth; reemplaza todo | Este celular no tiene Bluetooth. | «Volver» |
| Falta el permiso | Para ver tu tiquetera, la app necesita un permiso. Tu celular lo llama «Dispositivos cercanos». No usa tu ubicación. | «Dar permiso» |
| Negado para siempre | Sin ese permiso no se puede imprimir. En los ajustes, toca «Permisos», «Dispositivos cercanos» y «Permitir». | «Abrir los ajustes» |
| Apagado | El Bluetooth de tu celular está apagado. | «Abrir el Bluetooth», una sola vez en la pantalla |
| Ninguna unida | Tu celular todavía no está conectado a ninguna tiquetera. | — |

**Tiquetera, elegida** (27)
- Como el borrador. «Angosto · 58 mm», «Ancho · 80 mm» y la llave se guardan al tocarlos. Si no se pudo: «Tu celular no pudo guardarlo. Toca otra vez.»
- «Imprimir una prueba» muestra «Imprimiendo…». Si falla, su recuadro, sin «Tu venta ya está guardada.»
- **Falta: después de la prueba**, una tarjeta sobre el ancho del papel: «Mira el papel. ¿Qué número se lee mejor?», tres botones «1», «2» y «3» de 64 de alto, con el que está en uso marcado, y «Tiene que decir: ¿Compró maíz, piña y café?». Debajo: «Si la raya salió partida en dos, tu papel es angosto. Si no salió nada, revisa que tenga papel; si tiene, puede que esa tiquetera no sirva con la app.» Tocar un número lo guarda y dice «Listo. Así saldrán tus papeles.»
- «Quitar la tiquetera» no pregunta: se vuelve a elegir en dos toques.

**Inicio** (02e): si un papel falló y nadie vio el aviso, una nota en gris bajo la de conexión: «No salió el papel de la venta de S/ 17.00. Toca para verla.» Solo la más nueva. Se va al tocarla, al imprimirla o al cerrar la app. Se marca vista si el fallo salió con su pantalla abierta.

## Cómo se instala

| | Archivo del CI | Archivo de esta máquina | En su computadora |
| --- | --- | --- | --- |
| Qué hace él | Descargarlo de GitHub con su cuenta | Recibirlo en la conversación | Instalar Java, Android y unos 10 GB |
| Se repite sin ayuda | Sí | No | Sí |
| Costo | Ninguno ◐ en un repositorio público | Ninguno | Ninguno |

**Elegido: el CI.** `apk.yml` corre al cambiar `app/modules/`, `app/app.json` o `app/package.json`, y a mano cuando esté en la rama principal: `npm ci`, `npx expo prebuild --platform android --no-install`, `./gradlew assembleDebug -PreactNativeDevServerIp=localhost` para `arm64-v8a` y `armeabi-v7a`, revisar permisos (CA-23) y `upload-artifact` sin comprimir. Permisos del trabajo: solo leer.

Es una **app de desarrollo** (`expo-dev-client`): abre lo que sirve su computadora, igual que Expo Go, y toma de ahí la dirección del servidor. Se instala una vez; los cambios de cada spec llegan solos. Se firma con la clave de pruebas pública que trae la plantilla de Expo, la misma en cada máquina. Comandos: `npm run app` sigue abriendo Expo Go (`expo start --go`); `npm run app:instalada`, la nueva (`expo start --dev-client`).

**Para el README**:

1. En **Expo Go**, mira que no falte enviar ninguna venta. La app nueva es otra: empieza vacía y entras con tu cuenta.
2. En el navegador del celular, entra a GitHub con tu cuenta y abre este proyecto. Toca **Actions** y luego **App para instalar**.
3. Abre la primera de la lista con la marca verde. Abajo, en **Artifacts**, toca **mi-bodega.apk**. Pesa más de 100 MB: usa wifi.
4. Abre el archivo desde **Descargas**. Si el celular pregunta, permite instalar desde el navegador y vuelve.
5. Si sale un aviso de que no conoce la app, toca **Más detalles** y **Instalar de todos modos**.
6. En la computadora, corre `npm run app:instalada`. Abre **Mi Bodega** en el celular y escanea el código QR.
7. Entra a **Ajustes**, **Tiquetera**, y sigue los pasos.

Vuelve a instalarla solo si este archivo lo dice.

## Decisiones y alternativas descartadas

- **`expo-dev-client`, única dependencia nueva**, oficial de Expo. Sin ella, la app instalada no sabe dónde está el servidor: habría que poner su dirección en un repositorio público o una pantalla para escribirla.
- **Una sola función nativa para enviar** y no conectar, escribir y cerrar por separado: así no queda una conexión abierta si la app falla en medio.
- **PC850 y no PC437**: a esta le faltan Á, Í, Ó y Ú.
- **Mandar el papel como imagen** daría tildes perfectas en cualquiera. Descartado: es lento, pesa cientos de veces más y pide dibujar en el celular. Queda como salida si ningún juego de letras sirve.
- **Guardarla en `ventas.db`**: descartado, se borraría o mezclaría con lo de la bodega.
- **Imprimir desde el servidor**: no funciona sin internet.

## Lo que enseñó la sonda

- **El módulo compila con SDK 58**: 103 líneas de Kotlin en `app/modules/tiquetera/`, sin `package.json` propio, con `ModuleDefinition`, `AsyncFunction(…) Coroutine` y `ByteArray` para un `Uint8Array`. Expo lo encuentra solo.
- **La app entera compila aquí**: `prebuild` tarda 3 segundos y el archivo salió en 14 minutos, contando un primer intento que se cayó. 105 MB solo para `arm64-v8a`. Pide `BLUETOOTH` hasta Android 11, `BLUETOOTH_CONNECT`, y ninguna ubicación.
- **SDK de Android**: 2.7 GB con `platforms;android-37.0`, `build-tools;37.0.0`, `ndk;27.1.12297006` y `cmake;3.22.1`; 11 GB con todo. En 16 GB compartidos, compilar en paralelo se quedó sin memoria: `--max-workers=1`. Maven Central rechazó pedidos por exceso (429), y su espejo de Google sirvió. Los servidores de GitHub ya traen casi todo.
- **El archivo guarda la dirección de la máquina que lo compiló**: según el código de React Native, `-PreactNativeDevServerIp=localhost` lo evita; lo confirma D1. La firma es la clave de pruebas de la plantilla, `fac61745…`.
- **Sin el módulo**, `requireOptionalNativeModule` da `null` sin error, y tipos y `expo export` siguen bien. Con `--go` y con `--dev-client`, el servidor de Expo entrega `hostUri`: la dirección del servidor sale como hoy.
- **El papel**: el prototipo dio los de `papel.md`; armar 200 líneas toma 0.7 ms. Las tablas de letras se compararon con las de Python.
- **No se probó**: nada en un celular ni con una tiquetera, el archivo no se instaló, y `apk.yml` no se corrió.

## Listo para lo que sigue

- **010**: `Pago` suma `fiado` y el papel no compila hasta tratarlo. Agrega sus renglones y decide si lleva el nombre del cliente.
- **011**: el papel de un pago usa `Renglon`, `aBytes` y la fila; escribe solo su función de renglones.
- **012**: `VentaDePapel` trae todo lo que dice el mensaje. El texto es suyo: WhatsApp no alinea columnas ni necesita `limpiar`.
- **018**: `nativo`, `elegida` y la fila sirven igual. Las barras piden una orden nueva (`1D 6B`) y rollo adhesivo; el PDF sigue siendo lo principal.
- **023**: un vendedor imprime igual que el dueño.
- **Publicación**: clave propia, fuera del repositorio; `android.package` definitivo; y mirar que `expo-dev-client` no vaya en la app publicada.

## Riesgos

- **Ninguna tiquetera real probada.** El reposo, `1C 2E` y el corte son lo más probable de ajustar: están en un solo lugar.
- **Algunas solo hablan Bluetooth de bajo consumo.** Con ellas nunca conecta. Al comprar: que diga «ESC/POS», «Bluetooth» y «Android».
- Algunas de 80 mm dan 42 letras y no 48: la raya sale partida. Se arregla con «Angosto»; si pasa, se agrega el ancho.
- Desde 2027 Google exigirá en todos los países que quien hace una app esté registrado para instalarla fuera de su tienda. Hay un registro gratuito, sin documento, para hasta 50 celulares, y pide una clave de firma propia. Es una cuenta del usuario: se le pregunta entonces.
- El papel no reemplaza la boleta. La leyenda lo dice, pero ningún contador la revisó.

## Checklist de la fábrica

- [x] ¿Acceso nuevo a datos de bodegas? No.
- [x] ¿Sin internet? Funciona entero: CA-19.
- [x] ¿Dinero? Solo se escribe lo ya calculado. CO-01 y CO-02: CA-1 y CA-2.
- [x] ¿Espera algo de afuera? La tiquetera: 10 s por paso y un tope en la app, CA-16. La venta no espera: CA-13.
- [x] ¿Texto de una persona? Los nombres, hasta 40 y 60 letras: CA-7.
- [x] ¿Secretos? No. Ninguna clave en el repositorio ni en el archivo: CA-23.
- [x] ¿Datos en la dirección? No se leen: CA-22.
- [x] ¿Qué crece? La fila y sus avisos, en memoria, con 20 como tope. Lo más pesado de un papel son 23 462 bytes.
- [x] ¿Quien viene de la versión anterior? Sin tiquetera guardada, todo sigue igual.
- [x] ¿Función con permisos propios? No.
- [x] ¿Alguien escribe mirando un dato que puede cambiar? No. El papel de una venta que otro celular anuló dice lo que se veía: con internet, «Venta» ya lo trae al abrir.
