# 015 · Cierre

Fusión: sin PR; todo en `claude/magical-sagan-pzzm2a`, 2026-12-27. Se programó desde las 07:17 UTC, con K1; el esqueleto (K0) se hizo antes, mientras GitHub revisaba la 014.
Decisiones: las de `spec.md` y `plan.md`. Decidido por el equipo, con el usuario ausente:
- «En efectivo» es lo recibido: lo devuelto por ventas de antes se dice aparte y no se resta.
- «7 días» incluye hoy, y «Este mes» empieza el día 1. Las barras son siempre las de los últimos 7 días.
- «Para cuadrar tu caja» no estaba en el dibujo P16; va al final y solo si hay algo que decir.
- La sesión y el rol se miran otra vez al tomar el turno del resumen.
- El resumen espera el envío que ya esté en marcha, pero no empieza otro.
- Cambiar el PIN y cerrar un celular ya no hacen la fila de las ventas.
- En GitHub, las pruebas que miden tiempos corren solas, y una falla no detiene a las demás.

Riesgo aceptado: si una venta entra y se pierde su respuesta, hasta 30 segundos sale sumada y a la vez «por enviar». La cuenta está bien.
Queda para la 021, antes de publicar: un celular robado con la sesión del dueño y una app alterada puede cerrarle cada sesión que abre. Viene de la 013.
Hallazgos: 8, en `HALLAZGOS.md`: 6 de esta spec, uno de la 014 y uno de la 013, vistos aquí. 5 corregidos, 2 aceptados y 1 pendiente para la 021.
Criterios: 22 de 22 cumplidos.
Escenarios reservados: no aplica, es nivel B.

## Métricas

| Campo | Valor |
| --- | --- |
| Horas | Falta: se anota al terminar GitHub |
| Costo o tokens | Unos 3.3 millones de tokens de subagentes, sin contar los dibujos ni K0 |
| Escalamientos | 0 |
| Hallazgos (baja / media / alta) | 7 / 1 / 0 |
| Rendimiento a la primera | 11 de 15 tareas |
| Mutantes muertos | 100 % (39 de 39), sobre `94056fd`; en curso sobre `33200bb` |
| Defectos escapados | 0 (se actualiza si aparecen) |

Pruebas totales: Rust 1170 pasan, 0 fallan; app 8420 pasan, 0 fallan.
En GitHub, la primera corrida falló por una prueba de tiempo de la 014. En 164 corridas aquí, con y sin la 015, tardó lo mismo y no volvió a fallar.
Falta que el usuario la pruebe en celulares reales: `POR-PROBAR.md`, filas de la 015.
