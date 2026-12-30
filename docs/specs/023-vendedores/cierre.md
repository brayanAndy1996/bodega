# 023 · Cierre

Fusión: sin PR; todo en `claude/magical-sagan-pzzm2a`. Se programó el 2026-12-30 desde las 05:35 UTC, con K1, hasta las 22:57 UTC, con las comprobaciones de GitHub en verde sobre `2999e75`.
Decisiones: las de `spec.md`, `plan.md`, `contrato/valores.md` y el ADR 0017. Decidido por el equipo, con el usuario ausente:
- Hasta 10 vendedores en Negocio y en la prueba; ninguno en Básico. Al bajar a Básico se les quita el acceso.
- Se entra solo con un código de 12 números, que vence en 24 horas y sirve una vez. Crearlo pide el PIN del dueño.
- Lo que un vendedor quitado vendió antes y envía después entra marcado para revisar.
- Un vendedor no ve costos, ganancias ni gastos, ni en la app ni en lo que responde el servidor.
- Corregir el monto de una compra es anularla y anotarla otra vez. La app avisa cuando anular no resta el stock.
- Un número ajeno ocupado con su propio código se aceptó por ahora: se resuelve en la 027, antes de publicar.

Hallazgos: 17, en `HALLAZGOS.md`: 14 bajos y 3 medios. 11 corregidos, 4 aceptados y 2 pendientes de poco peso (026 y cuando se toque `dominio/src/stock.rs`).
Criterios: 23 de 23 cumplidos en lo que se prueba sin un celular real. Los vendedores con Docker los comprobó GitHub.
Escenarios reservados pasados a la suite: sí, los 5. Uno esperaba una regla que cambió en C1 y se puso al día en C2; los otros 4 pasaron a la primera.

## Métricas

| Campo | Valor |
| --- | --- |
| Horas | 17.4, dos y media de ellas esperando a GitHub |
| Costo o tokens | Unos 7.4 millones de tokens de subagentes, sin la spec, K0 ni los dibujos |
| Escalamientos | 0 |
| Hallazgos (baja / media / alta) | 14 / 3 / 0 |
| Rendimiento a la primera | 12 de 18 tareas |
| Mutantes muertos | 97 % (121 de 124), sobre `2999e75` |
| Defectos escapados | 0 (se actualiza si aparecen) |

Pruebas totales: Rust 1974 pasan, 0 fallan; app 10540 pasan, 0 fallan; panel 686 pasan, 0 fallan.
Las pruebas de C2 las revisó el orquestador, que no las escribió.
Falta que el usuario lo pruebe en su celular: `POR-PROBAR.md`, filas de la 023.
