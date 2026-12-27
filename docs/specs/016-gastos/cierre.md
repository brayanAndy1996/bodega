# 016 · Cierre

Fusión: sin PR; todo en `claude/magical-sagan-pzzm2a`, 2026-12-27. Se programó desde las 11:50 UTC, con K1; el esqueleto (K0) se hizo antes, mientras GitHub revisaba la 015.
Decisiones: las de `spec.md` y `plan.md`. Decidido por el equipo, con el usuario ausente:
- Las dos listas miran otra vez la sesión y el rol al tomar su turno.
- Al anotar un gasto de otro mes, la lista se queda en el mes que se veía y sale el aviso.
- Las flechas del mes se llaman «Mes anterior» y «Mes siguiente» para el lector de pantalla.
- Al salir un aviso en «Anotar gasto» se cierra el teclado, para que se vea la casilla.
- Si el celular no puede borrar una sesión cerrada, «Gastos» y «Resumen» ocultan las cifras del dueño y lo dicen.

Hallazgos: 5, en `HALLAZGOS.md`, todos bajos y corregidos con prueba. Queda por mirar en un celular si «Llegó más», «Otro monto», «Por kilo» y «Corregir» tapan la casilla con el teclado abierto.
Criterios: 16 de 16 cumplidos.
Escenarios reservados: no aplica, es nivel C.

## Métricas

| Campo | Valor |
| --- | --- |
| Horas | 6.1, con 2 de espera a GitHub al final |
| Costo o tokens | Unos 2.3 millones de tokens de subagentes, con K0 y sin los dibujos |
| Escalamientos | 0 |
| Hallazgos (baja / media / alta) | 5 / 0 / 0 |
| Rendimiento a la primera | 7 de 10 tareas |
| Mutantes muertos | 96 % (56 de 58), en GitHub sobre `2f545b8` |
| Defectos escapados | 0 (se actualiza si aparecen) |

Los dos mutantes que quedaron son huecos de prueba y no errores: el `Debug` de `Gasto` que calla el concepto, y la página de gastos o de compras llena justo hasta el límite. Sus pruebas las escribe T1 de la 017.

Pruebas totales: Rust 1208 pasan, 0 fallan; app 8541 pasan, 0 fallan.
Una prueba de la 013 falló una vez aquí con la máquina cargada: medía mal cuándo cortar. Se corrigió sin quitarle exigencia.
Falta que el usuario la pruebe en celulares reales: `POR-PROBAR.md`, filas de la 016.
