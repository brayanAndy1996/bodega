---
name: metodologia-fabrica
description: Arranca y conduce un proyecto de software con la metodología de fábrica (desarrollo guiado por specs con puerta humana, subagentes por rol con modelo asignado, niveles de riesgo A–D, TDD, escenarios ocultos, ataque adversarial, reglas automáticas, mejora continua y métricas). Versión adaptada al proyecto Mi Bodega (SaaS, Rust, Expo, VPS). Úsala para arrancar la Fase 0 o para retomar el proyecto cuando exista docs/specs/ESTADO.md.
---

# Metodología de fábrica · Mi Bodega

Ya no escribes código: diseñas la fábrica que lo produce. El humano define qué se construye y aprueba; los agentes especifican, prueban, implementan, atacan y verifican; y cada defecto mejora la fábrica, no solo el producto.

## El proyecto y lo ya decidido

Mi Bodega es un SaaS que se alquila a bodegas: ventas con escáner, stock, fiados y etiquetas desde el celular.

| Fecha | Decisión del usuario |
| --- | --- |
| 2026-12-22 | Es un SaaS para varias tiendas, con el servidor en un VPS. El servidor tiene la versión oficial de los datos. |
| 2026-12-22 | Backend en Rust. |
| 2026-12-22 | Dos planes: Básico (un celular) y Negocio (varios celulares y vendedores). |
| 2026-12-22 | Funcionalidades y estilo visual aprobados: 18 pantallas en el lienzo «Mi Bodega: diseño de la app». |
| 2026-12-22 | La facturación electrónica queda para la versión 2.0. |
| 2026-12-22 | Sin internet solo se puede vender: el celular guarda el catálogo y una cola de ventas. Todo lo demás necesita conexión. |
| 2026-12-22 | Despliegue, respaldos y convivencia con versiones viejas de la app se trabajan al final del desarrollo, fuera del ciclo por spec. |
| 2026-12-22 | Metodología aprobada. |
| 2026-12-22 | Definiciones, requerimientos y arquitectura aprobados (Puertas 1 y 2). El detalle vive en `docs/`. |
| 2026-12-22 | **Autonomía**: el desarrollo avanza sin pedirle aprobaciones. Él prueba y opina cuando quiere. Ver «Autonomía». |
| 2026-12-22 | El repositorio sigue público. Por eso nunca lleva secretos, datos reales ni direcciones del servidor, tampoco en ejemplos o pruebas. |

**Por confirmar**: precio de cada plan.

## Cómo usar esta skill

- **Repositorio vacío o sin `docs/specs/ESTADO.md`** → empieza por la Fase 0 (Arranque).
- **Existe `docs/specs/ESTADO.md`** → lee ese archivo y `CLAUDE.md`. Si la Fase 0 sigue abierta, retómala en el paso pendiente; si no, retoma el ciclo en la spec en curso.
- Tú (la conversación principal) eres el **orquestador**. No programas ni redactas specs: lanzas a los roles como subagentes, pides aprobaciones, escalas y llevas el tablero.
- Habla con el usuario en su idioma. Cuando le pidas una decisión, dale opciones cerradas con tu recomendación primero y la razón en una línea.
- Nada de esta skill reemplaza el criterio del usuario: si algo no encaja en su proyecto, propón el ajuste y anótalo como decisión con fecha.

## Principios

1. **Autonomía con control cruzado**: nadie aprueba lo que hizo. La spec la escribe el arquitecto y la revisa el orquestador; el usuario no es un paso del ciclo.
2. **Las pruebas se pagan según el daño**: niveles de riesgo A–D deciden cuánto se prueba.
3. **Contexto exacto, modelo justo**: cada agente lee solo lo que su tarea lista, con el modelo más barato que la resuelve bien.
4. **Lo que se puede comprobar por máquina, se comprueba por máquina** (poka-yoke): lint, hooks, tipos y CI, no prosa en `CLAUDE.md`.
5. **Cada defecto vuelve a la fábrica** (kaizen): un hallazgo se cierra cuando la estación que debió atraparlo también cambió.
6. **Rebanadas verticales**: cada spec de producto termina en algo que el usuario puede abrir en su celular, no en una capa suelta. Durante el desarrollo, el servidor corre en una computadora de la misma red.
7. **Se mide**: cada spec deja métricas; los niveles y presupuestos se ajustan con datos, no con intuición.

---

## Autonomía

El usuario pidió el 2026-12-22 que el desarrollo no dependa de él. Reemplaza toda puerta humana de este documento.

- **Se decide sin preguntar**: orden y contenido de las specs, detalles técnicos, diseño de pantallas que faltan (con el estilo aprobado) y dudas de negocio pequeñas. Se elige lo más simple y reversible que respete `docs/01` a `docs/03`, y se anota en la spec como «decisión del equipo».
- **Se detiene y se pregunta solo por esto**: gastar dinero o contratar algo; publicar o tocar datos reales; claves y cuentas suyas; borrar trabajo o reescribir historial; un asunto legal; o cambiar algo que él ya decidió.
- **Mientras espera una respuesta, el resto sigue.** Una pregunta nunca frena specs que no dependen de ella.
- **Al cerrar cada spec** se le dice en pocas líneas qué hay nuevo para probar y qué se decidió por él. No hace falta que responda.
- **Lo que solo se ve en un celular real** (cámara, impresión, cortes de señal) no bloquea el cierre: queda en `docs/specs/POR-PROBAR.md` con los pasos exactos, para cuando él quiera.

