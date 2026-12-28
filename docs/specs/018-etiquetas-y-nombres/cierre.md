# 018 · Cierre

Fusión: sin PR; todo en `claude/magical-sagan-pzzm2a`, 2026-12-28. Se programó desde las 22:41 UTC del 27, con K1.
Decisiones: las de `spec.md`, `plan.md` y el ADR 0012. Decidido por el equipo, con el usuario ausente:
- Quienes piden el mismo código a la vez comparten una sola pregunta, y nadie espera más de 3.3 segundos.
- La fila de etiquetas de una bodega se suelta al terminar el dibujo, aunque el pedido se corte.
- Un nombre muy largo baja las cantidades a otro renglón, y en «Detalle», el precio.
- Al salir de «Etiquetas» mientras se crea el PDF, no se abre el menú de compartir.
- `app/babel.config.js`, solo para que las pruebas carguen módulos con `import()`; y los mutantes van en diez máquinas.

Hallazgos: 4, en `HALLAZGOS.md`, todos bajos.
Criterios: 23 de 23 cumplidos en lo que se prueba sin un celular ni una impresora.
Escenarios reservados: no aplica, es nivel C.

## Métricas

| Campo | Valor |
| --- | --- |
| Horas | 9.0, casi seis esperando los mutantes en GitHub |
| Costo o tokens | Unos 1.9 millones de tokens de subagentes, sin la spec, K0 ni los dibujos |
| Escalamientos | 0 |
| Hallazgos (baja / media / alta) | 4 / 0 / 0 |
| Rendimiento a la primera | 11 de 13 tareas |
| Mutantes muertos | 94 % (265 de 281). De los 16 que quedan, 7 no cambian nada y 9 son 4 casos de borde sin prueba: los cubre T1 de la 019 |
| Defectos escapados | 0 (se actualiza si aparecen) |

Pruebas totales: Rust 1280 pasan, 0 fallan; app 8842 pasan, 0 fallan.
Nada salió a Open Food Facts de verdad: siempre fue un simulador.
Falta que el usuario la pruebe con un celular y una impresora: `POR-PROBAR.md`, filas de la 018.
