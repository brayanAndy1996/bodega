# 021 · PIN olvidado

Nivel: A · Estado: aprobada · Requerimientos: RF-003, RF-072, RF-073, RF-106, RF-081, RF-085, RF-105; S9; ADR 0002, 0007, 0008, 0014 y 0015

## Objetivo

Que quien olvidó su PIN vuelva a entrar, que un número ajeno quede libre y que nadie deje fuera al dueño.

## Alcance

- Panel: «Olvidó su PIN», que crea un código, y «Liberar número».
- App: «Olvidé mi PIN» y «Crear mi PIN nuevo», sin cuenta abierta. En «Ingreso», cerrar los otros celulares al entrar.
- Cierra el hallazgo medio de la 013.

## Fuera de alcance

- PIN de un vendedor: 023 (RF-100). Borrar la bodega liberada: 027.
- Enviar mensajes solo: cuesta dinero. Los envía el administrador.

## Nivel de riesgo

1. Dinero, stock o deuda: no.
2. Datos ajenos: sí, un código abre una bodega.
3. Nadie lo notaría: sí.
4. Combinaciones: sí, varios celulares y el panel a la vez.

## Criterios de aceptación

Reglas, topes y textos exactos: `contrato/valores.md`.

**El código**

- CA-1 (RF-072): Crearlo da 201 con 12 números y no cambia nada más: PIN, sesiones y topes siguen. Sin dueño: 409.
- CA-2 (RF-106): Usarlo da 201. Entra el PIN nuevo y no el de antes. Las demás sesiones de esa persona dan 401 con su mensaje, y sus tokens ya no entregan ventas.
- CA-3: Sirve a las 23:59:59 y no a las 24:00:00. Veinte usos a la vez: un 201 y 19 veces 401. Crear otro anula el anterior; cambiar el PIN, no.
- CA-4: Sin cuenta, sin código, errado, vencido o usado: el mismo 401, letra por letra.
- CA-5: Con el número bloqueado, los 30 ingresos gastados y 1 000 códigos errados desde 100 conexiones, el dueño usa el suyo a la primera desde otra. Desde una conexión, el error 31 da 429.
- CA-6: Un celular cerrado por el código conserva sus 6 ventas por enviar: con el PIN nuevo entran una vez cada una.
- CA-7: Con cinco celulares de otros abiertos en Negocio, entra igual. En Básico queda solo el suyo.

**Entrar cerrando los demás**

- CA-8: Un celular robado, abierto con la cuenta del dueño, cierra sin parar a los demás, de a tres pedidos. El dueño entra una vez con `cerrar_los_demas`, sigue adentro y cambia su PIN. Cien rondas.
- CA-9: Cierra los de toda la bodega y dice cuántos. Con PIN errado, o si entra un vendedor, ninguno. Con la bodega llena no hay 409. Sin el campo, todo sigue como en la 013.

**Liberar**

- CA-10 (RF-073): Quien estaba recibe 401 con su mensaje y no vuelve a entrar. La dueña del número se registra y empieza vacía. Lo que él tenía por enviar entra en la bodega de antes. Repetirlo: 200, sin otra fila.
- CA-11: Con algún pago anotado, aunque esté deshecho: 409. Cien rondas de liberar contra activar: nunca queda liberada y pagada.

**Seguridad y límites**

- CA-12 (RF-105): Crear y liberar dejan su fila en `bitacora_admin`. El código 21 en 24 horas: 429.
- CA-13: Las rutas del panel cumplen CA-6 de la 020. `mb_tienda` no lee ni cambia códigos.
- CA-14: Ni código, PIN, token, celular ni contacto aparecen en registros, errores o bitácoras; el código tampoco en la base.
- CA-15: `CONTACTO_WHATSAPP` vacío: la ayuda va sin número. Mal escrito: el servidor no arranca y no lo muestra.
- CA-16: Migrar una base de la 020 no cambia ninguna fila. Con 11 000 sesiones, usar un código y entrar cerrando toman 0.5 segundos o menos.

**Pantallas**

- CA-17: «En la app» y «En el panel», fila por fila, en los tamaños de `plan.md`.
- CA-18: Pegar el mensaje entero deja los 12 números. Ir a WhatsApp y volver borra solo los PIN. Sin respuesta, la app lo dice.
- CA-19: La opción de cerrar sale solo a quien sacó el servidor, apagada. Ningún enlace la enciende ni pone un código.
- CA-20: El código se va de la página al salir, al recargar y a los 30 minutos. No está en la dirección, el historial ni lo guardado.
- CA-21: «Crear código» y «Sí, liberar» se encienden solo tras marcar lo comprobado.

## Ataques que cubre

De `ATAQUES.md`: Rosa reclama su número; «cambié de número»; PIN temporal dos veces; celular robado que cierra sin parar; restablecer desde el panel.

Agrega: adivinar un código desde muchas conexiones; impedir que el dueño use el suyo; usar uno mientras se libera; crear sin parar con el panel robado; un vendedor que manda `cerrar_los_demas`; un enlace a «Crear mi PIN nuevo».

## Casos de oro y preguntas para el usuario

Ningún CO aplica. Ninguna pregunta bloquea; tras la raya, lo que vale mientras tanto.

1. ¿Qué WhatsApp sale en la app? Lo verá cualquiera: conviene uno de trabajo. — Ninguno.
2. ¿Y quien perdió su número para siempre? — No recupera la cuenta (S9).
3. ¿Y una bodega ya pagada con un número ajeno? — No se libera.
4. ¿Y quien no usa WhatsApp? Podrías llamarlo a ese número y dictarle el código. — Solo WhatsApp.

## Decisiones del equipo (2026-12-28, reversibles)

- **Un código de 12 números, no un PIN temporal** (precisa RF-003): no se adivina, y no hay que bloquear a nadie.
- **Nada cambia hasta usarlo** (precisa RF-106): si engañan al administrador, la bodega sigue vendiendo.
- **Liberar no borra nada**, y no se deshace.