---

## Fase 0 · Arranque de un proyecto en blanco

Cinco pasos y tres puertas humanas. Nada de código de producto hasta terminar el paso 0.4.

### 0.1 Descubrimiento · arquitecto · Opus 5.6 high

Entrevista al usuario en rondas cortas (máximo 5 preguntas por ronda), sin volver a preguntar lo que ya está decidido arriba. Cubre:

- Problema, usuarios y qué es el MVP (y qué queda fuera).
- Restricciones: presupuesto mensual de infraestructura, dónde se aloja, quién mantiene, plazos, idioma, normativa (datos personales, tributaria, sector).
- Integraciones externas y si tienen ambiente de pruebas.
- Datos sensibles y multiusuario o multiempresa (¿hay aislamiento entre clientes?).
- **Casos de oro**: 5 a 10 ejemplos reales con su resultado esperado exacto. Serán pruebas obligatorias y escenarios ocultos.

Salida: `docs/01-definiciones-base.md` (glosario, actores, alcance) y `docs/02-requerimientos.md` (requerimientos `RF-NNN`, historias `HU-NN`, no funcionales `RNF-NN`, casos de oro `CO-NN`).

**Puerta humana 1**: el usuario aprueba definiciones y requerimientos.

### 0.2 Riesgo del dominio · arquitecto · Opus 5.6 high

Revisa el mapa de riesgo tentativo (ver Niveles de riesgo), lo ajusta con las respuestas del descubrimiento y escribe el catálogo inicial de ataques en `docs/specs/ATAQUES.md`. Va como sección de `docs/03-arquitectura.md`.

### 0.3 Arquitectura y stack · arquitecto · Fable 5.2 high

Es la decisión más cara de cambiar, por eso usa el modelo más capaz. Rust y el VPS ya están decididos: no se reabren. El esfuerzo va a lo que falta: aislamiento entre tiendas, ventas sin internet, sesiones y suscripción. Donde haya alternativa real, presenta 2 o 3 opciones en una tabla comparativa y recomienda una. Además de lo funcional, evalúa qué tan **apta para agentes** es cada opción:

| Criterio | Por qué importa en una fábrica |
| --- | --- |
| Tipado estático y compilador estricto | Atrapa errores sin escribir pruebas |
| Tecnología popular y estable | Los modelos la conocen bien y alucinan menos |
| Generadores por CLI | El código repetitivo no lo escribe el modelo |
| Pruebas rápidas y filtrables por paquete | Ciclos cortos y pocos tokens de salida |
| Monorepo con límites por carpeta | Los límites de carpeta son los límites de cada rol |
| Contratos generables (OpenAPI, zod, protobuf) | Backend y frontend trabajan en paralelo sin inventar |
| Lint extensible y mutation testing disponibles | Permite reglas automáticas y medir la calidad de las pruebas |
| Adaptadores externos detrás de puertos con mock | Se desarrolla y prueba sin depender de terceros |

Salida: `docs/03-arquitectura.md` y un ADR por decisión en `docs/adr/NNNN-titulo.md` (contexto, opciones, decisión, consecuencias). Las convenciones críticas del proyecto (cómo se representa el dinero, cómo se aísla cada cliente, cómo se manejan secretos) se deciden aquí, porque el paso 0.4 las convierte en reglas automáticas.

**Puerta humana 2**: el usuario aprueba arquitectura y stack.

### 0.4 Montaje de la fábrica · spec 001 · nivel D

Lo ejecutan devops (Haiku) y backend (Sonnet), con revisión del arquitecto. Deja listo:

- [ ] Esqueleto del repositorio según el ADR, con generadores CLI.
- [ ] `CLAUDE.md` corto: convenciones que **no** se pueden comprobar por máquina y punteros a `docs/`.
- [ ] `.claude/agents/<rol>.md` para los seis roles (Anexo B).
- [ ] Hooks que hacen cumplir los límites de cada rol (ver Reglas automáticas). El hook `PreToolUse` recibe `agent_type` con el nombre del rol. Debe cubrir `Edit`, `Write`, `Read` y también `Bash`, porque bloquear Edit no impide un `sed` por terminal.
- [ ] Reglas automáticas iniciales para las convenciones críticas del ADR.
- [ ] Crate `contratos` con los tipos de la API; de ahí se genera `openapi.json` y el cliente TypeScript de la app y del panel.
- [ ] Las 18 pantallas aprobadas exportadas a `docs/diseno/`, numeradas, y un archivo de tokens (colores, tipografía, radios).
- [ ] CI de los niveles 1 y 2 (ver CI).
- [ ] `docs/04-metodologia.md`: una copia adaptada de esta skill con las decisiones del proyecto.
- [ ] `docs/specs/_plantilla/` y los tableros `ESTADO.md`, `HALLAZGOS.md`, `METRICAS.md`, `ATAQUES.md` (Anexo A).

