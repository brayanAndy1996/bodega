# 014 · Cierre

Fusión: sin PR; todo en `claude/magical-sagan-pzzm2a`, 2026-12-27. Empezó el 2026-12-26 a las 20:40 UTC, con K0.
Decisiones: las de `spec.md` y `plan.md`. Decidido por el equipo, con el usuario ausente:
- Las ventas que quedaron por enviar en un celular con la sesión cerrada salen solas, sin pedir el PIN.
- Tolerancia de 5 minutos en la hora del celular.
- Un celular al que se le quitó el acceso siempre va con aviso.
- Las ventas de otra bodega esperan, y se dicen en «Ajustes» y «Ventas por enviar».
- «Ya revisé» marca solo lo que se veía un segundo antes.
- Una venta de un celular adelantado que corrigió su hora no se rechaza: entra marcada.

Riesgo aceptado: quien roba un celular, toca «Salir» antes de que lo cierren y usa una app alterada, puede inventar ventas sin aviso hasta 90 días. Lo corta cambiar el PIN.
Hallazgos: 22, en `HALLAZGOS.md`. 20 corregidos con prueba y 2 aceptados, ambos de baja gravedad; uno queda a la vista en `plan.md` («Riesgos») y el otro pasa a la 023. Ninguno alto; los 6 medios están corregidos.
Criterios: 26 de 26 cumplidos.
Escenarios reservados pasados a la suite: sí, los 5 (`base_escenarios_014.rs`). Los 5 cumplidos; a la primera pasaron 2, y los otros 3 eran un error del escenario, no del código. Detalle en `resultados.md`.

## Métricas

| Campo | Valor |
| --- | --- |
| Horas | 8.5, con las esperas de GitHub |
| Costo o tokens | Unos 7.8 millones de tokens de subagentes |
| Escalamientos | 0 |
| Hallazgos (baja / media / alta) | 16 / 6 / 0 |
| Rendimiento a la primera | 13 de 18 tareas |
| Mutantes muertos | 100 % (100 de 100), sobre `586ccd2` |
| Defectos escapados | 0 (se actualiza si aparecen) |

Pruebas totales: Rust 1118 pasan, 0 fallan; app 8273 pasan, 0 fallan (un archivo se repitió solo, porque la memoria no alcanzó).
Falta que el usuario la pruebe en celulares reales: `POR-PROBAR.md`, filas de la 014.
