# Estado

## Fase 0 · Arranque

| Paso | Estado | Nota |
| --- | --- | --- |
| 0.1 Descubrimiento | hecho | 8 decisiones del usuario; casos de oro verificados |
| Puerta 1: definiciones y requerimientos | **aprobada** 2026-12-22 | Incluye S1 a S10 y los ajustes a las pantallas |
| 0.2 Riesgo del dominio | hecho | Hay un mapa tentativo. Revisar: bloqueo por PIN errado usado para molestar a otro, registro con número ajeno |
| 0.3 Arquitectura y stack | hecho | Rust y VPS ya decididos. Revisar la norma peruana de datos personales (deudas y celulares de clientes) |
| Puerta 2: arquitectura | **aprobada** 2026-12-22 | `03-arquitectura.md`, 10 ADR y los agregados RF-080 a RF-113 |
| 0.4 Montaje de la fábrica (spec 001) | hecho | CI en verde y límites probados con un agente real |
| 0.5 Backlog | hecho | `docs/04-backlog.md`: 26 specs en 6 etapas, más la 028 que pidió el usuario |
| Puerta 3: backlog | revisada por el orquestador 2026-12-22 | El usuario pidió desarrollo autónomo |

Metodología: `.claude/skills/metodologia-fabrica/SKILL.md`
Diseño aprobado: https://claude.ai/artifact/4aa92CcHJRR7EXTK9J7Jr9 (privado del usuario; se exporta a `docs/diseno/` en el paso 0.4)

## Specs

El 2026-12-23 el usuario autorizó seguir con las que faltan, en este orden: 009, 028, 010, 011 y luego de la 012 a la 027. Una se termina y se sube antes de programar la siguiente.

| Spec | Nivel | Estado | Tarea actual | Nota |
| --- | --- | --- | --- | --- |
| 001 Montaje de la fábrica | D | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 002 Registro e ingreso | A | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 003 Ingreso protegido | A | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 004 Productos y códigos | B | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 005 Stock y costo | A | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 006 Vender y cobrar | A | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 007 Vender sin señal | A | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 008 Por kilo y por monto | A | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 009 Lista y anulación | A | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 028 Tiquetera | B | hecha | — | Lo del celular y la tiquetera, en `POR-PROBAR.md` |
| 010 Fiar | A | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 011 Pagos de fiados | A | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 012 Mensajes por WhatsApp | C | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 013 Varios celulares | A | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 014 Ventas marcadas | A | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 015 Resumen y ganancia | B | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 016 Gastos | C | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 017 Avisos y compras | C | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 018 Etiquetas y nombres | C | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 019 Fotos | A | hecha | — | Lo del celular, en `POR-PROBAR.md` |
| 020 Panel: activar bodegas | A | hecha | — | Lo que falta probar, en `POR-PROBAR.md` |
| 021 PIN olvidado | A | en curso | D1 | Programada y revisada. Falta que pasen las comprobaciones de GitHub |
| 022 Suscripción | B | aprobada | K0 | Etapa 5. Pantallas dibujadas. Va después de la 021 |
| 023 Vendedores | A | aprobada | K0 | Etapa 5. Pantallas dibujadas. Va después de la 022 |
| 024 Quién hizo qué | A | pendiente | — | Etapa 5 |
| 025 Descargar mis datos | A | pendiente | — | Etapa 6 |
| 026 Ocultar y corregir | A | pendiente | — | Etapa 6 |
| 027 Privacidad y borrar cuenta | A | pendiente | — | Etapa 6 |