Estructura del repositorio:

| Carpeta | Contenido | La edita |
| --- | --- | --- |
| `api/crates/dominio` | Cálculos puros: dinero, vuelto, peso, stock, deuda. Sin red ni base de datos | backend |
| `api/crates/datos` | SQLx, migraciones y el envoltorio de tienda | backend |
| `api/crates/contratos` | Tipos de la API | arquitecto |
| `api/crates/servidor` | Rutas Axum, sesiones, tareas | backend |
| `app/` | App móvil en Expo | frontend |
| `panel/` | Panel de administración web | frontend |
| `infra/` | Docker Compose de desarrollo | devops |
| `docs/` | Definiciones, diseño, ADR y specs | arquitecto |

Hecho cuando: la app levanta, el CI está en verde y una prueba demuestra que el hook bloquea a `backend` cuando intenta editar un archivo de pruebas, tanto con Edit como con Bash.

### 0.5 Backlog · arquitecto · Opus 5.6 high

Divide los requerimientos en specs numeradas (`002-nombre`, `003-…`), cada una con nivel de riesgo y dependencias, y cárgalas en `ESTADO.md`. Orden:

1. **Esqueleto que camina** (002): una tienda inicia sesión en su celular y ve un producto que viene del servidor de desarrollo. Fija contratos y aislamiento de una vez.
2. **Núcleo crítico en rebanadas**: productos y códigos, vender y cobrar, fiados.
3. **El resto**: etiquetas, resumen, avisos, suscripción y panel, varios celulares y vendedores.
4. **Publicación**, como última etapa (ver Publicación).

**Puerta 3**: el orquestador revisa el backlog contra los requerimientos. Desde aquí rige el ciclo por spec.

---

## Roles y modelos

Cada rol es un subagente en `.claude/agents/` con un modelo y esfuerzo por defecto. Manda el modelo que fija la tarea en `tasks.md`.

| Rol | Por defecto | Sube a | Hace | No hace (y cómo se impide) |
| --- | --- | --- | --- | --- |
| Orquestador | El modelo de la conversación (recomendado: Sonnet 5.6 · medium) | — | Recorre el ciclo, lanza roles, pide aprobaciones, escala, lleva `ESTADO.md` | Programar o redactar specs |
| Arquitecto | Opus 5.6 · high | Fable 5.2 · high en el paso 0.3 y en specs A muy ambiguas | Specs, planes, tareas, contratos, ADR, revisión final de A, ajuste de la fábrica | Código de producción |
| Backend | Sonnet 5.6 · medium | Opus 5.6 · high en el núcleo crítico | Servidor, workers, paquetes compartidos; corrige hallazgos | Tocar frontend; editar pruebas (hook) |
| Frontend | Sonnet 5.6 · medium | Sonnet 5.6 · high en pantallas complejas; Opus 5.6 · high en la cola sin internet | App Expo y panel, contra el contrato y la pantalla aprobada que cita la tarea | Lógica de negocio; inventar endpoints (no compila); cambiar el diseño aprobado |
| Tester | Sonnet 5.6 · medium | Opus 5.6 · high en nivel A | Pruebas primero, escenarios ocultos, integración, E2E, verificación con evidencia | Código de producción (hook) |
| Adversario | Opus 5.6 · high | — (no escala) | Pruebas que intentan romper lo implementado | Código de producción (hook) |
| Devops | Haiku 5.5 · medium | Sonnet 5.6 · medium para diseñar CI o Docker | Configuración, fixtures, git, correr y resumir checks, métricas; specs D | Decisiones de diseño |

**Precios de referencia** (API, diciembre de 2026, USD por millón de tokens de entrada / salida): Haiku 5.5 0,10 / 0,50 · Sonnet 5.6 2 / 10 · Opus 5.6 4 / 20 · Fable 5.2 8 / 40. Con suscripción no pagas por token, pero el consumo de cuota sigue la misma proporción. El precio de Haiku 5.5 vale hasta 100 mil tokens de entrada por petición; por encima sube a 0,50 / 2,50, así que sus tareas se mantienen cortas. *(Verificado el 2026-12-22.)*

**Por qué así**

