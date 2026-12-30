# ADR 0015 · Código para crear un PIN, y entrar cerrando los demás

Estado: aceptado · 2026-12-29, en la revisión final de la spec 021. Precisa los ADR 0008 y 0009, y RF-003 y RF-106.

## Contexto

El ADR 0009 decía: el administrador pone un PIN temporal y eso cierra las sesiones. Con 6 cifras hay que bloquear el número tras pocos errores, y entonces un extraño que insiste impide usarlo a quien lo pidió. Además, si engañan al administrador, una bodega se queda sin entrar en plena venta.

Queda también el hueco del ADR 0008: un celular robado saca al dueño cada vez que entra.

## Opciones

- **Qué se entrega**: un PIN temporal de 6 cifras, un enlace, o un código largo aparte del PIN.
- **Cuándo cambia todo**: al crearlo, o al usarlo.
- **Cómo llega**: SMS o WhatsApp automático, que se pagan, o a mano por WhatsApp.
- **El celular robado**: que el dueño elija cuál cerrar, o entrar cerrando todos.

## Decisión

- **Un código de 12 cifras**, que solo sirve para crear un PIN nuevo. Vale 24 horas y una vez; la base guarda su huella, hecha con la clave del servidor. Los errores cuentan por conexión y nunca por número: nadie puede bloquear a otro.
- **Nada cambia hasta usarlo.** Ahí se cierran las sesiones, los tokens viejos dejan de entregar ventas y los topes de la persona vuelven a cero, en la misma transacción.
- **Lo envía el administrador a mano**, al WhatsApp registrado. El panel no arma ningún enlace con el código.
- **Entrar cerrando los demás** (`cerrar_los_demas`): el PIN se comprueba una vez, y cerrar y entrar pasan juntos, con el candado. Solo el dueño.
- **Liberar un número** desactiva a las personas de esa bodega y no borra nada. Solo si nunca tuvo un pago.

## Consecuencias

- No hay una sesión a medias que no pueda vender: sin PIN nuevo no hay sesión.
- Restablecer no saca a un ladrón hasta que el dueño usa el código.
- Quien tenga el celular desbloqueado, con su WhatsApp, puede pedir un código y quedarse con la cuenta. Es el límite de S9: el número es la prueba. El remedio es recuperar el chip y pedir otro.
- Quien tome el panel puede abrir hasta 20 bodegas al día, y queda anotado. Pedir otra vez el código de la app del administrador lo haría más difícil; se puede agregar.
- El enlace se descartó: queda en historiales, y otra app puede abrirlo.
- Perder la clave del servidor obliga a crear los códigos de nuevo, como todos los PIN.

## Lo que cambió al construirlo

- **Renovar la cuenta del administrador borra todos los códigos sin usar.** Sin eso, los que creó quien tomó el panel seguían abriendo bodegas por 24 horas. Se pierden también los buenos: hay que darlos de nuevo. Se prefirió a anotar quién creó cada uno, que casi nunca serviría.
- **La sesión del panel se mira dentro de la transacción**, después del candado de la bodega, y queda tomada hasta guardar. Quien renueva toma las sesiones y después los códigos, y nunca una bodega: así no se traban, y un código en camino o se borra o no se guarda.
- **Con la política por fila forzada**, el dueño de las tablas no borraba ningún código, sin avisar. Por eso `codigos_de_pin` tiene una segunda política, solo para que él los borre.
- **Liberar también tiene tope**: 20 números en 24 horas por administrador, en un contador aparte del de códigos. Sin él, quien tomara el panel dejaba afuera en minutos a todas las bodegas que nunca pagaron, y eso no se deshace desde ahí.
- **Liberar no protege la carrera por el número**: quien lo usaba puede registrarlo otra vez antes que su dueña. Se libera de nuevo; el README pide hacerlo con ella en el chat.

## El mismo código, para un vendedor (spec 023, ADR 0017)

- Lo crea su dueño, desde la app y con su PIN. El administrador sigue sin ver ni ayudar a un vendedor.
- Son 20 por bodega en 24 horas, aparte de los del administrador.
- **Se comparte la tabla**: renovar la cuenta del administrador borra también los de los vendedores. Nadie pierde su acceso ni su PIN, y el dueño da otro.
- **La app sí arma el enlace con el código**, a diferencia del panel: `whatsapp://send`, que abre la app y no pasa por el navegador. Con `wa.me`, sin WhatsApp, quedaría en su historial.
