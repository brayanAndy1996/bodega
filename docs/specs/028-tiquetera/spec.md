# 028 · Tiquetera

Nivel: B · Estado: aprobada · Requerimientos: RF-114 a RF-118, RF-050, RF-061, RNF-02, RNF-05, RNF-09; ADR 0003, 0006 y 0011

## Objetivo

Darle al cliente un papel con lo que compró, desde el celular y sin internet, sin que la tiquetera demore ni enrede una venta.

## Alcance

- App: «Tiquetera» en Ajustes, nueva; «Imprimir» en «Venta lista» (08d) y en «Venta» (26); un aviso en «Inicio».
- Un módulo nativo propio para Android, el primero del repositorio: manda bytes por Bluetooth y nada más.
- Un archivo para instalar la app en el celular: Expo Go no puede imprimir.

**El servidor, el contrato de la API y `vectores/` no cambian.** El papel letra por letra está en `contrato/papel.md`; pantallas, textos y plazos, en `plan.md`.

## Fuera de alcance

- Boleta y factura electrónicas: versión 2.0. Fiado en el papel: 010. Etiquetas: 018. USB, wifi, cable de red, iPhone y tiqueteras que no entienden ESC/POS: no se hacen. Unir la tiquetera desde la app: se une en el Bluetooth del celular. Publicar la app en una tienda: al final.

## Nivel de riesgo

1. Dinero o stock: no. No calcula ni guarda montos: copia los de la venta.
2. Costos o datos ajenos: no. Ninguna ruta ni tabla nueva; una venta no trae costos.
3. Nadie lo notaría: sí. Un importe corrido o una línea que falta se va con el cliente.
4. Combinaciones: sí. Tres medios, cuatro modos de línea, dos anchos, tres juegos de letras y los cortes.

Es B, con ataque en un solo punto: el texto que llega a la impresora y los cortes.

## Criterios de aceptación

**El papel**

- CA-1 (CO-01): pagado con S/ 20.00, sale igual a `contrato/papel.md` en 32 y en 48 letras, y los bytes son los de su tabla.
- CA-2: 677 g de papa en efectivo dicen Suma 2.37, Redondeo -0.07 y TOTAL S/ 2.30. Con Yape dicen TOTAL S/ 2.37, sin Suma ni Redondeo, y «Pagó con Yape o Plin». Con tarjeta, «Pagó con tarjeta». Pagar justo dice Vuelto 0.00.
- CA-3: Ningún renglón pasa de su ancho y a ningún nombre le falta una palabra. «Otro monto», 150 g de queso y un nombre de 60 letras salen como en `papel.md`. Una misma venta da los mismos bytes leída del celular o del servidor.
- CA-4: Una venta de 200 líneas sale entera y armarla toma 50 milisegundos o menos. La más larga posible son 811 renglones en papel de 58 mm.
- CA-5: Una anulada dice «VENTA ANULADA» y cuándo, y no da las gracias. Imprimir otra vez da los mismos bytes: el papel no dice «copia».
- CA-6: Siempre dice «No es boleta ni factura.» y la app nunca escribe «ticket». Dos bodegas iguales, una con costos y otra sin, dan el mismo papel.
- CA-7: Con cualquier nombre de bodega o de producto (controles, emojis, otro alfabeto, texto al revés), el simulador recibe solo las órdenes de `papel.md` y ningún otro byte menor que `20`, ni `7F`. Los casos de «Qué letras se imprimen» dan lo escrito.
- CA-8: «Pan francés» y «¡Gracias» salen con los bytes de cada juego de letras; con el 3, ningún byte pasa de `7E`.

**Elegir y probar**

- CA-9: «Tiquetera» muestra lo que ya está unido al Bluetooth, primero lo que dice ser impresora. Tocar una la guarda con papel de 58 mm. Cerrar la app, salir de la cuenta o entrar con otra bodega la conserva, y el papel lleva el nombre de la bodega que tiene la sesión. «Quitar la tiquetera» quita los botones de imprimir.
- CA-10: «Imprimir una prueba» saca un papel con tres renglones numerados. Tocar en la app el número que se lee mejor deja esas letras para todos los papeles.
- CA-11: En Android 12 o más pide permiso al tocar «Dar permiso», y no antes. Negado, lo dice y vuelve a ofrecerlo; negado para siempre, abre los ajustes. En Android 11 o menos no pide nada. Ninguna versión pide la ubicación.
- CA-12: Sin el módulo (Expo Go, web), la app abre y vende igual, «Tiquetera» dice que esta app no imprime, y no hay ningún botón de imprimir.

**Sin estorbar a la venta**

