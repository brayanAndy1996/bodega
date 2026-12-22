# 028 · Tareas

Empieza cuando la 009 esté cerrada. Cada agente **escribe solo en las carpetas de su tarea**. Contexto de todos: `spec.md`, `plan.md` y `contrato/papel.md`. Los commits los hace el orquestador; si tocan pruebas, van aparte como `test(028): …`.

**Con la 010 a la vez**: P1, K2, T1, F1, F2 y D1 pueden ir junto a cualquiera de sus tareas. T2 y F3 no van a la vez que las partes de app de la 010: las dos cambian `cobrar`, `venta-lista` y `ventas/[id]`.

| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | quien dibuja | Opus · high | — | — | — | ∥ todo hasta F3 | pendiente |
| K2 | frontend | Sonnet · medium | 009 cerrada | — | — | ∥ T1, P1 | pendiente |
| T1 | tester | Opus · high | 009 cerrada | rojo | — | ∥ K2, D1, P1 | pendiente |
| T2 | tester | Sonnet · high | T1, P1 | rojo | — | ∥ F1, F2, D1 | pendiente |
| F1 | frontend | Opus · medium | T1, K2 | verde | — | ∥ T2, F2, D1 | pendiente |
| F2 | frontend | Opus · high | K2 | — | — | ∥ T1, T2, F1 | pendiente |
| F3 | frontend | Sonnet · high | F1, T2, P1 | verde | — | ∥ D1, A1 | pendiente |
| D1 | devops | Sonnet · medium | K2, F2 | — | — | ∥ T1, T2, F1, F3 | pendiente |
| A1 | adversario | Opus · high | F1 | — | sí | ∥ F3, D1 | pendiente |
| C1 | frontend | Sonnet · high | A1, F3 | verde | — | no | pendiente |
| V1 | tester | Sonnet · high | C1, D1 | — | — | no | pendiente |
| R1 | arquitecto | Opus · high | V1 | — | — | no | pendiente |
| D2 | devops | Haiku · medium | R1 | — | — | no | pendiente |

## Preparación

**El módulo nativo.** La ficha del frontend dice que no se agregan módulos nativos propios. `app/modules/tiquetera/` es la única excepción, y está escrita en los ADR 0003 y 0011. Quien reciba F2 lleva esa frase en su encargo; la ficha no se cambia sin que el usuario lo decida.

### P1 · Dibujar lo que falta
Contexto: `plan.md` («Pantallas», «Si no sale»), `papel.md`, `docs/diseno/README.md`, `docs/diseno/generar/spec_028.py`, pantallas 02e, 08d, 18c y 26
Escribe en: `docs/diseno/`
Hacer: corregir 08e, 18d y el papel; agregar los estados marcados «Falta», las cinco variantes de «elegir», la nota de «Inicio» y los papeles de 48 letras y anulado, tomados de `papel.md`.
Hecho cuando: están la fuente, la imagen y su fila en el README, ya sin «Borrador».

### K2 · Paquete, nombre y comandos
Contexto: `plan.md` («Archivos», «Cómo se instala»), `app/app.json`, `app/package.json`, `package.json`
Escribe en: `app/app.json`, `app/package.json`, `package.json`, `package-lock.json`
Hacer: `npx expo install expo-dev-client`; `android.package`: `com.mibodega.prueba`; `start` pasa a `expo start --go` y nace `app:instalada` con `--dev-client`. No dejar la carpeta `app/android/`.
Hecho cuando: lint, tipos y pruebas en verde, y `npx expo export --platform android` termina.

## Pruebas en rojo

### T1 · El papel y la fila
Contexto: `papel.md`, `plan.md` («Contratos», «Imprimir, por dentro»), `app/src/ventas/{lineas,ventas}.ts`, `app/src/calculo/`
Escribe en: `app/src/tiquetera/*.test.ts`, `app/src/tiquetera/tests/`
Hacer: el simulador en `tests/impresora.ts`: lee los bytes, dibuja los renglones y falla ante una orden, un ancho o un byte que `papel.md` no diga. CA-1 a CA-8, CA-9 (lo guardado) y CA-13 a CA-17, CA-20 y CA-21 con un módulo falso y reloj falso.
Hecho cuando: cada prueba falla porque falta su función, y el simulador rechaza `1B 70 00`, un renglón de 33 letras y un `7F`.

### T2 · Pantallas
Contexto: `docs/diseno/` de P1, `plan.md` («Pantallas», «Si no sale»), lo que dejó T1
Escribe en: `app/src/tiquetera/*.test.tsx`, `app/src/{ventas,acceso}/*.test.tsx`
Hacer: CA-9 a CA-15, CA-18 a CA-20 y CA-22 con textos exactos, medidas y lector de pantalla; el permiso en Android 11, 12 y 16; cada fallo con su botón; y que sin tiquetera nada cambie en 08d y 26.
Hecho cuando: cada prueba nueva falla porque falta su pantalla o su texto.

## Implementación

### F1 · Papel, guardado y fila
Contexto: `papel.md`, `plan.md` («Contratos», «Imprimir, por dentro»), `app/src/ventas/lineas.ts`, `app/src/productos/fila.ts`, `app/src/acceso/sesion.ts`
Escribe en: `app/src/tiquetera/*.ts`, `app/src/acceso/sesion.ts`
Hacer: `papel`, `venta`, `elegida`, `nativo`, `imprimir` y los textos.
Hecho cuando: pasan las pruebas de T1, lint y tipos.

