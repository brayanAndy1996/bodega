# 007 · Tareas

Empieza cuando la 006 esté cerrada. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `plan.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(007): …`.

**Con la 008 a la vez**: P1, T3 y las pruebas pueden ir junto a cualquiera de sus tareas. F1, F2 y F3 no van a la vez que las partes de app de la 008: las dos cambian `ventas.ts`, `inicio`, `escanear` y `cobrar`. Va primero la que llegue antes; la otra parte de ese commit.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | orquestador | — | 006 cerrada | — | — | ∥ P1 | hecha |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F2 | hecha |
| T1 | tester | Opus · high | K1 | rojo | — | ∥ T3, P1 | hecha |
| T2 | tester | Sonnet · high | T1 | rojo | — | ∥ F1, T3, P1 | hecha |
| T3 | tester | Opus · medium | K1 | ocultos | — | ∥ T1, T2, F1 | hecha |
| F1 | frontend | Opus · high | T1 | verde | — | ∥ T2, T3 | hecha |
| F2 | frontend | Sonnet · high | F1, T2, P1 | verde | — | ∥ A1 | hecha |
| F3 | frontend | Sonnet · medium | F2 | verde | — | ∥ A1 | hecha |
| A1 | adversario | Opus · high | F1 | — | sí | ∥ F2, F3 | hecha |
| C1 | frontend | Sonnet · high | A1, F3 | verde | — | no | hecha |
| V1 | tester | Opus · high | C1 | — | — | no | hecha |
| C2 | orquestador | — | V1 | — | — | no | hecha |
| R1 | arquitecto | Opus · high | C2 | — | — | no | hecha |
| C3 | orquestador | — | R1 | — | — | no | hecha |
| D1 | devops | Haiku · medium | R1 | — | — | no | hecha |

## Preparación

### K1 · Preparar la rama
Contexto: `infra/ci/base-mutantes`
Escribe en: `infra/ci/base-mutantes`
Hacer: anotar el commit anterior. No hay contrato que aplicar ni nada que generar.
Hecho cuando: la suite de la 006 está en verde en ese commit.

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 02b, 03d, 06b, 08b, 09b, 11c, 18b, 20 y 22
Escribe en: `docs/diseno/`
Hacer: Ventas por enviar (con una no aceptada; sin conexión y una abierta; vacía), Inicio (con 3 por enviar; a 2 días; bloqueado por días; por el reloj), Escanear bloqueado, Venta lista, Productos, Producto nuevo sin internet, Ajustes (con ventas por enviar; sin internet) y Cambiar PIN sin internet, con los textos exactos.
Hecho cuando: están la fuente, la imagen y su fila en el README.

## Pruebas en rojo

### T1 · Permiso, catálogo y cola
Contexto: `plan.md` («Contratos», «Valores exactos»), `app/src/ventas/{ventas,archivo}.ts`, `app/src/productos/catalogo.ts`, `app/src/{ventas,productos,acceso}/tests/`
Escribe en: `app/src/{ventas,productos}/*.test.ts`, `app/src/**/tests/`
Hacer: sin pantallas, CA-1 a CA-7 (datos), CA-9 a CA-15, CA-18, CA-19, CA-23, CA-24 y CA-26 (datos). `permisoDe` con una tabla. CA-18 con semilla fija, unos 40 cortes y menos de 60 segundos. CA-23 parte de archivos hechos como los de la 006. Lo suyo de la tabla de pruebas que cambian.
Hecho cuando: cada prueba nueva falla porque falta su función. CA-18 puede pasar ya: es lo esperado.

### T2 · Pantallas
Contexto: `plan.md` («Sin señal, pantalla por pantalla», «Pantallas»), lo que dejó T1
Escribe en: `app/src/{ventas,productos,acceso}/*.test.tsx`, `app/src/productos/tests/pantallas.ts`
Hacer: CA-1 a CA-17, CA-20, CA-22, CA-25 y CA-26 con textos, medidas y lector de pantalla. CA-11 mira todo lo que se pinta, no solo el final. CA-16 recorre la tabla fila por fila. Lo suyo de la tabla de pruebas que cambian.
Hecho cuando: cada prueba nueva falla porque falta su pantalla o su texto.

### T3 · Servidor y escenarios reservados
Contexto: `docs/02-requerimientos.md` (CO-10), `api/crates/servidor/tests/base_ventas.rs`
Escribe en: `api/crates/servidor/tests/`; la rama de la metodología para los escenarios reservados
Hacer: CA-21 por la ruta, con las horas de los dos celulares; pasa desde el inicio, porque el servidor no cambia. Aparte, de 3 a 6 reservados de la app: cola larga con cortes, 3 días y reloj encadenados, sin repetir los números de `spec.md`.
Hecho cuando: CA-21 en verde, y los reservados corren sin que nadie más conozca su contenido.

## Implementación