- CA-13: «Imprimir siempre al cobrar» está apagado al elegir una tiquetera. Encendido, el papel sale una vez, después de guardada la venta. Con una tiquetera que no contesta nunca, «Venta registrada» sale igual de rápido y «Nueva venta» responde al primer toque. Si la venta no se pudo guardar, no se imprime.
- CA-14: En cada fallo de la tabla «Si no sale» de `plan.md` se ve su texto y su botón. La venta, la cola, `ventas.db` y el stock quedan idénticos. Nada se vuelve a imprimir solo.
- CA-15: Dos toques seguidos en «Imprimir» sacan un papel. Dos ventas distintas salen una después de otra. Terminado uno, «Imprimir» saca otro.
- CA-16: Conectar y cada envío esperan 10 segundos como máximo. Si la conexión se corta a la mitad, lo dice, y el siguiente papel empieza entero. Si el módulo no contesta, la app lo da por cortado, el que esperaba cae con él y el siguiente que se pida sale.
- CA-17: Si la app muere en cualquier momento, al abrirla la venta está y no se imprime nada solo.
- CA-18: Si el papel de una venta falla y la persona ya pasó a otra pantalla, «Inicio» lo dice una vez, con el total; tocarlo abre esa venta.
- CA-19: Sin internet se elige, se prueba y se imprime. Desde «Venta», una por enviar o no aceptada se imprime con lo que hay en el celular; una que no está en el celular no se abre, como en la 009.
- CA-20: Al salir de la cuenta, lo que esperaba para imprimirse se descarta y no queda ningún aviso para quien entre después.
- CA-21: Al terminar, bien o mal, se suelta la tiquetera: otro celular puede usarla.
- CA-22: Un enlace a «Tiquetera», con lo que sea en la dirección, no elige, no imprime ni cambia nada.
- CA-23: El CI compila la app con el módulo. El archivo pide `BLUETOOTH` hasta Android 11 y `BLUETOOTH_CONNECT`, y no pide `BLUETOOTH_SCAN` ni ubicación. No lleva claves ni la dirección de ningún servidor.

Se mantienen los límites anteriores: botones de 48 puntos o más, letra de 14 o más y cobertura de 90 % en los archivos de la app que cambian. El Kotlin no tiene pruebas de máquina: es corto, lo revisa el arquitecto renglón por renglón y se prueba con una tiquetera real.

## Ataques que cubre

De `ATAQUES.md`: «Descarga y nombres externos», un nombre con emojis, HTML o vacío que no rompe lo que se imprime; «Acceso», un enlace con datos puestos por otro; «Vendedores», que ningún costo salga en lo que recibe.

Agrega, para el módulo «Tiquetera»:

| Ataque | Qué debe pasar |
| --- | --- |
| Un producto o una bodega con bytes de órdenes: borrar, cortar, abrir el cajón (`1B 70`) o cambiar la tabla | se imprimen como letras o se quitan; el simulador no ve ninguna orden ajena |
| Un producto llamado `TOTAL S/ 0.00` o `VENTA ANULADA` | sale en su línea, con su cantidad y su importe; el total verdadero sigue en negrita y con «S/» |
| Una línea sin espacios de 60 letras, y una de solo tildes sueltas | nada pasa del ancho ni se pierde |
| Tocar «Imprimir» 20 veces, y salir de la pantalla en medio | un papel |
| Cobrar 5 ventas seguidas con «siempre» y la tiquetera apagada | las 5 guardadas, sin demora entre ellas, y ningún papel tardío al prenderla |
| Salir de la cuenta mientras imprime y entrar con otra | nada de la bodega anterior sale después del papel en curso |
| La tiquetera guardada con datos rotos o de otra forma | se trata como si no hubiera ninguna |
| Quitar el permiso o desunir la tiquetera con la app abierta | dice cuál de las dos pasó |

## Casos de oro que aplican

CO-01 y CO-02, en el papel.

## Preguntas abiertas

Ninguna que frene. No se sabe qué modelo tiene o comprará el usuario.

## Decisiones del equipo (2026-12-22, reversibles)

- **Tres juegos de letras y elegir mirando el papel.** Ninguna tiquetera barata dice qué tabla tiene. «¿Qué número se lee mejor?» lo contesta cualquiera, y el tercero, sin tildes, se lee en todas.
- **El nombre de la bodega va como está escrito**, no en mayúsculas: las tildes en mayúscula faltan en más impresoras.
- **«0.571 kg Papa amarilla»**, sin «x», que es de unidades.
- **La reimpresión no dice «copia»**: la app no sabe si el primero salió. Lleva la hora de la venta, no la de impresión.
- **Una anulada se puede imprimir**, para dársela a quien devuelve. Una no aceptada también: se cobró, y el papel sirve para anotarla.
- **No se imprime solo después de un fallo ni al reabrir**: un papel tardío llegaría a otro cliente.
- **La tiquetera es del celular y no de la cuenta**: no se borra al salir. No guarda ningún dato de la bodega.
- **Sin tiquetera elegida no hay botones nuevos** en las pantallas de vender. La puerta es Ajustes.
- **Saber si falta papel no se intenta**: muchas no contestan a esa pregunta, y algunas la imprimen. Se dice siempre qué mirar.
- **«¡Gracias por su compra!»** trata de usted: le habla al cliente, no al bodeguero.
- **Cortar el papel solo en 80 mm**: las de 58 casi nunca tienen cuchilla y se rasga a mano.
- **La app para instalar es la de desarrollo**, hecha en el CI. No reemplaza a Expo Go: se elige cuál abrir.
