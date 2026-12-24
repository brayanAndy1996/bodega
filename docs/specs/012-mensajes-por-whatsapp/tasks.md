# 012 · Tareas

Empieza cuando la 011 esté cerrada. No lleva esqueleto: los contratos de `plan.md` están comparados con el código en `0f87c40`. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md` y `contrato/valores.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(012): …`. Pruebas con `--maxWorkers=2`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F1 | hecha |
| F1 | frontend | Sonnet · high | 011 cerrada, P1 | — | — | no | pendiente |
| T1 | tester | Sonnet · high | F1 | después | — | no | pendiente |
| V1 | tester | Sonnet · high | T1 | — | — | no | pendiente |
| D1 | devops | Haiku · medium | V1 | — | — | no | pendiente |

### P1 · Dibujar las pantallas
Contexto: `plan.md` («Pantallas»), `valores.md` (los textos), `docs/diseno/README.md`, `docs/diseno/generar/`, pantallas 08, 08e, 08g, 15, 15c, 26 y 26d
Escribe en: `docs/diseno/`
Hacer: los 14 estados: 5 de «Venta lista», 2 de «Venta», 5 de «Cuenta» y 2 de la pregunta. Los de 360×640 llevan ese nombre. Si algo no cabe ahí, avisar antes de cambiar un texto.
Hecho cuando: están la fuente, la imagen y su fila en el README.

### F1 · Los mensajes y sus botones
Contexto: `plan.md`, `docs/diseno/` de P1 (fuente e imagen), `app/src/tiquetera/{papel,venta}.ts`, `app/src/clientes/`, `app/src/ventas/{textos,useSinApuro}.ts`, `app/src/app/{venta-lista,ventas/[id],cuenta/[id]}.tsx`
Escribe en: `app/src/mensajes/`, esas tres pantallas, `app/src/acceso/{Boton,Iconos}.tsx` y `app/src/tiquetera/BotonImprimir.tsx`
Hacer: las funciones de «Contratos», los botones, la pregunta y sus lugares. Nada de esto escribe en el registro.
Hecho cuando: `npm run lint && npm run tipos` en verde, y de las pruebas fallan solo las de la tabla del plan; informas cuáles.

### T1 · Pruebas
Contexto: `spec.md`, `valores.md`, la tabla de pruebas de `plan.md`, `app/src/mensajes/`
Escribe en: `app/src/**/*.test.ts`, `app/src/**/*.test.tsx`
Hacer: CA-1 a CA-12 con los valores escritos en la prueba, no tomados del código; `Linking.openURL` simulado, también rechazando con el enlace en su error. Un caso feliz y uno de error por comportamiento. Actualizar las de la tabla.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde. Si una descubre un defecto, lo corrige frontend y lo revisa otro agente.

### V1 · Verificar
Contexto: `spec.md`, `docs/diseno/` de P1
Escribe en: `resultados.md`, `docs/specs/POR-PROBAR.md` (lo de abajo)
Hacer: evidencia de cada criterio, todas las pruebas de Rust y de TypeScript, y capturas de los 14 estados comparadas con el diseño. En la versión web, contra el servidor real, ver el enlace que se abre desde las tres pantallas.
Hecho cuando: ningún criterio queda sin comando y salida, y `npx expo export --platform android` termina.

### D1 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`, «Listo para lo que sigue» de `plan.md`
Escribe en: `docs/specs/`, `docs/04-backlog.md`, `README.md`
Hacer: `cierre.md`, filas en `METRICAS.md` y `ESTADO.md`, «Lo que la 012 deja listo» en el backlog con feriados y consulta en «Publicación», cómo probarlo en el README, y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI en verde.

## Para `POR-PROBAR.md`

Con nombres inventados y **tu propio número** como cliente.

| Qué probar | Pasos |
| --- | --- |
| Mandar un detalle | Cobrar algo y tocar «Enviar detalle por WhatsApp»: ¿se abre WhatsApp y pregunta a quién? ¿El mensaje se lee bien? |
| Recordar una deuda | Desde «Cuenta»: se abre el chat de ese número, con el texto puesto y sin enviar. ¿El tono es el tuyo? |
| Dos WhatsApp | Con WhatsApp y WhatsApp Business instalados: ¿qué pasa? |
| Sin WhatsApp | En un celular que no lo tenga: ¿se entiende qué hacer? |
| Fuera de hora | Un domingo o después de las 8 de la noche: ¿la pregunta ayuda o molesta? |
| Volver | Después de enviar, el botón atrás de Android regresa a la misma pantalla |
| Venta larga | Con más de 50 productos: ¿el mensaje llega entero hasta el total? |
| Letra grande y lector de pantalla | «WhatsApp» y la pregunta se leen completas |