### F2 · El módulo nativo
Contexto: `plan.md` («El módulo», «Permisos», «Lo que enseñó la sonda»), `node_modules/expo-modules-core/android/`
Escribe en: `app/modules/tiquetera/`
Hacer: las tres funciones de `Nativo` y el manifiesto, en un archivo Kotlin de unas 120 líneas o menos, comentado para quien no sabe Kotlin.
Hecho cuando: en una copia fuera del repositorio, `npx expo prebuild --platform android --no-install` y `./gradlew :tiquetera:compileDebugKotlin` terminan. Si el SDK de Android no está, lo comprueba D1.

### F3 · Pantallas
Contexto: `docs/diseno/` de P1 (fuente e imagen), `plan.md` («Pantallas»)
Escribe en: `app/src/app/{tiquetera,ajustes,cobrar,venta-lista,inicio}.tsx`, `app/src/app/ventas/[id].tsx`, `app/src/tiquetera/*.tsx`, `app/src/productos/recados.ts`
Hacer: la pantalla nueva y los botones y avisos, una sola vez para las dos pantallas. En `cobrar.tsx`, `imprimirAlCobrar` sin `await`.
Hecho cuando: `npm run lint && npm run tipos && npm test` en verde y `npx expo export --platform android` termina.

### D1 · El archivo para instalar
Contexto: `plan.md` («Cómo se instala»), `.github/workflows/nivel-1.yml`
Escribe en: `.github/workflows/apk.yml`, `.gitignore`, `README.md`
Hacer: el trabajo «App para instalar», con Java 21, `contents: read` y sin secretos. Falla si `aapt2 dump permissions` muestra ubicación o `BLUETOOTH_SCAN`, o falta `BLUETOOTH_CONNECT`. `app/android/` en `.gitignore`. Los 7 pasos en el README.
Hecho cuando: `mi-bodega.apk` se descarga desde una corrida en verde, y dos corridas llevan la misma firma.

## Control

### A1 · Ataque al papel y a la fila
Contexto: el de su ficha; la tabla de ataques de `spec.md`
Escribe en: `app/src/tiquetera/adversarial*.test.ts`
Hacer: unas 10 pruebas, primero sin leer el código. Dos metas: que un nombre escrito por una persona llegue a la impresora como orden, y que imprimir cambie, repita o demore una venta.
Hecho cuando: cada hallazgo se repite y tiene su fila para `HALLAZGOS.md`.

### C1 · Corregir hallazgos
Contexto: las filas de A1 y sus pruebas
Escribe en: `app/src/`
Hacer: el cambio mínimo. Sin hallazgos, se omite. No hay segunda ronda, salvo hallazgo alto.
Hecho cuando: toda la suite en verde.

### V1 · Verificar
Contexto: `spec.md`
Escribe en: `resultados.md`
Hacer: evidencia de cada criterio, los papeles dibujados por el simulador junto a `papel.md`, cobertura y capturas comparadas con el diseño. En la versión web, sin módulo: vender y abrir «Tiquetera». Del archivo del CI: permisos, firma y que no lleve una dirección.
Hecho cuando: ningún criterio queda sin comando y salida, o sin su fila de R1.

### R1 · Revisión final
Contexto: el diff completo, el Kotlin renglón por renglón, `spec.md`, `resultados.md`
Escribe en: `docs/`
Hacer: ADR 0011 a aceptado; en `03-arquitectura.md`, M17 y «Ver la app en tu celular»; en `04-backlog.md`, «Listo para lo que sigue»; en `ATAQUES.md`, los de la spec; en `POR-PROBAR.md`, lo de abajo.
Hecho cuando: aprobada, o devuelta con la lista exacta de cambios.

### D2 · Cerrar
Contexto: `docs/specs/_plantilla/cierre.md`
Escribe en: `docs/specs/`
Hacer: `cierre.md`, fila en `METRICAS.md` y subir con `infra/ci/subir.sh`.
Hecho cuando: los dos niveles del CI y el del archivo, en verde.

## Para `POR-PROBAR.md`

Todo pide la app instalada y una tiquetera, salvo la primera y la última fila.

| Qué probar | Pasos |
| --- | --- |
| Instalar la app | README, «Cómo instalar la app que imprime». ¿Algún aviso del celular dice otra cosa? |
| Conectar la tiquetera | Prenderla, unirla en el Bluetooth y elegirla en Ajustes. ¿Salió en la lista? ¿Pidió clave? ¿Cuál es su marca y modelo? |
| Las letras | «Imprimir una prueba»: ¿qué número se lee mejor? ¿La raya entra en un renglón? ¿Sale algún punto o signo suelto al inicio? |
| Una venta | Vender con vuelto y con redondeo, e imprimir: los montos son los de la pantalla, y el papel sale hasta «No es boleta ni factura.» |
| Una venta larga | 60 productos: ¿sale entera? Si le falta el final, anotar cuánto faltó |
| Sin papel | Imprimir sin papel y luego ponerlo: ¿qué dice la app? ¿Sale solo lo que faltaba? |
| Apagada y lejos | Imprimir con la tiquetera apagada, a 15 metros y alejándose a la mitad: la venta sigue y el aviso dice qué revisar |
| Bluetooth apagado y tiquetera olvidada | Apagar el Bluetooth e imprimir; después, desunirla e imprimir: el botón lleva al lugar correcto |
| Dos celulares | Los dos con la misma tiquetera, uno tras otro: el segundo imprime sin apagar nada |
| Siempre al cobrar | Encenderlo y vender 10 seguidas: un papel por venta, y «Nueva venta» no espera |
| Sin internet | Modo avión con el Bluetooth prendido: vender e imprimir |
| Android viejo | En uno con Android 11 o menos: no pide permiso e imprime |
| Expo Go | Abrir la app ahí: vende igual, y «Tiquetera» dice que esa app no imprime |