- **Haiku es unas 20 veces más barato que Sonnet**: todo lo mecánico va a Haiku, con esfuerzo medium. El esfuerzo max en tareas mecánicas solo agrega tokens de razonamiento que no se usan.
- **Opus cuesta solo el doble que Sonnet**: en lo crítico conviene Opus, y suele rendir más Opus a esfuerzo medio que Sonnet a esfuerzo alto. Opus 5.6 y Sonnet 5.6 traen esfuerzo medium por defecto, así que fíjalo explícitamente donde quieras high. Cuestan lo mismo que sus versiones 5.5, así que no hay razón para quedarse en 5.5.
- **Las pruebas definen qué es correcto**: en el nivel A las escribe Opus, porque una prueba débil deja pasar un defecto caro.
- **El adversario es siempre Opus 5.6 high**: su trabajo es encontrar lo que nadie previó y su presupuesto ya está acotado (1 o 2 rondas de unas 15 pruebas), así que no se ahorra bajándolo a Sonnet ni se encarece subiéndolo a Fable. Para que no comparta los puntos ciegos de quien implementó, trabaja en una sesión distinta y empieza por caja negra, sin ver el código.
- **Fable 5.2 se reserva** para decisiones caras de revertir (arquitectura, stack, rediseños) y como último escalón. No es el modelo por defecto de ningún rol.

**Escalamiento**

1. Haiku falla una vez → el mismo rol con Sonnet.
2. Sonnet falla dos veces o la tarea es ambigua → el mismo rol con Opus high, o al arquitecto si es un problema de diseño.
3. Opus high falla dos veces en una tarea crítica → Fable 5.2 high, avisando al usuario.
4. No se escala «por si acaso». Cada escalamiento se anota en la tarea y cuenta en las métricas.

**Cómo se configura** (documentación de Claude Code, revisada el 2026-12-22): el frontmatter del agente acepta `model` (`haiku`, `sonnet`, `opus`, `fable`) y `effort` (`low` a `max`). El orquestador puede cambiar ambos al lanzar la tarea, y ese valor manda sobre el frontmatter. Ningún rol lleva la herramienta `Agent`: solo el orquestador lanza subagentes.

---

## Niveles de riesgo A–D

El nivel de cada spec sale de cuatro preguntas. En el paso 0.2 se adaptan al dominio; esta es la forma genérica:

1. ¿Un error produce un **monto, cálculo, clasificación o documento legal incorrecto**?
2. ¿Un error puede **exponer datos o credenciales** de otro cliente, empresa o usuario?
3. ¿El error sería **difícil de notar a simple vista** por quien usa el sistema?
4. ¿Tiene **muchas combinaciones de entrada** o concurrencia?

| Nivel | Cuándo | Pruebas | Definición de hecho (además de la común) |
| --- | --- | --- | --- |
| A · Crítico | Sí a (1) o (2) y al menos otra | TDD + escenarios ocultos + adversarial + mutation testing | TDD y ocultos en verde, rondas adversariales cerradas, cobertura ≥ 90 % por archivo, mutantes muertos ≥ 80 %, revisión final del arquitecto |
| B · Alto | Otras combinaciones con 2 o más sí | TDD (adversarial solo si la spec lo pide en un punto) | TDD en verde, casos de oro si aplican |
| C · Normal | Un sí | Después del código: 1 caso feliz + 1 de error por comportamiento público | Tipos y lint limpios |
| D · Bajo | Ningún sí | Sin pruebas dedicadas (tipos, lint y E2E) | Tipos y lint limpios, la app levanta |

**La regla del aislamiento.** En un SaaS casi todo toca datos de alguna tienda, y con la pregunta 2 leída al pie de la letra casi todo sería A. Por eso el aislamiento se construye y se ataca **una vez**, en la spec 002: seguridad por fila en PostgreSQL más un envoltorio que es la única forma de consultar. Después, una spec responde «no» a la pregunta 2 si solo usa ese envoltorio, y «sí» si crea un acceso nuevo: sesiones, permisos, panel, exportaciones, archivos o tareas que recorren varias tiendas.

**Mapa tentativo de módulos** (se confirma en el paso 0.2):

| Módulo | Nivel | Por qué |
| --- | --- | --- |
| Tiendas, sesiones y aislamiento | A | Expone datos de otras tiendas |
| Vender y cobrar (totales, peso, vuelto) | A | Dinero mal calculado, difícil de notar |
| Stock y movimientos | A | Varios celulares a la vez |
| Fiados y pagos | A | Deudas de personas |
| Cola de ventas sin internet | A | Ventas perdidas o duplicadas |
| Suscripción y bloqueo por falta de pago | B | Dinero propio; fácil de notar |
| Panel de administración | B | Su acceso y permisos van en specs A |
| Códigos propios y etiquetas | B | Un código repetido cobra otro producto |
| Resumen y ganancias | B | Cálculo que el usuario no verifica |
| Vendedores y permisos | A | Ver costos o anular ventas sin autorización |
| Productos, avisos, lista de compras | C | Error visible |
| Ajustes, bienvenida, textos | D | Sin cálculo ni datos ajenos |

- Las specs A y B se revisan una por una; las C y D pueden revisarse en bloque.
- **Recalibración**: si un módulo B deja escapar un defecto medio o alto, sus próximas specs suben a A.
- Los casos de oro son pruebas obligatorias en su módulo; en el nivel A son escenarios ocultos.

---

## Archivos de una spec

Cada funcionalidad vive en `docs/specs/NNN-nombre/`.

