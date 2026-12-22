# 003 · Tareas

Empieza cuando la 002 esté cerrada. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(003): …`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | orquestador | — | 002 cerrada | — | — | ∥ P1 | pendiente |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F1 | hecha |
| K2 | frontend | Sonnet · medium | K1 | — | — | ∥ T1, T2, P1 | pendiente |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T2, T3 | pendiente |
| T2 | tester | Opus · high | K1 | rojo | — | ∥ T1, T3 | pendiente |
| T3 | tester | Sonnet · high | K2 | rojo | — | ∥ T1, T2 | pendiente |
| T4 | tester | Opus · high | K1 | ocultos | — | ∥ T1, T2, T3 | pendiente |
| B1 | backend | Sonnet · high | T1 | verde | — | ∥ F1, F2 | pendiente |
| B2 | backend | Opus · medium | T2, B1 | verde | — | ∥ F1, F2 | pendiente |
| F1 | frontend | Sonnet · medium | T3, P1 | verde | — | ∥ B1, B2 | pendiente |
| F2 | frontend | Sonnet · medium | F1 | verde | — | ∥ B1, B2 | pendiente |
| D1 | devops | Haiku · medium | B2 | — | — | ∥ A1 | pendiente |
| A1 | adversario | Opus · high | B2 | — | sí | ∥ D1 | pendiente |
| C1 | backend o frontend | Sonnet · high | A1 | verde | — | no | pendiente |
| V1 | tester | Opus · high | C1, D1, F2 | — | — | no | pendiente |
| R1 | arquitecto | Opus · high | V1 | — | — | no | pendiente |
| D2 | devops | Haiku · medium | R1 | — | — | no | pendiente |

## Preparación

### K1 · Aplicar el contrato
Contexto: `contrato/`
Escribe en: `api/` y `cliente/`, solo lo que hacen estos comandos; `infra/ci/base-mutantes`
Hacer: anotar en `base-mutantes` el commit anterior; `git apply docs/specs/003-ingreso-protegido/contrato/esqueleto.patch`; luego `infra/ci/generados.sh`, que la primera vez avisa que `cliente/` cambió.
Hecho cuando: `cliente/openapi.json` es idéntico a `contrato/openapi.json` y `cargo build -p servidor` compila (en `api/`, con `SQLX_OFFLINE=true`). Las pruebas de Rust no compilan hasta T1 y T2, y `npm run tipos` falla hasta K2: es lo esperado.

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 18, 19 y 20
Escribe en: `docs/diseno/`
Hacer: 21 y 22, y la 18 corregida como `18b-ajustes`, con los textos exactos. De la 21, también el estado final; de la 22, un aviso.
Hecho cuando: están la fuente, la imagen y su fila en el README.

### K2 · Códigos en el cliente
Contexto: `cliente/src/acceso.ts`, `cliente/openapi.json`
Escribe en: `cliente/src/acceso.ts`
Hacer: agregar los 5 códigos a `CODIGOS`, exportar el tipo `CambioPin` y poner `esperaSegundos?: number` en `Resultado`. Nada más: el comportamiento es de F1.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde.

## Pruebas en rojo

### T1 · Datos
Contexto: `api/crates/datos/src/`, `api/crates/datos/migrations/`, `api/crates/datos/tests/`
Escribe en: `api/crates/datos/tests/`
Hacer: CA-3, CA-4, CA-11, CA-13, CA-14 y CA-15 contra las firmas de `datos`; `bitacora` en `TIENDA` e `intentos_ingreso` en `PLATAFORMA`. Adaptar las de la 002 a las firmas nuevas. Los tiempos se simulan cambiando `fallos` y `bloqueado_hasta`.
Hecho cuando: todo compila y cada prueba nueva falla por su `todo!()`. Las de permisos ya pasan.

### T2 · Servidor
Contexto: `contrato/openapi.json`, `api/crates/servidor/src/`, `api/crates/servidor/tests/`, ataques de `spec.md`
Escribe en: `api/crates/servidor/tests/`
Hacer: CA-1 a CA-14 por las rutas, con `Extremo` para fingir direcciones, y el caso de `cambiar_pin` en aislamiento. Las de la 002 que pasan de un tope usan otra dirección, otro número o vacían `intentos_ingreso`, sin dejar de comprobar lo mismo.
Hecho cuando: todo compila, cada prueba nueva falla por lo que falta e informas qué pruebas de la 002 cambiaron y por qué.

### T3 · App y cliente
Contexto: `plan.md` («Contratos» y «Pantallas»), `app/src/acceso/`
Escribe en: `app/src/acceso/*.test.ts`, `*.test.tsx` y `app/src/acceso/tests/`
Hacer: CA-16 a CA-20 y los textos de las tres pantallas. «Salir» se prueba ahora desde Ajustes. Reloj simulado para la espera.
Hecho cuando: cada prueba nueva falla porque falta su pantalla o función.

### T4 · Escenarios ocultos
Contexto: solo `spec.md`, `contrato/` y `ATAQUES.md`
Escribe en: la carpeta **fuera del repositorio** que indique el orquestador en su mensaje
Hacer: en un clon aparte, 3 a 6 escenarios que combinen criterios y no repitan los de T2. No se escribe su ruta ni su tema en el repositorio ni en informes que lean B, F o A.
Hecho cuando: compilan contra el esqueleto y el orquestador anota su SHA-256 en `resultados.md`.

## Implementación

### B1 · Datos
Contexto: `plan.md`, `api/crates/datos/`, ADR 0007 y 0008
Escribe en: `api/crates/datos/src/`, `api/.sqlx/` (con `scripts/preparar-sql.sh`)
Hacer: los `todo!()` de `datos`, y anotar en `dar_de_alta` y `cerrar_sesion`, sin cambiar firmas ni la migración.
Hecho cuando: `scripts/con-postgres.sh cargo test -p datos` y clippy de `datos` en verde.

### B2 · Servidor
Contexto: `plan.md`, `api/crates/servidor/`, ADR 0008
Escribe en: `api/crates/servidor/src/`
Hacer: conexión, topes, filas, turnos con reserva y espera máxima, `cambiar_pin` y los topes en `registrar` e `ingresar`. Las anotaciones de OpenAPI no cambian.
Hecho cuando: `scripts/con-postgres.sh cargo test --workspace` y clippy en verde, y `infra/ci/generados.sh` no cambia nada.

### F1 · Cliente y sesión guardada
Contexto: `plan.md` («Contratos»), `valores.md` («En el celular» y «Cómo se dice la espera»), `cliente/src/acceso.ts`
Escribe en: `cliente/src/`, `app/src/acceso/`
Hacer: `cambiarPin`, `esperaSegundos`, `pases` y el texto de la espera; ingreso y registro usan `pase`.
Hecho cuando: pasan las pruebas del cliente, de la sesión guardada y del texto.

### F2 · Pantallas
Contexto: `docs/diseno/` 18b, 20, 21 y 22 (fuente e imagen), `plan.md` («Pantallas»), `app/src/diseno.ts`
Escribe en: `app/`
Hacer: Ajustes, cambiar PIN, celular bloqueado y el botón «Ajustes» de la lista. Además, dos pendientes de la 002 (HALLAZGOS): `sesion_cerrada` borra la sesión solo si el token guardado es el rechazado, y avisa si el celular no pudo borrarla; y el celular se agrupa «987 654 321» al salir del campo, en registro e ingreso.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D1 · Entorno
Contexto: `valores.md` («Conexión»), `.github/workflows/nivel-2.yml`, `.env.ejemplo`, `README.md`
Escribe en: `infra/`, `.github/`, `.env.ejemplo`, `README.md`
Hacer: en nivel-2, tras el ingreso: 5 errores, un 429, reiniciar el servidor y otro 429; un cambio de PIN con el token del registro. En `.env.ejemplo`, `PROXY_DE_CONFIANZA` comentada y para qué sirve. En README, cómo quitar un bloqueo al probar.
Hecho cuando: los pasos nuevos pasan con `docker compose` desde cero.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulo «Acceso y sesiones», menos 013, 021 y 023
Escribe en: `api/crates/*/tests/adversarial_*.rs`
Hacer: unas 15 pruebas, primero sin leer el código. Insiste en topes con muchos a la vez, pedidos cortados, `pase` ajeno, cabeceras repetidas o raras, carreras con el cambio de PIN y qué delata si un número tiene cuenta.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `api/crates/{datos,servidor}/src/`, o `app/` y `cliente/` si el hallazgo es de ahí
Hacer: el cambio mínimo. Sin hallazgos, se omite. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, la carpeta de T4
Escribe en: `resultados.md`; al final, los ocultos pasan a `api/crates/*/tests/`
Hacer: evidencia de cada criterio, ocultos, cobertura por archivo (90 % o más), mutantes (80 % o más) y capturas comparadas con el diseño. A `POR-PROBAR.md`: bloquearse y esperar en un celular real.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila en `POR-PROBAR.md`.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: revisar permisos, transacciones y secretos. Poner al día el ADR 0008 y las filas `intentos_ingreso`, `sesiones` y `bitacora` de `03-arquitectura.md`. Cerrar los tres hallazgos pendientes y sumar los ataques nuevos.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D2 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, fila en `METRICAS.md` y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.
