# 013 · Varios celulares

Nivel: A · Estado: aprobada · Requerimientos: RF-085, RF-086, RF-050, RF-061, RNF-03, RNF-05, RNF-08 (el minuto), RNF-09; S4, S10; ADR 0002, 0007 y 0008

## Objetivo

Que cada bodega use los celulares que permite su plan, y que el dueño vea cuáles están abiertos y cierre uno perdido sin quedarse él afuera.

## Alcance

- Servidor: el tope al entrar, dos rutas nuevas del dueño (ver y cerrar) y por qué se cerró una sesión.
- App: «Celulares con tu cuenta», nueva, desde Ajustes; «Ya no entran más celulares», nueva, al ingresar; y en «Ingreso», por qué se cerró.

## Fuera de alcance

- Aceptar las ventas en cola de un celular cerrado que no vuelve a entrar: 014. Elegir o mostrar el plan: 020 y 022. Al bajar a Básico, cerrar los que sobran y desactivar vendedores: 020 y 023. De quién es cada celular: 023. PIN olvidado: 021. Ponerle nombre a un celular: nadie lo pidió.

## Nivel de riesgo

1. Dinero o stock: no.
2. Datos ajenos: sí, decide quién sigue adentro, y son dos rutas nuevas.
3. Nadie lo notaría: sí, un celular perdido que sigue abierto.
4. Combinaciones: sí, celulares que entran y se cierran a la vez.

## Criterios de aceptación

Reglas, mensajes y textos exactos: `contrato/valores.md`. «Celular» es un `dispositivo`, tenga las sesiones que tenga.

**Servidor**

- CA-1 (RF-086): En Negocio entran cinco celulares. El sexto, con el PIN correcto, recibe 409 `tope_de_celulares` con los cinco, y nada cambia: ni sesiones, ni bitácora, ni sus topes de intentos y de ingresos. Volver a entrar desde uno de los cinco da 201.
- CA-2: Con uno abierto, ocho nuevos a la vez: cuatro 201 y cuatro 409. Veinte rondas, siempre igual.
- CA-3 (S4): En Básico, al entrar otro celular da 201 y el anterior recibe 401 con su mensaje. Dos en el mismo segundo, cien rondas: queda exactamente uno abierto.
- CA-4: Una bodega recién registrada está en Negocio. Cambiar `plan` vale desde el siguiente ingreso y por sí solo no cierra a nadie.
- CA-5: Con cinco abiertos, el dueño ingresa con `cerrar`: 201, el elegido recibe 401 y quedan cinco. Repetirlo da 201 y no cierra otro. Ocho a la vez con el mismo elegido: uno 201 y siete 409. Con uno ajeno o que no existe, o si entra un vendedor: 409, y nada se cierra.
- CA-6 (RF-085): La lista dice modelo, cuándo entró, último uso y cuál es este, en su orden. Tres sesiones de dos personas en un celular son una fila. No trae `dispositivo`, token, número ni persona. Un vendedor: 403.
- CA-7 (RF-085): Cerrar da 200 con los que quedan, y desde el pedido siguiente todas las sesiones de ese celular reciben 401 con su mensaje. Repetirlo: 200 y una sola fila `celular_cerrado`. Con el `id` de antes de que volviera a entrar, también se cierra. Uno de otra bodega y uno que no existe: 404, iguales.
- CA-8: A cierra a B mientras B cierra a A, cien rondas: se cierra uno solo y el otro pedido da 401. Mezclado con ingresos y cambios de PIN, ningún 503.
- CA-9: Un celular cerrado sigue siendo conocido: con el PIN entra aunque el número esté bloqueado para desconocidos. Después de cambiar el PIN, ya no.
- CA-10: Un celular con 90 días sin uso, o de una persona inactiva, no ocupa lugar ni sale en la lista. El uso se anota como máximo cada 10 minutos: a los 9 no se escribe nada, a los 11 sí.
- CA-11: Los modelos de la tabla dan lo escrito. Ninguno impide entrar ni registrarse.
- CA-12: El motivo del cierre lo recibe solo quien trae ese token, en cualquier ruta con sesión. Uno inventado, uno cerrado por otra causa y el de una persona inactiva reciben el mensaje de siempre, letra por letra.
- CA-13: Cerrar un celular mientras envía una venta o una anulación: entra a su nombre o da 401. Después, nada más entra ni sale.
- CA-14: `mb_plataforma` gana solo cambiar `bodegas.version`; `mb_tienda` sigue sin ver `sesiones`. Las rutas nuevas y `cerrar` tienen su caso de aislamiento.
- CA-15: Con 100 000 sesiones cerradas en una bodega, ver, cerrar y abrir toman 0.5 segundos o menos, sin contar el PIN. Con la base congelada, 503 en 3 segundos. Migrar una base de la 011 (la 012 no la toca) no cambia ningún dato y sus sesiones siguen sirviendo.
- CA-16: Un modelo reconocible y los tokens no aparecen en lo que escribe el servidor ni en la bitácora, con 400, 401, 403, 404, 409 y 503.
- CA-26: 200 bodegas al azar, de 60 operaciones, dan lo mismo que una segunda implementación en memoria: listas, motivos, bitácora y tope. En ninguna, un dueño con su PIN se queda sin poder entrar.