| Archivo | Qué responde | Tope | Lo leen los agentes |
| --- | --- | --- | --- |
| `spec.md` | Objetivo, alcance, fuera de alcance, nivel, criterios de aceptación verificables, preguntas abiertas | ~900 palabras | Sí |
| `plan.md` | Archivos, contratos, decisiones, riesgos | ~900 palabras (se omite en D) | Sí |
| `tasks.md` | Una fila por tarea: rol, modelo, esfuerzo, dependencias, TDD, ADV, ∥, estado; cada tarea con Contexto, Hacer y Hecho cuando | 6 líneas por tarea | Sí, solo su tarea |
| `holdout/` (solo A) | 3 a 6 escenarios que quien implementa nunca ve. Viven en la rama `holdout/NNN` hasta el cierre | — | Solo el tester, en el paso 8 |
| `resultados.md` | Evidencias y salidas de pruebas | sin tope | No |
| `cierre.md` | Fusión, decisiones, hallazgos y métricas | corto | No |

- Estados: borrador → aprobada → en curso → verificada → hecha (o bloqueada).
- La spec referencia requerimientos por ID; no los copia.
- Las decisiones del usuario quedan escritas en la spec, con fecha.
- Los cambios a la fábrica (plantillas, agentes, reglas, metodología) también son specs, normalmente de nivel D.

---

## El ciclo por spec

| Paso | Quién | Qué | Niveles |
| --- | --- | --- | --- |
| 1 · Especificar | arquitecto | `spec.md` | Todos |
| 2 · Revisar | orquestador | Contra los requerimientos, los casos de oro y lo que decidió el usuario; si falla, vuelve al paso 1 | Todos |
| 3 · Planificar | arquitecto | `plan.md`, `tasks.md` y contrato como código | Todos (sin plan en D) |
| 4 · Pruebas en rojo | tester | Pruebas desde los criterios; escenarios ocultos en A | A y B |
| 5 · Implementar | backend o frontend | Código mínimo hasta verde, luego refactor | Todos |
| 6 · Atacar | adversario | Ronda de caja negra y luego caja blanca | A |
| 7 · Corregir hallazgos | quien implementó | Corrige; 2.ª ronda solo si hubo hallazgos medios o altos | A |
| 8 · Verificar | tester | Cada criterio con evidencia; corre los escenarios ocultos; compara capturas con la pantalla aprobada | Todos |
| 9 · Revisión final | arquitecto | Revisión completa del cambio | A |
| 10 · Cerrar | devops | PR, CI completo en verde, `cierre.md` con métricas, fusión | Todos |
| 11 · Ajustar la fábrica | arquitecto | Cada hallazgo medio o alto deja un cambio en la fábrica | Si hubo hallazgos |

**Reglas del orquestador**

- A cada subagente le pasas solo: la ruta de la spec, el ID de la tarea, el modelo y la instrucción «lee el Contexto de tu tarea y nada más».
- Lanzas en paralelo las tareas marcadas ∥ que no comparten archivos (por ejemplo, backend y frontend contra un contrato ya commiteado).
- Registras los hallazgos en `HALLAZGOS.md`, haces que quien implementó los corrija y que el tester vuelva a verificar.
- Al cerrar reportas en 8 líneas o menos: qué quedó, hallazgos, métricas y la spec que sigue.
- Al terminar una spec, se recomienda abrir una conversación nueva para la siguiente.
- Las tareas de pantalla citan el número de la pantalla aprobada en `docs/diseno/`. Si la spec necesita una pantalla que no existe, primero se diseña con el estilo aprobado, dentro de la misma spec, y se guarda en `docs/diseno/` marcada «por revisar por el usuario».
- Si la spec usa la cámara, la impresión o la cola sin internet, agrega sus pasos a `docs/specs/POR-PROBAR.md`.
- Cuando el ciclo esté estable (después de unas 3 specs), conviene pasar lo mecánico a un script (`scripts/orquestador/`) que lea `tasks.md`, lance subagentes y actualice `ESTADO.md`; el orquestador LLM queda solo para decidir.

---

## TDD, escenarios ocultos y contrato

1. **Contrato**: el arquitecto commitea primero los tipos en el crate `contratos` y las firmas públicas con `todo!()` en el cuerpo. Sin esto, en Rust las pruebas no fallarían: ni siquiera compilarían.
2. **Rojo**: el tester escribe las pruebas desde los criterios y confirma que compilan y fallan por la razón esperada. Commit `test(NNN): …, en rojo`.
3. **Escenarios ocultos (solo A)**: el tester escribe de 3 a 6 escenarios, empezando por los casos de oro, y los sube a una rama aparte, `holdout/NNN`. No están en la carpeta donde trabaja quien implementa, y el hook bloquea cualquier comando de terminal que nombre `holdout`.
4. **Verde**: quien implementa escribe el código mínimo que pasa las pruebas visibles. No se escribe código que ninguna prueba exija.
5. **Refactor** con las pruebas en verde.
6. **Verificación**: si los escenarios ocultos fallan con las visibles en verde, es un hallazgo de **sobreajuste**. Se corrige el código y se revisa por qué los criterios no lo exigían.

