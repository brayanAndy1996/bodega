# 03a · Riesgo del dominio

Estado: **borrador** (paso 0.2) · 2026-12-22. Se integrará en `03-arquitectura.md`.

## Las cuatro preguntas en una bodega

1. **Dinero**: ¿un error cobra, guarda o anota mal un monto, un stock o una deuda? *Ejemplo: Carmen debe S/ 12.50 y la app anota S/ 22.50.*
2. **Datos ajenos**: ¿deja entrar a quien no debe, o muestra datos de otra bodega o costos al vendedor? *Ejemplo: el vendedor descubre que la leche costó S/ 3.80.*
3. **Silencio**: ¿el bodeguero cerraría el día sin notarlo? *Ejemplo: una venta sin internet nunca llegó y falta en el resumen.*
4. **Combinaciones**: ¿hay muchos casos, o dos celulares a la vez? *Ejemplo: dos celulares venden la última gaseosa.*

**Precisión de la 1**: no cuenta una cifra que solo se muestra y se puede recalcular desde datos correctos. Por eso el resumen es B y no A.

**A** = sí en 1 o 2, y otro sí. **B** = sí en 3 y 4. **C** = un sí. **D** = ninguno.

## Mapa de módulos

El aislamiento entre bodegas se construye y ataca una vez, en M1. Los demás responden «no» a la 2, salvo que abran un acceso nuevo.

| Módulo | Nivel | 1 | 2 | 3 | 4 | RF | Razón |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M1 Acceso, sesiones y aislamiento | A | no | sí | sí | sí | 001, 002, 003 | Es la puerta de todas las bodegas |
| M2 Vendedores, permisos e historial | A | no | sí | sí | sí | 060, 061, 062 | Un costo se filtra sin que nadie lo vea |
| M3 Cálculo, cobro y anulación | A | sí | no | sí | sí | 021, 022, 023, 024, 026 | Céntimos mal cobrados en cada venta |
| M4 Stock, compras y costo | A | sí | no | sí | sí | 016, 017, 025, 044 (compras) | Un costo errado daña toda ganancia posterior |
| M5 Fiados y pagos | A | sí | no | sí | sí | 031, 032 | Son deudas de personas |
| M6 Cola sin internet | A | sí | no | sí | sí | 006, 050, 051, 052, 053 | Ventas perdidas o repetidas |
| M7 Servidor del panel | A | no | sí | sí | no | 070, 071, 072, 073 | Actúa sobre todas las bodegas |
| M8 Descarga de datos | A | no | sí | sí | no | 007 | Saca todo en un archivo; spec pequeña |
| M9 Suscripción y bloqueo | B | no | no | sí | sí | 004, 005 | Fechas, gracia y planes; usar gratis no se nota |
| M10 Códigos únicos y propios | B | no | no | sí | sí | 013, 014 | Un código repetido trae otro producto |
| M11 Resumen y ganancia | B | no | no | sí | sí | 043 | Nadie recalcula el resumen a mano |
| M12 Pantallas de venta | C | no | no | no | sí | 010, 020, 027 | El error se ve al momento |
| M13 Productos y etiquetas | C | no | no | no | sí | 011, 012, 015, 018 | El error se ve; llegan nombres de fuera |
| M14 Avisos, gastos y mensajes | C | no | no | sí | no | 028, 033, 040, 041, 042, 044 (gastos) | Un aviso que no sale no se nota |
| M15 Clientes, ajustes, bienvenida y pantallas del panel | D | no | no | no | no | 030 | Solo formularios y textos |

**Módulos partidos**

- **Productos**: el costo vive aparte, con acceso solo del dueño (M2, M4). Nombre, precio y foto quedan en M13.
- **Etiquetas**: crear el código, B (M10); el PDF, C (M13).
- **RF-044**: la compra mueve stock y costo (M4, A). El gasto solo se anota (M14, C).
- **Panel**: el servidor es A (M7). Sus pantallas, D.
- **Suscripción**: el tope de celulares va al abrir sesión (M1, A). Vencimiento y gracia, B (M9).
- **Resumen**: suma lo que guardaron M3 y M4; no recalcula costos.

## Los 5 riesgos más graves

1. **Las cuentas del día no cuadran.** Una venta se pierde, se repite o guarda mal su costo. El bodeguero desconfía de su vendedor o vende perdiendo. *Lo contiene*: identificador único por venta, cola visible, cálculo en un solo lugar, CO-01 a CO-05, CO-09 y CO-10.
2. **Una deuda mal anotada.** Le cobra de más a una vecina y la pierde, o pierde lo fiado. *Lo contiene*: la deuda sale de sumar movimientos, nada se borra, CO-06 y CO-07.
3. **El vendedor roba usando la app.** Cobra en efectivo, anula y se queda el dinero; o baja un precio y lo repone. Son unos soles al día, durante meses. *Lo contiene*: RF-062, **solo si el dueño lo mira**. La app deja rastro; no lo impide.
4. **Un extraño entra a la cuenta, o la deja afuera.** Ve clientes, celulares y deudas; o bloquea al dueño en plena venta con 5 PIN errados. *Lo contiene*: RNF-05, RNF-07 y S9. **RNF-07 no basta**: con 1 000 números y 5 intentos cada 15 minutos hay 480 000 intentos al día. Con PIN al azar, cae casi una cuenta cada dos días.
5. **Alguien toma el panel del administrador.** Con un PIN temporal entra a cualquier bodega y ve ventas y deudas. Caen todas a la vez. *Lo contiene*: un acceso separado del de las bodegas, registro de cada acción y cierre de sesiones al cambiar un PIN. **Los requerimientos aún no dicen cómo entra el administrador.**
