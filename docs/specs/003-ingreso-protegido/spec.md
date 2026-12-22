# 003 · Ingreso protegido

Nivel: A · Estado: aprobada (2026-12-22, por el orquestador; ver «Autonomía» en la skill) · Requerimientos: RF-080, RF-081, RF-082, RF-083 (al cambiar), RF-084, RNF-11; ADR 0008

## Objetivo

Nadie entra probando PIN, y nadie deja al dueño fuera de su propio celular. Cada persona cambia su PIN, y lo que hace queda anotado.

## Alcance

- Servidor: topes de intentos, cambio de PIN y registro de acciones (`bitacora`).
- App: celular bloqueado, cambiar PIN y Ajustes (P18 corregida). Textos en `plan.md`, «Pantallas».

## Fuera de alcance

- Ver o cerrar otros celulares: 013. PIN olvidado y temporal: 021. Mostrar el registro: 024. Purgar lo de más de 2 años y configurar el proxy real: publicación.

## Nivel de riesgo

1. Dinero: no.
2. Datos de otra bodega: sí, decide quién entra.
3. Nadie lo notaría: sí.
4. Combinaciones: sí, muchos intentos a la vez.

## Criterios de aceptación

Topes, mensajes y formatos exactos: `contrato/valores.md`. «Conocido» se define ahí: exige el token de una sesión anterior.

**Bloqueo**

- CA-1: Desde un celular conocido, 5 PIN errados dan 401 y el sexto pedido, aun con el PIN correcto, 429 `demasiados_intentos` con espera de 1 a 900 segundos. A los 15 minutos entra. Otro celular conocido de esa cuenta entra durante el bloqueo. Cuatro errores y un acierto dejan la cuenta en cero.
- CA-2: Desde celulares desconocidos el tope es por número, sin importar `dispositivo` ni cómo se escriba el número: 5 errores bloquean 15 minutos y el décimo en 24 horas, 24 horas. Un conocido entra durante ambos bloqueos.
- CA-3: Copiar `dispositivo`, o enviar el token de otra cuenta, uno inventado o uno de un celular que dejó de ser conocido, se trata como desconocido.
- CA-4: 50 PIN errados a la vez contra un número dan exactamente 5 respuestas 401 y 45 respuestas 429. Ocho ingresos correctos a la vez dan ocho 201. Reiniciar el servidor no borra un bloqueo.
- CA-5: Un número con cuenta y uno sin cuenta dan la misma serie de estados y cuerpos, salvo los segundos de espera. En 20 intentos comparados de cada uno, ninguna mediana de tiempo pasa del doble de la otra.
- CA-6: Repetir un registro no evita el tope: con bodega y celular ajenos y PIN errado, 3 pedidos dan 409; tras 2 errores en `POST /v1/sesiones`, el siguiente da 429 en ambas rutas. Repetir el registro con el PIN correcto da 200 y no gasta intentos ni cupo.

**Conexión**

- CA-7: El PIN 123456 contra 1000 números desde una conexión da 30 respuestas 401 y 970 `conexion_frenada`. Desde esa misma conexión un celular conocido entra, y desde otra conexión también uno nuevo. Al cumplir 60 minutos el error más viejo, se acepta uno más.
- CA-8: Una conexión registra 10 bodegas en 24 horas; la undécima da `registros_frenados` y no guarda nada. Un 409 cuenta como error, no como registro.
- CA-9: Sin proxy configurado, `X-Forwarded-For` no cambia nada. Con proxy, vale la última dirección de la cabecera y solo si el pedido viene de él: 31 errores con direcciones inventadas delante dan un `conexion_frenada`. Dos IPv6 del mismo /64 son una conexión.

**Avalancha**

- CA-10: Con 500 errores a la vez contra el número del dueño desde 20 conexiones, y con 300 contra 300 números desde 10, el dueño entra desde su celular en 3 segundos o menos. También si alguien manda 300 ingresos correctos a la vez con cuentas propias desde otra conexión. Desde la misma conexión del dueño, él entra en 5 segundos o menos. Quien está bloqueado recibe 429 sin que se calcule su PIN. Nadie espera turno más de 5 segundos: recibe 503 y ese intento no cuenta.

**Cambio de PIN**