**App**

- CA-17: Al registrarse e ingresar se envía el modelo como dice su tabla. Si el celular no lo sabe, no se envía y se entra igual.
- CA-18: «Celulares con tu cuenta» cumple sus textos, con este primero y sin botón.
- CA-27: A 360×640, en cada estado de `plan.md`, dibujado o no (vacía, sin internet con lista y sin ella, 404, recién cerrado, letra grande), se llega a todo, ningún aviso ni botón queda tapado y nada flota a media pantalla. Un aviso que sale arriba se ve aunque se haya desplazado.
- CA-19: Cerrar pregunta antes. Dos toques en el mismo punto no cierran. Dos toques en «Sí, cerrar» envían un pedido. Al terminar, la fila se va, sale el aviso y ofrece cambiar el PIN. Sin respuesta se dice, y repetir sirve.
- CA-20: Sin internet, la fila de Ajustes y los botones están apagados y dicen por qué; se encienden solos.
- CA-21: Con `tope_de_celulares`, «Ingreso» muestra los cinco. El botón se enciende al elegir uno; tocarlo lo cierra y entra, sin escribir el PIN otra vez. Si otro ocupó el lugar, sale la lista de ahora. Con 401 o 429 vuelve al formulario con su aviso. «Volver» borra el PIN.
- CA-22: Con la lista vacía, dice que se lo pida al dueño y no hay botón.
- CA-23 (RF-085): Un celular cerrado, con la app abierta en cualquier pantalla e internet, está en «Ingreso» en 60 segundos o menos, con el mensaje del servidor; también si lo descubre «Salir». Se borra y queda lo de la tabla de `valores.md`, aunque la app muera en cualquier paso. Las ventas por enviar salen al volver a entrar, una vez cada una, y stock y deudas terminan exactos. Una respuesta tardía de la sesión cerrada no repone nada.
- CA-24: Un enlace no cierra ni elige ningún celular, y no puede poner un texto en «Ingreso».
- CA-25: Quien viene de la app anterior sigue adentro, y en la lista sale como «Celular sin nombre».

Se mantienen los límites anteriores: aislamiento por rutas, botones de 48 puntos o más, letra de 14 o más, cobertura de 90 % y mutantes en 80 %.

## Ataques que cubre

De `ATAQUES.md`, «Acceso y sesiones»: la app muere en cada paso, ahora de un cierre; en Básico, dos celulares en el mismo segundo; el anterior, ya cerrado, no lee ni vende más (sus 6 ventas en cola son de la 014); identificadores ajenos; ingreso con el PIN viejo en espera; quien sabe el PIN y entra miles de veces; «Salir» y el rechazo que llega tarde; enlaces. «Vendedores»: cerrar una sesión con pedidos en la fila.

Agrega: quien tiene en la mano un celular abierto cierra los otros y bloquea el número con PIN errados, para dejar fuera al dueño; cerrar con un token recién cerrado; `cerrar` con el identificador de otra bodega; copiar `dispositivo`; cambiar el plan durante un ingreso; mandar 409 sin parar con el PIN correcto; un modelo de 10 000 letras, con HTML, emojis o texto al revés; perder la respuesta de cerrar y de entrar cerrando; «Volver» o un enlace con el PIN todavía en memoria.

## Casos de oro y preguntas abiertas

Ninguno.

## Decisiones del equipo (2026-12-23 y 24, reversibles)

- **El plan es la columna `bodegas.plan`**, que existe desde la 002. Todas nacen en Negocio, como pide S10, y hasta la 020 solo se cambia con una orden en la base de desarrollo.
- **El tope cuenta celulares, no sesiones ni personas.** Ya lo había decidido la 002: cerrar la sesión anterior del mismo celular podría cerrar la buena.
- **Con el tope lleno, el dueño puede cerrar uno desde el mismo ingreso.** Si no, quien borró la app o perdió sus celulares quedaría afuera de su propia bodega.
- **Cerrar no pide el PIN ni le quita al celular lo de «conocido».** El plan de la 003 proponía quitárselo. No conviene: quien tenga en la mano un celular abierto cerraría los del dueño y, con PIN errados, le impediría volver. Cambiar el PIN sí lo quita, y la app lo ofrece al cerrar.
- **Al cerrado se le dice por qué.** En Básico, sin eso, dos celulares se sacarían uno al otro sin que nadie entienda.
- **El último uso se anota cada 10 minutos**, y ya no una vez al día: «se usó ayer» de un celular robado que está en uso engaña.
- **El modelo lo dice el propio celular** y sirve solo para reconocerlo.
- **Un cierre desde otro celular borra lo mismo que una sesión cerrada de antes**, y no toca la venta a medias: el celular suele ser del mismo negocio. El pago sin confirmar se olvida; al volver a entrar, «Cuenta» dice si está.
- **La pregunta dice «Cuando tenga internet»**: un celular robado y sin señal sigue mostrando lo guardado, y el dueño tiene que saberlo.
