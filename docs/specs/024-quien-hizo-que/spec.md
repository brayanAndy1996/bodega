# 024 · Quién hizo qué

Nivel: A · Estado: aprobada · Requerimientos: RF-062, RF-103, RF-061, RF-101, RNF-03, RNF-05, RNF-06, RNF-09, RNF-11; HU-10; CO-01; ADR 0002, 0007, 0008, 0016 a 0018

## Objetivo

Que el dueño vea quién hizo cada cosa, y sepa al abrir la app si un vendedor anuló una venta o bajó un precio.

## Alcance

- **Historial**, nuevo: todo lo anotado, lo más nuevo primero.
- **De tus vendedores**, nuevo: ventas que anularon y precios que bajaron. «Inicio» avisa hasta que toques «Ya lo vi».
- **Venta**: quién la vendió, quién la anuló y desde qué celular.

## Fuera de alcance

- Cuánto vendió cada vendedor, y el historial de un solo producto (la 005 lo dejó para aquí): ningún requerimiento los pide.
- Avisar con la app cerrada, o de algo que no diga RF-103.
- Lo del administrador (020), los gastos y las fotos.
- Deshacer desde el historial. Descargarlo: 025.

## Nivel de riesgo

1. Dinero o stock: no, solo se mira.
2. Costos al vendedor, u otra bodega: sí, cuatro accesos nuevos.
3. Nadie lo notaría: sí, un aviso que no sale.
4. Combinaciones: sí, varios celulares a la vez.

## Criterios de aceptación

Reglas, límites y textos exactos: `contrato/valores.md`.

**Servidor**

- CA-1 (RF-062): «Qué sale», fila por fila, hecho por el dueño y por María. Toda `Accion` del código tiene su fila; una que no se conoce sale como `otra`.
- CA-2: «El día de María», fila por fila, en las tres rutas que leen.
- CA-3 (RF-103): «Por ver» trae solo anulaciones y bajas de vendedores, nunca las del dueño. Siguen, con su nombre, aunque le quiten el acceso.
- CA-4: Una baja de precio que espera su turno mientras el dueño toca «Ya lo vi» sigue nueva. Cien rondas.
- CA-5: Con 3 nuevas, «Ya lo vi» deja 0. Si llegó otra antes de tocar, queda 1. Uno repetido o menor no cambia nada; uno de 9 trillones no esconde la siguiente. También en «Solo ver».
- CA-6: 45 hechos llegan en 20, 20 y 5, sin saltos ni repetidos, también si varios son del mismo instante o entran otros.
- CA-7: «Quién vendió», fila por fila.
- CA-8 (RNF-05, RNF-06): María recibe 403 en las cuatro. Una venta ajena da 404, igual que una que no existe; con la `siguiente` de otra bodega solo sale lo propio. Ninguna respuesta lleva un costo, lo pagado, un número de celular ni su `dispositivo`.
- CA-9: De `sesiones`, `mb_tienda` lee solo cinco columnas y no escribe ninguna. Nadie edita la bitácora.
- CA-10: Ningún nombre, celular, PIN ni código en registros, errores o direcciones.
- CA-11 (RNF-11): Migrar una base de la 023 no cambia ningún dato. Lo que un vendedor ya anuló sale como nuevo.
- CA-12 (RNF-03): Con las filas de «Tiempos», cada ruta toma 0.5 segundos o menos. Con la base congelada, 503 en 3 segundos.

**App**

- CA-13: «Textos», fila por fila, en los tamaños de `plan.md`.
- CA-14: «Inicio» avisa solo si hay algo nuevo, y pregunta una vez por minuto como máximo. A María, nada.
- CA-15: «Ya vi los 3» los pasa abajo y quita el aviso. Dos toques hacen un pedido. Sin respuesta lo dice; sin internet, apagado.
- CA-16: Un enlace no marca nada como visto. María lee «Eso solo lo puede ver el dueño.», sin que salga un pedido a `/v1/dueno/`.
- CA-17: Si cambia la cuenta, lo de antes no se ve ni queda guardado, tampoco por una respuesta tardía.
- CA-18: En «Venta», si falla el pedido de quién la hizo, la venta se ve, se imprime y se anula igual. Al anularla, se pone al día.
- CA-19: Un hecho que la app no conoce dice «Otro cambio», y los demás se ven.

Siguen los límites anteriores.

## Ataques que cubre

De `ATAQUES.md`, «Vendedores y permisos»: cobrar S/ 17.00, anular una hora después y quedarse el dinero; bajar la leche de 4.50 a 0.50, vender 10 y reponer el precio; y las rutas del dueño escritas de otra forma.

Agrega: bajar un precio desde «Llegó mercadería», o junto con la forma de venta; bajar justo cuando el dueño toca «Ya lo vi»; 2 500 bajas de un céntimo para tapar una; un pago con el identificador de una venta; una `siguiente` inventada; un producto llamado «Venta anulada»; y el historial que llega con María ya adentro.

## Casos de oro y preguntas para el usuario

CO-01, vendida y anulada por María. Ninguna pregunta bloquea; tras la raya, lo que vale mientras tanto.

1. ¿Avisamos también si un vendedor corrige el stock hacia abajo? Puede tapar un robo. — Sale en «Historial», sin aviso.
2. ¿Quieres ver cuánto vendió cada vendedor? — Cada venta dice quién la hizo; no se suma.
3. ¿Le decimos al vendedor que lo que hace queda anotado y lo ves tú? También es consulta legal. — Va en el aviso de privacidad, antes de publicar (027).

## Decisiones del equipo (2026-12-30, reversibles)

- **El aviso se quita con un botón**, como «Ventas por revisar», y no al abrir la app.
- **Vender no sale en «Historial»**: 200 ventas al día taparían un cambio de precio.
- **Lo que hizo el dueño sale en «Historial» y no avisa.**
- **Toda baja avisa**, de un céntimo o de un sol, y aunque después vuelva a subir.