- CA-11: Con el PIN actual correcto da 204. Esa sesión sigue; las demás de esa persona dan 401 y sus otros celulares dejan de ser conocidos. El PIN viejo no entra y el nuevo sí.
- CA-12: Dan 422 sin gastar intentos: nuevo sin 6 cifras, fácil según RF-083 con su celular, o igual al actual. El actual errado da 403, no cierra la sesión y suma a la misma cuenta que los ingresos de ese celular: al sexto, 429.
- CA-13: En 20 rondas con ingresos y registros repetidos usando el PIN viejo mientras se cambia, no queda ninguna sesión abierta aparte de la que lo cambió. Dos cambios a la vez desde dos celulares: uno da 204, el otro 401 o 403, y queda una sesión.

**Registro de acciones**

- CA-14: Cada acción de `valores.md` deja exactamente una fila, en la misma transacción: si la fila falla, la acción no ocurre. Un bloqueo queda anotado aunque el celular corte la conexión en cualquier momento. `Escritura::anotar` guarda objeto, antes y después, y rechaza otra bodega.
- CA-15: Ningún rol en ejecución cambia, borra ni vacía `bitacora`, ni le pone la hora; `mb_plataforma` tampoco la lee y `mb_tienda` solo lee la de su bodega. El dueño de las tablas solo puede borrar filas de más de 2 años, o una bodega entera. Ni ella ni `intentos_ingreso` contienen PIN, token, celular, dirección o nombre.

**Sesiones**

- CA-21: Una persona abre como máximo 30 sesiones en 24 horas, entre ingresos y registros repetidos: la siguiente da 429 `demasiados_ingresos`. Quien ya tenía sesión sigue adentro y puede cambiar su PIN en 3 segundos o menos.

**App**

- CA-16: Un 429 `demasiados_intentos` al ingresar abre «Espera un momento», que descuenta minutos y al llegar a cero deja probar. En las demás pantallas sale como aviso con la espera.
- CA-17: Ajustes, cambiar PIN y bloqueo tienen los textos y estados del plan. Con los PIN nuevos distintos no se envía nada; tocar dos veces envía uno. Un 403 no saca de la app.
- CA-18: Tras «Salir» o `sesion_cerrada`, el siguiente ingreso envía el token anterior de ese número. En un celular con dos cuentas, cada una envía el suyo.
- CA-19: Al abrir la app con sesión no se pide PIN.
- CA-20: Un `sesion_cerrada` atrasado no borra una sesión más nueva, y si el celular no puede borrar la sesión, la app avisa en vez de quedarse cargando. Al salir del campo, el celular se ve «987 654 321».

Lo demás de la 002 se mantiene, incluidos aislamiento, tiempos (503 en 3 segundos), tamaños, y mutantes en 80 %.

## Ataques que cubre

De `ATAQUES.md`, «Acceso y sesiones»: 5 errores al número de Rosa; un PIN contra 1000 números; 20 a la vez con el número escrito distinto; número con y sin cuenta; PIN viejo en espera; identificadores ajenos en la ruta nueva. El resto es de 013, 021 y 023.

## Casos de oro y preguntas abiertas

Ninguno.

## Decisiones del equipo (2026-12-22, reversibles)

- **La app no pide el PIN al abrirse.** En el mostrador estorba, y sin señal habría que guardar en el celular algo con qué comprobarlo, fácil de adivinar. Ajustes recomienda poner clave a la pantalla.
- Un celular prueba que es conocido con su token anterior, no con un secreto nuevo.
- Los conocidos ni gastan el límite por conexión ni lo sufren: así un barrio con la misma dirección sigue entrando. Precisa RF-082.
- Un registro rechazado con 409 cuenta entre los 30 errores: limita averiguar qué números tienen cuenta.
- «Seguidos» (RF-080) olvida los errores de hace más de 24 horas.
- El quinto error todavía responde 401; el aviso sale en el siguiente.
- Cambiar el PIN quita la condición de conocido a los otros celulares: puede que uno sea robado.
- «Salir» pasa de la lista a Ajustes.
- Tras el ataque (A1): los aciertos también tienen tope, y cada conexión hace fila aparte. Quien ya sabe el PIN podría gastar ese tope, pero también podría cambiar el PIN: el remedio es la 021.
- Tras la verificación (V1): quien viene de la app de la 002 no tiene `pases`, así que tras «Salir» su primer ingreso cuenta como desconocido. Se acepta: solo hay instalaciones de prueba.