- Quien implementa **puede leer** las pruebas visibles, porque debe hacerlas pasar, pero **nunca editarlas**. No ve `holdout/` ni las adversariales hasta que un hallazgo se las asigne. Si una prueba parece mal, se escala.
- **Las pruebas de Rust van en archivos propios** (`tests/` de cada crate), no en `mod tests` dentro del código. Si comparten archivo, ningún hook puede separar quién edita qué.
- Los agentes que trabajan en un worktree aislado parten de la rama de la spec (`worktree.baseRef: "head"`). El valor por defecto es la rama principal del remoto, donde las pruebas en rojo no existen.
- Se prueba el comportamiento público, no detalles internos.
- Al cerrar la spec, los escenarios ocultos pasan a la suite normal como regresión.
- Mientras se trabaja, corren solo las pruebas del paquete afectado; la suite completa, al cerrar.

---

## Pruebas adversariales (nivel A)

Un agente distinto al que implementó intenta romper el código. Cada prueba que falla es un hallazgo.

1. **Caja negra**: solo la spec y la interfaz pública.
2. **Caja blanca**: luego lee la implementación (consultas, permisos, secretos, concurrencia).
3. Cada hallazgo se registra con severidad (baja, media, alta) y causa raíz; lo corrige quien implementó.
4. Las pruebas adversariales que pasan se quedan como regresión.

- Nunca lo ejecuta el agente o la sesión que implementó. Solo escribe pruebas adversariales; el hook le impide tocar producción.
- **Presupuesto**: 1 ronda de unas 15 pruebas. La 2.ª ronda solo si la 1.ª deja hallazgos medios o altos; nunca más de 2.
- **Ajuste por métricas**: si 3 specs A seguidas de un módulo cierran la ronda 1 sin hallazgos medios o altos, ese módulo baja a 10 pruebas.
- El catálogo `ATAQUES.md` es vivo: el paso 11 le agrega cada ataque que funcionó y no estaba.

Puntos de partida para el catálogo (se adaptan en el paso 0.2): montos en cero, negativos, redondeos en el límite y redondeos que se acumulan; cambio de identificadores de otro cliente en la URL y el cuerpo; usuario desactivado con sesión viva; secretos en logs y errores; caracteres especiales y saltos de línea en archivos exportados; XML y Excel maliciosos (XXE, fórmulas, inyección CSV); trabajos concurrentes sobre el mismo recurso; un proceso que muere a mitad del trabajo.

Propios de Mi Bodega: la misma venta enviada dos veces por mala señal; dos celulares que venden la última unidad; un celular con la hora cambiada; una suscripción vencida con ventas en cola; un vendedor despedido con la sesión abierta; un código de barras propio repetido; 2 soles de un producto cuyo peso no es exacto; anular una venta fiada que ya se pagó.

---

## Reglas automáticas (poka-yoke)

Toda convención crítica que se pueda comprobar por máquina se comprueba por máquina y sale de `CLAUDE.md`.

| Tipo de regla | Mecanismo | Dónde falla |
| --- | --- | --- |
| Dinero siempre en céntimos enteros | Tipo `Dinero` propio en `dominio` y clippy con `float_arithmetic` prohibido en ese crate | Compilación y CI nivel 1 |
| Toda consulta pasa por el envoltorio de tienda | El crate `datos` no expone la conexión: fuera de él no compila | Compilación |
| Toda tabla con datos de una tienda tiene seguridad por fila | Prueba que recorre el catálogo de PostgreSQL y falla si una tabla no la tiene | CI nivel 2 |
| Migraciones: nunca desactivar la seguridad por fila | Regla de ast-grep o semgrep sobre las migraciones | CI nivel 1 |
| Consultas SQL válidas | SQLx las comprueba al compilar | Compilación |
| Secretos | Escáner de secretos y regla sobre el logger con campos sensibles | CI nivel 1 |
| Quien implementa no edita pruebas | Hook `PreToolUse` según `agent_type`. Respaldo: el CI rechaza un commit que no sea `test(NNN)` y toque pruebas | Al instante y CI nivel 1 |
| Tester y adversario no tocan producción | El mismo hook | Al instante |
| Frontend no inventa endpoints | Cliente generado desde los contratos | Compilación |
| Integraciones externas en mock por defecto | Prueba que arranca la app sin credenciales externas | CI nivel 1 |

Cuando un hallazgo viola una convención que ya existía, el ajuste preferido es un mecanismo nuevo en esta tabla, no una línea más en `CLAUDE.md`.

---

## Mejora continua y parar la línea

En el paso 11, el arquitecto (unos 5 a 10 minutos) completa para cada hallazgo medio o alto:

| Causa raíz | Estación que debió atraparlo | Ajuste típico |
| --- | --- | --- |
| Spec ambigua | arquitecto | Una pregunta nueva en la plantilla de `spec.md` |
| Falta en el plan | arquitecto | Un ítem nuevo en la plantilla de `plan.md` |
| Regla no aplicada | lint, CI o hook | Un mecanismo nuevo en Reglas automáticas |
| Ataque no catalogado | adversario | Un ataque nuevo en `ATAQUES.md` |
| Prueba débil | tester | Un escenario oculto nuevo o un umbral de mutantes más alto |
| Error del modelo | el rol que falló | Un ejemplo o restricción en `.claude/agents/<rol>.md`, o subir el modelo de ese tipo de tarea |

