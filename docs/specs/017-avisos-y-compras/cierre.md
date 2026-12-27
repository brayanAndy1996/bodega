# 017 · Cierre

Fusión: sin PR; todo en `claude/magical-sagan-pzzm2a`, 2026-12-27. Se programó desde las 18:04 UTC, con K1.
Decisiones: las de `spec.md` y `plan.md`. Decidido por el equipo, con el usuario ausente:
- En «Año», `20` solo es un año a medio escribir: no dice nada debajo y el botón pide completarlo.
- En «Avisos», la etiqueta baja a su propio renglón si no entra al lado del nombre. El dibujo la pone siempre al lado.
- Con el mínimo y la fecha mal a la vez, se avisa primero el mínimo.

Hallazgos: 3, en `HALLAZGOS.md`. Uno medio, corregido y revisado por otro agente; dos bajos que vienen de la 004, por corregir.
Criterios: 17 de 17 cumplidos. CA-16, en la web: falta un celular real.
Escenarios reservados: no aplica, es nivel C.

## Métricas

| Campo | Valor |
| --- | --- |
| Horas | 4.6, con 1.2 de espera a GitHub al final |
| Costo o tokens | Unos 1.6 millones de tokens de subagentes, sin K0 ni los dibujos |
| Escalamientos | 0 |
| Hallazgos (baja / media / alta) | 2 / 1 / 0 |
| Rendimiento a la primera | 9 de 10 tareas |
| Mutantes muertos | 100 % (34 de 34), en GitHub sobre `c5dd11e` |
| Defectos escapados | 0 (se actualiza si aparecen) |

Pruebas totales: Rust 1228 pasan, 0 fallan; app 8717 pasan, 0 fallan.
También se cerraron los dos huecos de prueba que los mutantes mostraron en la 016.
Falta que el usuario la pruebe en celulares reales: `POR-PROBAR.md`, filas de la 017.
