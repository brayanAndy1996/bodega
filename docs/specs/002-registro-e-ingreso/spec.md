# 002 · Registro e ingreso

Nivel: A · Estado: aprobada por el orquestador 2026-12-22 · Requerimientos: RF-001, RF-002, RF-083, RNF-05, RNF-07 («el PIN nunca se guarda legible»), RNF-09

## Objetivo

Una bodega se registra sola desde el celular, entra con celular y PIN y ve un producto que viene del servidor. Ninguna bodega ve datos de otra.

## Alcance

- Servidor: registro, ingreso, salida y lista de productos, según los ADR 0002, 0007 y 0008.
- App: `01b-bienvenida`, `19-registro`, `20-ingreso` y una lista sencilla con la tarjeta de `09-productos`.
- CI: prueba de aislamiento sobre todas las rutas y mutantes.

La lista lleva el título «Productos», el nombre de la bodega debajo, el botón «Salir» y una tarjeta por producto: imagen `canasta`, nombre, «Por unidad» o «Por kilo» y precio. Sin buscador, filtros ni barra inferior.

## Fuera de alcance

- Bloqueos por PIN errado, cambio de PIN y registro de acciones: 003. Crear productos: 004.
- Tope de celulares: 013. Vencimiento de la prueba: 014; aquí solo se guarda la fecha.
- Aviso de privacidad: 027. PIN olvidado: 021; aquí solo el texto.

## Nivel de riesgo

1. Dinero: no.
2. Datos de otra bodega: sí, crea sesiones y aislamiento.
3. Nadie lo notaría: sí.
4. Combinaciones: sí, registros y celulares a la vez.

## Criterios de aceptación

Mensajes, listas y formatos exactos: `contrato/valores.md`. Rutas y tipos: `contrato/openapi.json`.

**Registro**

- CA-1: Con nombre «  Bodega   inventada  », celular «+51 900 480 317» y PIN 480216, el registro da 201 con un token y el nombre «Bodega inventada»; queda una bodega en plan `negocio`, su dueño con `900480317` y la prueba hasta las 00:00 de Lima de la fecha de registro más 16 días.
- CA-2: Todos los ejemplos de celular, nombre y PIN de `valores.md` dan el resultado escrito, y se rechazan exactamente 2199 PIN con el celular 900480317.
- CA-3: Repetir el pedido de CA-1, una vez u ocho a la vez, deja una sola bodega con los datos de la primera. Ocho a la vez dan un 201 y siete 200; todos los tokens sirven.
- CA-4: Da 409, sin guardar ni cambiar nada: la misma bodega con otro PIN; la misma bodega con otro celular; otra bodega con el mismo celular. Ocho bodegas a la vez con un mismo celular dan un 201 y siete 409.

**Ingreso y sesión**

- CA-5: Con el PIN correcto da 201 y no cierra otras sesiones. Un PIN errado y un celular sin cuenta dan el mismo estado y el mismo cuerpo, byte por byte; en 20 intentos de cada uno, ninguna mediana de tiempo pasa del doble de la otra.
- CA-6: Dan 401 `sesion_cerrada`: sin token, token alterado, sesión cerrada con «Salir», persona inactiva y 90 días sin uso. Con 89 días sin uso funciona y se renueva; si se usó hace menos de un día, no se escribe nada.
- CA-7: Dos personas con el mismo PIN tienen hashes distintos, con los parámetros de `valores.md`. Con otra clave del servidor, el PIN correcto da 401. Ni el PIN ni el token aparecen en ninguna columna.

**Aislamiento**

