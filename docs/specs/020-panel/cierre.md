# 020 · Cierre

Fusión: sin PR; todo en `claude/magical-sagan-pzzm2a`, 2026-12-28. Se programó desde las 17:20 UTC, con K1.
Decisiones: las de `spec.md`, `plan.md` y el ADR 0014. Decidido por el equipo, con el usuario ausente:
- Para entrar hacen falta usuario, contraseña y un código de una app gratuita. La cuenta se crea con una orden, en la computadora del servidor.
- Una contraseña errada nunca bloquea la cuenta; cinco códigos malos con la contraseña correcta, 15 minutos.
- La sesión vive en la memoria de la página: recargar es salir, y se cierra a los 30 minutos sin uso.
- Corregir un pago es deshacerlo y anotarlo otra vez. Nada se borra. Si se corrige tarde, los meses pueden contar desde hoy.
- Al pasar de Negocio a Básico queda abierto el celular que el dueño usó último; renovar Básico no cierra nada.
- El panel no sabe cuánto cuesta cada plan: se escribe lo que pagaron.

Hallazgos: 11, en `HALLAZGOS.md`, todos bajos. 9 corregidos o cubiertos y 2 aceptados, escritos en `valores.md`. De paso se arregló una prueba de la 003.
Criterios: 22 de 22 cumplidos en lo que se prueba sin Docker.
Escenarios reservados pasados a la suite: sí, los 5 (`base_escenarios_020.rs`). Los 5 pasaron a la primera.

## Métricas

| Campo | Valor |
| --- | --- |
| Horas | Falta: se anota al terminar GitHub |
| Costo o tokens | Unos 4 millones de tokens de subagentes, sin la spec, K0 ni los dibujos |
| Escalamientos | 0 |
| Hallazgos (baja / media / alta) | 11 / 0 / 0 |
| Rendimiento a la primera | 12 de 17 tareas |
| Mutantes muertos | En curso en GitHub |
| Defectos escapados | 0 (se actualiza si aparecen) |

Pruebas totales: Rust 1545 pasan, 0 fallan; app 9162 pasan, 0 fallan; panel 487 pasan, 0 fallan.
Falta que el usuario lo pruebe en su computadora: `POR-PROBAR.md`, filas de la 020.
