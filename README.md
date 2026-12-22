# Mi Bodega

Aplicación para bodegas del Perú: ventas, stock y fiados desde el celular. Esta versión deja registrar una bodega y ver sus productos de ejemplo.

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
5. La lista muestra «Leche de ejemplo».

Si el celular ya tiene una cuenta, toca **Ya tengo cuenta** y entra con tu PIN.

## Para empezar de cero

Corre `docker compose -f infra/docker-compose.yml down -v`. Borra todo: la base, las bodegas de prueba y la clave de los PIN. Después vuelve a correr el paso 1 de arriba.

## Si algo no funciona

- **El cortafuegos bloquea el puerto 8080 u 8081.** Permite Node.js y Docker en el cortafuegos de Windows, o abre esos puertos.
- **Expo Go dice que el proyecto usa otra versión.** Instala la versión de Expo Go para SDK 58 desde expo.dev/go y vuelve a escanear.
- **El celular está en otra red.** Conecta el celular al mismo wifi que la computadora y vuelve a escanear.

## Cómo apagar todo

- En la terminal donde corre `npm run app`, presiona `Ctrl + C`.
- Para apagar el servidor y la base, corre: `docker compose -f infra/docker-compose.yml down`

Los comandos son iguales en PowerShell.