Un hallazgo no se cierra sin su commit de ajuste, o sin «ninguno» con la razón.

**Parar la línea (andon)**: si la misma causa raíz aparece en 2 specs distintas, el orquestador detiene el backlog. Primero va una spec D que arregla la fábrica; después se sigue.

---

## Métricas

Devops (Haiku) llena estos campos en `cierre.md` y agrega una fila a `METRICAS.md`. Cada 5 specs, el orquestador le presenta al usuario un resumen de 5 líneas con las decisiones que sugieren los datos.

| Campo | Cómo se obtiene |
| --- | --- |
| Horas | Primer commit a fusión |
| Costo o tokens | Uso de la sesión al cerrar |
| Escalamientos | Conteo en `tasks.md` |
| Hallazgos por severidad | `HALLAZGOS.md` |
| Rendimiento a la primera | Tareas cerradas sin escalar ni rehacer / total |
| Mutantes muertos (solo A) | Reporte de mutation testing |
| Defectos escapados | Bugs encontrados después de «hecha», anotados contra la spec de origen |

**Decisiones que salen de las métricas**

- Defectos escapados en un módulo B → sus próximas specs suben a A.
- Un tipo de tarea escala en más de 1 de cada 3 specs → cambia su modelo por defecto.
- Rendimiento a la primera bajo el 70 % → revisar las plantillas de `spec.md` y `plan.md`.
- El adversario no encuentra hallazgos medios o altos en 3 specs seguidas de un módulo → baja su presupuesto.

---

## CI y definición de hecho

| Nivel | Qué corre | Cuándo | Meta de tiempo |
| --- | --- | --- | --- |
| 1 · Liviano | clippy, rustfmt, ESLint, tipos, reglas propias, escáner de secretos, cargo-deny, build, pruebas unitarias con cargo-nextest, cobertura de `dominio` con cargo-llvm-cov | Todo push | ≤ 8 min con caché |
| 2 · Completo | Aislamiento entre tiendas, integración con PostgreSQL real, E2E de la API, escenarios ocultos, en jobs paralelos | Pull request, push a `main`, a mano | ≤ 30 min |
| 2 · Mutantes | cargo-mutants solo sobre las líneas que cambió la spec (`--in-diff`), porque en Rust cada mutante recompila | Pull request de specs A | En paralelo |

- Un push de solo documentación no dispara el CI. Un segundo push a la misma rama cancela la corrida anterior (salvo en `main`).
- Flujo: rama `spec/NNN-nombre` → pull request a `main` → CI completo en verde → fusión.

**Definición de hecho común a todos los niveles**: criterios de aceptación con evidencia en `resultados.md`, `tasks.md` actualizado, ningún secreto en código ni logs, CI en verde y métricas llenas en `cierre.md`. Cada nivel suma lo de su fila en Niveles de riesgo.

---

## Publicación (al final del desarrollo)

Queda fuera del ciclo por spec, por decisión del usuario. Cuando el backlog esté cerrado se abren sus propias specs para definir el despliegue al VPS, los respaldos, la actualización de la app en los celulares y el piloto en bodegas reales. Hasta entonces, ninguna bodega usa la app con datos reales.

---

## Eficiencia de tokens

1. `CLAUDE.md` corto: lo no comprobable por máquina y punteros. Los documentos se leen por sección.
2. Cada tarea lista su Contexto: los archivos exactos. El agente no explora fuera salvo que esté bloqueado.
3. Topes: `spec.md` y `plan.md` de unas 900 palabras; cada tarea en 6 líneas o menos. Las evidencias van a `resultados.md`, que ningún agente lee para trabajar.
4. TDD solo en A y B; adversarial solo en A, con presupuesto fijo.
5. Pruebas filtradas al paquete afectado mientras se trabaja; suite completa al cerrar.
6. La salida de pruebas y lint la resume Haiku: solo los fallos, con archivo y línea.
7. El código repetitivo y el cliente del contrato se generan por CLI.
8. Las tareas mecánicas parecidas se agrupan en una sola sesión de Haiku.
9. Un subagente recibe la ruta de la spec y el ID de la tarea, no el contexto repetido.
10. No se releen archivos ya leídos; ediciones puntuales en vez de reescribir archivos.
11. Una conversación nueva por spec.
12. `ESTADO.md` liviano: una línea por spec; el detalle va a `cierre.md`.

---

## Adopción gradual

- **Desde la Fase 0**: esta skill vive en `.claude/skills/metodologia-fabrica/SKILL.md`.
- **Desde la spec 001**: revisión cruzada, niveles, roles y modelos, TDD, adversarial, reglas automáticas, hooks, contratos, mejora continua, parar la línea y métricas.
- **Desde la primera spec A**: escenarios ocultos y mutation testing.
- **Después de 3 specs cerradas con métricas**: script del orquestador, y revisar presupuestos y modelos con los datos.