- CA-8: Una prueba lee `cliente/openapi.json` y recorre todas las rutas. Sin token, toda ruta que no sea `salud`, `registrar_bodega` o `ingresar` da 401. Con la sesión de A, un identificador de B en la dirección o el cuerpo nunca da 2xx (salvo `dispositivo`, que no da acceso a nada), ninguna respuesta trae datos de B y sus filas no cambian. Una ruta nueva sin su caso hace fallar la prueba.
- CA-9: `mb_tienda` con A fijada no lee ni agrega productos de B, y no puede leer `usuarios` ni `sesiones`. `mb_plataforma` no puede leer `productos`. En toda tabla de tienda, salvo `bodegas`, la clave y las referencias incluyen `bodega_id`; si no, falla una prueba.

**Fallas**

- CA-10: Un cuerpo mal hecho, de más de 16 KiB o con un identificador inválido da 400 sin repetir lo enviado. Con la base caída, o congelada a mitad de una consulta, da 503 en 3 segundos o menos. Un pedido que no termina de llegar en 10 segundos se corta, sea en la cabecera o en el cuerpo, igual que una conexión que se abre y no envía nada, y el servidor se apaga en 10 segundos o menos aunque queden pedidos a medias. El texto que va al registro no contiene el celular, ni cuando la base rechaza un celular repetido.
- CA-11: Sin `CLAVE_PIN_ARCHIVO`, o con una clave de menos de 32 caracteres, el servidor no arranca y dice por qué, sin mostrarla.

**App**

- CA-12: Con `DATOS_DE_EJEMPLO=si`, al registrarse la lista muestra solo «Leche de ejemplo», «Por unidad», «S/ 4.50», también tras repetir el registro. Sin esa variable: «Todavía no tienes productos.»
- CA-13: Al cerrar y abrir la app se entra directo a la lista. «Salir» lleva a la bienvenida; sin conexión avisa y no sale. Un 401 `sesion_cerrada` lleva al ingreso con su mensaje.
- CA-14: Con los PIN distintos no se envía nada. Tocar dos veces «Crear mi bodega» envía un pedido. Sin conexión se conserva lo escrito y reintentar usa el mismo identificador de bodega; si cambió algún dato, uno nuevo.
- CA-15: Lo que se toca mide 48 puntos o más, la letra 14 o más y cada campo y botón tiene nombre para el lector de pantalla. Las pantallas coinciden con las de `docs/diseno/`.

**CI**

- CA-16: Los mutantes de lo cambiado en `api/` mueren en 80 % o más; por debajo, el CI falla.

## Casos de oro y preguntas abiertas

Ninguno.

## Decisiones del equipo (2026-12-22, reversibles)

- Repetir un registro con los mismos datos abre otra sesión: quien perdió la respuesta por mala señal entra igual.
- La sesión dura 90 días sin uso. Con uso diario no se reescribe el PIN.
- Se agrega «Salir»: sin él no se puede probar el ingreso.
- Se rechazan además 8 patrones de teclado que RF-083 no nombra.
- El registro sí dice que un celular ya tiene cuenta. Ocultarlo confundiría al bodeguero; la 003 limita los intentos.
- La app solo revisa que los PIN coincidan y los campos estén completos; lo demás, el servidor.
- Repetir un registro con la misma bodega, celular y PIN, pero otro nombre, da 200 y conserva el primer nombre (CA-3).
- La clave del servidor se mide en bytes, sin contar el salto de línea final: 32 como mínimo (CA-11).
- Una persona inactiva que repite su registro recibe 409: ya no tiene cuenta activa (paso 3 del plan).
- En el nombre, un tabulador o un salto de línea cuenta como espacio: se junta con los demás en uno solo.
- Un cuerpo sin `Content-Type: application/json` da 400. Un PIN fácil al ingresar da 401, no 422. Repetir un registro que quedó sin producto de ejemplo lo agrega.
- La letra mínima de 14 vale también para la tarjeta de productos, que en el diseño tenía 13. «Salir» avisa y no sale con cualquier falla del servidor, no solo sin conexión.
- Tras el ataque (A1): límites de tiempo para pedidos a medias y consultas congeladas; se rechazan los nombres con caracteres invisibles o que cambian la dirección del texto.
