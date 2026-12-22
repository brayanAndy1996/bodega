# Mi Bodega

Aplicación para bodegas del Perú: ventas, stock y fiados desde el celular. Esta versión deja registrar una bodega y crear sus productos.

## Lo que necesitas

- Docker, abierto en la computadora.
- Node.js 22.13 o más nuevo.
- Expo Go en el celular.
- El celular y la computadora en el mismo wifi.

## Cómo empezar

Abre una terminal en la carpeta del proyecto y corre, una por una:

1. `docker compose -f infra/docker-compose.yml up -d --build`
2. `npm install`
3. `npm run app`

Aparece un código QR. Escanéalo con Expo Go en el celular. Al abrir la app se ve la bienvenida.

## Cómo registrar una bodega de prueba

Usa datos inventados. No escribas datos de una bodega real.

1. Toca **Empezar**.
2. Escribe un nombre inventado, como «Bodega de prueba».
3. Escribe un celular inventado y un PIN de 6 números que no sea fácil, por ejemplo que no sea 123456.
4. Escribe el PIN otra vez y toca **Crear mi bodega**.

Si el celular ya tiene una cuenta, toca **Ya tengo cuenta** y entra con tu PIN.

## Cómo crear un producto escaneando su código

La primera vez, el celular pregunta si la app puede usar la cámara. Toca **Mientras la app está en uso** o **Permitir**. Si dijiste que no, toca **Permitir cámara** en la app.

1. Toca **Escanear** en la barra de abajo.
2. Apunta la cámara al código de barras del producto. Espera a que la app lo lea.
3. Si la app dice «No está en tus productos», toca **Crear producto**.
4. Escribe el nombre. Toca **Por unidad** o **Por kilo**. Escribe el precio de venta.
5. Toca **Guardar producto**.

## Si el producto no tiene código

1. Toca **Productos** en la barra de abajo y luego el **+**.
2. Deja vacío **Código de barras**. La app crea uno.
3. Escribe el nombre y el precio.
4. Toca **Guardar producto**.

## Cómo salir

1. Toca **Ajustes** en la barra de abajo.
2. Toca **Salir**.

## Cómo cambiar el PIN

1. Toca **Ajustes** en la barra de abajo y luego **Cambiar mi PIN**.
2. Escribe tu PIN de ahora.
3. Escribe el PIN nuevo dos veces.
4. Toca **Cambiar mi PIN**. Si sale «Listo. Tu PIN cambió.», el PIN nuevo ya sirve.

Tus otros celulares tendrán que entrar con el PIN nuevo.

## Si te equivocas con el PIN

- Si escribes mal el PIN 5 veces, la app pide esperar 15 minutos.
- Si llegas a 10 errores en 24 horas con el mismo número, hay que esperar 24 horas.
- La app dice cuánto falta. Espera ese tiempo y vuelve a probar.

## Para empezar de cero

Corre `docker compose -f infra/docker-compose.yml down -v`. Borra todo: la base, las bodegas de prueba y la clave de los PIN. Después vuelve a correr el paso 1 de arriba.

Para no esperar en las pruebas, empieza de cero: así se quitan los bloqueos.

## Si algo no funciona

- **El cortafuegos bloquea el puerto 8080 u 8081.** Permite Node.js y Docker en el cortafuegos de Windows, o abre esos puertos.
- **Expo Go dice que el proyecto usa otra versión.** Instala la versión de Expo Go para SDK 58 desde expo.dev/go y vuelve a escanear.
- **El celular está en otra red.** Conecta el celular al mismo wifi que la computadora y vuelve a escanear.

## Cómo apagar todo

- En la terminal donde corre `npm run app`, presiona `Ctrl + C`.
- Para apagar el servidor y la base, corre: `docker compose -f infra/docker-compose.yml down`

Los comandos son iguales en PowerShell.