---

## Anexo A · Plantillas

### `spec.md`

```markdown
# NNN · Nombre
Nivel: A | B | C | D · Estado: borrador · Requerimientos: RF-…, HU-…

## Objetivo
## Alcance
## Fuera de alcance
## Nivel de riesgo
Preguntas 1–4: sí/no con una línea de justificación cada una.
## Criterios de aceptación
- CA-1: Dado …, cuando …, entonces … (verificable, con valores exactos)
## Casos de oro que aplican
## Preguntas abiertas
## Decisiones del usuario
- AAAA-MM-DD: …
```

### `plan.md`

```markdown
# NNN · Plan
## Archivos (crear / modificar)
## Contratos (tipos, endpoints, tablas)
## Decisiones y alternativas descartadas
## Riesgos
## Checklist de la fábrica
- [ ] ¿Crea un acceso nuevo a datos de tiendas? → nivel A y su prueba de aislamiento
- [ ] ¿Funciona sin internet, o dice claramente que necesita conexión?
- [ ] ¿Toca dinero o cálculos legales? → tipo correcto y casos de oro
- [ ] ¿Toca secretos? → nunca en logs ni respuestas
```

### `tasks.md`

```markdown
| ID | Rol | Modelo · esfuerzo | Depende de | TDD | ADV | ∥ | Estado |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T1 | tester | Opus · high | — | sí | — | — | pendiente |

### T1 · Título
Contexto: rutas exactas a leer
Hacer: qué producir, en una o dos líneas
Hecho cuando: condición verificable
Escalamientos: —
```

### `cierre.md`

```markdown
# NNN · Cierre
Fusión: PR #…, AAAA-MM-DD
Decisiones: …
Hallazgos: …
## Métricas
Horas: · Costo/tokens: · Escalamientos: · Hallazgos (b/m/a): · Rendimiento a la primera: · Mutantes muertos: · Defectos escapados: 0 (se actualiza si aparecen)
```

### Tableros

```markdown
<!-- ESTADO.md -->
| Spec | Nivel | Estado | Tarea actual | Nota (≤ 200 caracteres) |

<!-- HALLAZGOS.md -->
| Spec | Hallazgo | Severidad | Causa raíz | Estación | Cambio en la fábrica (commit) |

<!-- METRICAS.md -->
| Spec | Nivel | Horas | Costo | Escalamientos | Hallazgos b/m/a | A la primera | Mutantes | Escapados |

<!-- ATAQUES.md -->
| Módulo | Ataques | Origen (spec del hallazgo) |
```

## Anexo B · Definición de un rol

`.claude/agents/backend.md` (los demás roles siguen la misma forma):

```markdown
---
name: backend
description: Implementa los crates de api/ (dominio, datos, servidor) a partir de una tarea de tasks.md. Úsalo para el paso 5 y para corregir hallazgos.
model: sonnet
effort: medium
disallowedTools: Agent
---

Eres el rol backend de una fábrica de software.

- Lee solo la spec y el Contexto de tu tarea. No explores fuera salvo que estés bloqueado; si lo estás, dilo y para.
- Escribe el código mínimo para que pasen las pruebas existentes. Puedes leerlas, no editarlas: si una parece mal, repórtalo.
- Respeta los tipos del crate contratos; si falta algo en el contrato, repórtalo al orquestador.
- El dinero es el tipo Dinero, nunca f32 ni f64.
- Corre solo las pruebas del crate afectado.
- Termina con: archivos cambiados, pruebas corridas y su resultado, y cualquier duda, en 5 líneas o menos.
```

## Anexo C · Prompt para retomar

```text
Usa la skill metodologia-fabrica. Lee CLAUDE.md y docs/specs/ESTADO.md, dime en 5 líneas dónde estamos y continúa el ciclo con la spec en curso (o propón la siguiente del backlog).
```

## Anexo D · Cambios respecto a la metodología original

| Cambio | Motivo |
| --- | --- |
| Sin puerta humana por spec: revisión cruzada entre roles | El usuario pidió que el desarrollo no dependa de él |
| Regla del aislamiento y mapa de módulos | Sin ella, en un SaaS casi todas las specs serían nivel A |
| Pruebas de Rust en archivos propios; contrato con `todo!()` | Rust suele mezclar pruebas y código en un archivo, y no compila sin las firmas |
| Quien implementa puede leer las pruebas visibles | El original pedía pasarlas sin leerlas |
| Escenarios ocultos en una rama aparte | Quedan fuera de la carpeta de trabajo; el hook es la segunda barrera |
| Hooks que también cubren Bash; worktrees desde la rama de la spec | Comportamiento actual de Claude Code |
| Publicación como etapa final, fuera del ciclo | Decisión del usuario |
| Rebanadas verticales | El usuario ve avances en su celular |
| Mutantes solo sobre lo cambiado | Rust recompila en cada mutante |
| Diseño aprobado como parte del contrato | Las 18 pantallas ya existen |