### F1 · Permiso, catálogo y cola
Contexto: `plan.md`, `app/src/ventas/`, `app/src/productos/{catalogo,useCatalogo,fila}.ts`, ADR 0006
Escribe en: `app/src/ventas/*.ts`, `app/src/productos/*.ts`; y en `escanear.tsx` e `inicio.tsx`, solo lo justo para que compilen con `sin_permiso`
Hacer: `permiso.ts`, la tabla `conexion`, quitar `fallo` con la primera respuesta, los datos nuevos de las ventas, `probarOtraVez`, `yaLaAnote` y `useSinInternet`. CA-24: la primera lista no espera al envío. El recorrido del envío y `archivo.ts` no cambian.
Hecho cuando: pasan las pruebas de T1 y las anteriores sin pantallas, y lint y tipos.

### F2 · Vender y ver lo que falta
Contexto: `docs/diseno/` de P1 (fuente e imagen), `plan.md` («Pantallas»), la tarjeta y las notas de la 006 en `app/src/ventas/`
Escribe en: `app/src/app/{por-enviar,inicio,escanear,cobrar,venta-lista}.tsx`, `app/src/ventas/*.tsx`, `app/src/ventas/textos.ts`
Hacer: la pantalla nueva con `FlatList`, las notas y la tarjeta de bloqueo una sola vez para las dos pantallas, y los textos de Cobrar y Venta lista. CA-25, en `escanear.tsx`.
Hecho cuando: pasan sus pruebas de T2 y las anteriores, y lint y tipos.

### F3 · Las demás pantallas
Contexto: `docs/diseno/` de P1, `plan.md` («Sin señal, pantalla por pantalla»)
Escribe en: `app/src/app/{productos,ajustes,cambiar-pin,ingreso,registro}.tsx`, `app/src/productos/Formulario.tsx`
Hacer: los avisos arriba, los botones apagados, la tarjeta y la fila de Ajustes, la espera al pasar a kilo con lo que ya usa «Corregir», y CA-26 en `ajustes.tsx` con `olvidarSesion`.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

## Control

### A1 · Ataque
Contexto: el de su ficha; módulo «Cola sin internet» y «Agrega» de `spec.md`
Escribe en: `app/src/ventas/adversarial*.test.ts`
Hacer: unas 15 pruebas, primero sin leer el código. Dos metas: que alguien venda más de 3 días reales con la app en uso, y que alguien con derecho a vender no pueda. Además, perder de vista el dinero de una no aceptada, y morir en cada operación nueva.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `app/src/`
Hacer: el cambio mínimo. Sin hallazgos, se omite. Segunda ronda de A1 solo si hubo medios o altos.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`, los escenarios de T3
Escribe en: `resultados.md`; al final, los reservados pasan a `app/src/ventas/`
Hacer: evidencia de cada criterio, reservados, cobertura de los archivos que cambian (90 % o más) y capturas comparadas con el diseño. En la versión web y contra el servidor real: cortar la red, vender 20, volver y verlas llegar con el stock que toca. Una app de la 006 con ventas en cola, actualizada.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila de R1.

### C2 · Lo que halló V1
Los cinco problemas de `resultados.md` y las pruebas que faltaban. Los escenarios reservados pasan a `app/src/ventas/escenarios-007*.test.ts*`.

### R1 · Revisión final
Contexto: el diff completo desde `infra/ci/base-mutantes`, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: ADR 0006 y `03-arquitectura.md`, «Sin internet» (sin pausas crecientes, qué es contacto y que se bloquea empezar); en `04-backlog.md`, lo de «Listo para lo que sigue» para la 014, la 023 y la publicación; ataques nuevos; en `POR-PROBAR.md`, lo de abajo.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### C3 · Lo que pidió R1
Las filas de `HALLAZGOS.md` que dicen «Corregido tras R1».

### D1 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, fila en `METRICAS.md` y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Para `POR-PROBAR.md`

| Qué probar | Pasos |
| --- | --- |
| Un día sin señal | Modo avión, vender 20, cerrar la app y apagar el celular a la mitad. Al volver la señal llegan las 20, y el aviso se va solo |
| ¿Se entiende? | Mostrar «Faltan enviar 3 ventas» a alguien que no usa computadora: ¿se asusta? ¿Sabe que tiene que abrir la app? |
| Wifi sin internet | Conectarse a un wifi que no navega y abrir la app: ¿cuánto tarda en decir «Sin internet»? |
| 3 días | Modo avión y adelantar la fecha 3 días: sale «Conéctate para seguir vendiendo». Quitar el modo avión: se va solo |
| Arreglar la hora | Modo avión, atrasar la hora 1 hora: «Arreglar la hora» abre la fecha del celular; ponerla bien y volver: se vende |
| Quedarse sin batería | Dejar que el celular se apague del todo, prenderlo sin señal y abrir la app: ¿conserva la hora? ¿Deja vender? |
| Celular lleno | Llenar la memoria y confirmar una venta dos veces: ¿se entiende el aviso? Liberar espacio y confirmar: queda una |
| Muchas ventas | Con 100 en cola, volver la señal y seguir vendiendo: la cámara no se traba |
| Letra grande y lector de pantalla | La lista, los avisos y la tarjeta de bloqueo se leen completos |
