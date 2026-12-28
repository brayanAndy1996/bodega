# 019 · Cierre

Fusión: sin PR; todo en `claude/magical-sagan-pzzm2a`, 2026-12-28. Se programó desde las 07:42 UTC, con K1.
Decisiones: las de `spec.md`, `plan.md` y el ADR 0013. Decidido por el equipo, con el usuario ausente:
- El dueño y el vendedor ponen y quitan fotos.
- Quitar una foto borra su archivo enseguida. No hay historia de fotos.
- Si la carpeta de fotos no existe, el servidor no enciende: así se nota un disco mal conectado.
- Con menos de 5 GB libres no se aceptan fotos, y se sigue vendiendo.
- Tras un choque con otro celular, «Quitar foto» descarta primero la propia y muestra la de ahora.
- Una foto que el celular no puede guardar se pide dos veces y no más, hasta abrir otra vez la app.

Hallazgos: 14, en `HALLAZGOS.md`. El alto lo halló A1 antes de subir nada: una «foto» de 861 bytes podía dejar al servidor sin memoria. Corregido y atacado otra vez. De los 13 bajos, 12 corregidos y 1 aceptado.
Criterios: 24 de 24 cumplidos en lo que se prueba sin un celular ni Docker.
Escenarios reservados pasados a la suite: sí, los 5 (`base_escenarios_019.rs`). Los 5 pasaron a la primera.

## Métricas

| Campo | Valor |
| --- | --- |
| Horas | Falta: se anota al terminar GitHub |
| Costo o tokens | Unos 4 millones de tokens de subagentes, sin la spec, K0 ni los dibujos |
| Escalamientos | 0 |
| Hallazgos (baja / media / alta) | 13 / 0 / 1 |
| Rendimiento a la primera | 12 de 17 tareas |
| Mutantes muertos | En curso en GitHub |
| Defectos escapados | 0 (se actualiza si aparecen) |

Pruebas totales: Rust 1401 pasan, 0 fallan; app 9162 pasan, 0 fallan.
Falta que el usuario la pruebe en un celular: `POR-PROBAR.md`, filas de la 019. Hay que instalar otra vez la app.
