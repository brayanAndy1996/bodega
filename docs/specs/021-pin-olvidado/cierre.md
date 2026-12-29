# 021 · Cierre

Fusión: sin PR; todo en `claude/magical-sagan-pzzm2a`. Se programó desde el 2026-12-29 a las 05:40 UTC, con K1, hasta el mismo día a las 17:49 UTC, con las comprobaciones de GitHub en verde sobre `790fb09`.
Decisiones: las de `spec.md`, `plan.md` y el ADR 0015. Decidido por el equipo, con el usuario ausente:
- El dueño escribe por WhatsApp y el administrador le crea un código de 12 números. Vale 24 horas y una vez. Nada cambia hasta que se usa.
- Los errores frenan la conexión, nunca el número: nadie le impide al dueño usar su código.
- A quien se le cerró la cuenta, «Ingresar» le ofrece cerrar los otros celulares, siempre apagado.
- Se libera un número solo si la bodega nunca tuvo un pago. No borra datos y no se deshace.
- Hasta 20 códigos y 20 números liberados en 24 horas. Renovar la cuenta del administrador anula los códigos sin usar.
- El WhatsApp de contacto va en `infra/.env`, que no se sube.

Hallazgos: 18, en `HALLAZGOS.md`: 15 bajos y 3 medios. 15 corregidos y 3 aceptados: dos pruebas de tiempo de specs anteriores que fallaron una vez en GitHub, quien registró un número ajeno puede registrarlo otra vez, y una sesión que queda abierta la cierra la 023.
Criterios: 21 de 21 cumplidos en lo que se prueba sin Docker.
Escenarios reservados pasados a la suite: sí, los 5 (`base_escenarios_021.rs`). Los 5 pasaron a la primera.

## Métricas

| Campo | Valor |
| --- | --- |
| Horas | 12.2, tres y media de ellas esperando a GitHub |
| Costo o tokens | Unos 5.5 millones de tokens de subagentes, sin la spec, K0 ni los dibujos |
| Escalamientos | 0 |
| Hallazgos (baja / media / alta) | 15 / 3 / 0 |
| Rendimiento a la primera | 10 de 17 tareas |
| Mutantes muertos | 98 % (91 de 92), sobre `790fb09`. El que queda vacía el texto de un error interno, `PanelCerrado`, que nadie ve en pantalla |
| Defectos escapados | 0 (se actualiza si aparecen) |

Dos partes de los mutantes, la 8 y la 15, se repitieron sin cambiar nada: falló una prueba de tiempo en cada una antes de poner ningún error. Las dos pasaron al repetir.
Pruebas totales: Rust 1681 pasan, 0 fallan; app 9490 pasan, 0 fallan; panel 672 pasan, 0 fallan.
Falta que el usuario lo pruebe en su celular y su computadora: `POR-PROBAR.md`, filas de la 021.
