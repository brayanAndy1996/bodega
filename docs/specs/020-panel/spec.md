# 020 · Panel: activar bodegas

Nivel: A · Estado: aprobada · Requerimientos: RF-070, RF-071, RF-104, RF-105, RF-102 (los celulares), RNF-05, RNF-11, S1, S9, S10; HU-11; ADR 0002, 0007, 0009 y 0014

## Objetivo

Que el administrador encuentre una bodega y la active cuando le paga, sin ver su negocio.

## Alcance

- Una orden en el servidor que crea o renueva al administrador.
- Servidor: `/v1/panel/`, con sesión propia y su bitácora.
- Panel: «Ingreso», «Bodegas», «Bodega» y «Activar», nuevas.

## Fuera de alcance

- Cobrar: solo se anota (HU-11).
- PIN olvidado y número ajeno: 021. Que «Solo ver» frene la app: 022. Desactivar vendedores al bajar de plan: 023. Borrar bodegas: 027.
- Quitar administradores, ver la bitácora, avisar a quien vence. Ponerlo en internet: publicación.

## Nivel de riesgo

1. Dinero, stock o deuda: no; el pago solo se anota.
2. Datos ajenos: sí, un acceso nuevo a todas.
3. Nadie lo notaría: sí, quien entra no se ve.
4. Combinaciones: sí, dos pestañas a la vez.

## Criterios de aceptación

Reglas, topes y textos exactos: `contrato/valores.md`.

**Entrar**

- CA-1 (RF-104): La orden crea al administrador solo tras un código correcto; corrida otra vez, lo de antes deja de servir. Con 3 códigos malos, o cortada, la base no cambia.
- CA-2 (RF-104): Con los tres datos bien: 201. Con cualquiera errado: el mismo 401. Sin código: 400.
- CA-3: Un código usado, o dos ingresos a la vez con el mismo: entra uno solo.
- CA-4: «Entrar», tope por tope. Veinte códigos a la vez con la contraseña correcta: se miran 5. Tras 1 000 contraseñas erradas desde 100 conexiones, el administrador entra desde la suya.
- CA-5: 30 minutos sin pedir nada, u 8 horas: 401. «Salir» cierra solo la suya. Una cerrada mientras esperaba no cambia nada.
- CA-6 (RNF-05): En cada ruta del panel, el token de un dueño, de un vendedor, uno cerrado o ninguno: 401. El del panel, en las demás rutas que piden sesión: 401.

**Ver**

- CA-7 (RF-070): La lista trae plan, estado y último día. Las respuestas llevan solo los campos del contrato: una lista cerrada.
- CA-8: Con el rol del panel, la base niega leer ventas, clientes, cuentas, productos, costos, compras, gastos y bitácoras, y escribir `plan` o `pago_hasta` sin pasar por el libro.
- CA-9: «Buscar», fila por fila. Con 120 bodegas, tres páginas traen cada una una vez, aunque en medio se registre otra.
- CA-10: «Estado», fila por fila, a las 23:59:59 y a las 00:00:00 de Lima.

**Activar**

- CA-11 (RF-071): «Fechas al activar», F1 a F12.
- CA-12: «Activar y deshacer», fila por fila. Tras cien rondas a la vez, `plan` y `pago_hasta` son los de la última fila sin deshacer.
- CA-13 (RF-102): Al quedar en Básico con 3 celulares abiertos queda solo el último que usó el dueño, también si otro entra a la vez. Lo ya vendido en los demás entra sin marca, y la app dice por qué se cerró.
- CA-14 (RF-105): Cada acción deja una fila; repetir no deja otra. Nadie la cambia, y se borra solo con más de 2 años.
- CA-15: Con 200 búsquedas y 200 activaciones a la vez, y 200 ingresos errados desde una conexión, otra bodega entra desde su celular y vende, en menos de 1 segundo cada cosa; la activada también.
- CA-16: Ningún error ni registro lleva contraseña, código, token, nombre, celular ni lo buscado.
- CA-17: Migrar una base de la 019 no cambia ninguna fila.

**Panel**

- CA-18: «Pantallas y textos», fila por fila, a 360 × 640 y a 1280 × 800.
- CA-19: Un nombre como `<img src=x onerror=alert(1)>` se lee tal cual. ESLint rechaza meter HTML y guardar en el navegador.
- CA-20: Recargar, «Salir», un 401 y 30 minutos quietos llevan a «Ingreso». Ni «Atrás» ni una respuesta tardía muestran una bodega.
- CA-21: Sin respuesta al activar, «Probar de nuevo» deja un solo pago.
- CA-22: Con «Cabeceras del panel», funciona entero y no abre dentro de otra página.

Siguen los límites anteriores.

## Ataques que cubre

De `ATAQUES.md`, «Panel del administrador»: las dos primeras filas.

Agrega: adivinar la contraseña desde una o cien conexiones; forzar el código con ella robada; repetir un código; dejar fuera al administrador; usar el panel desde otra página; un nombre que intenta ejecutarse; buscar con `%` y comillas; un dueño que se activa solo; activar dos veces; bajar de plan mientras entra un celular; frenar ventas.

## Casos de oro y preguntas abiertas

Ningún CO aplica: las fechas van en «Fechas al activar», F1 a F12. Ninguna pregunta bloquea.

## Por revisar por el usuario

1. Quien paga en la gracia paga desde el vencimiento; quien paga antes no pierde días.
2. El plan nuevo vale enseguida, sin calcular diferencias.
3. Se puede anotar S/ 0.00. El precio de cada plan no está decidido: se escribe.
4. La contraseña la crea el servidor, y al recargar se entra otra vez.
5. Hasta la 022, una bodega en «Solo ver» sigue vendiendo.
6. Los dibujos nuevos.

## Decisiones del equipo (2026-12-27, reversibles)

- **Corregir es deshacer y activar de nuevo.**
- **Una sola columna**: después sirve en el celular, donde llega el Yape.
- **No se anota el número de operación.**
