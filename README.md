# Mi Bodega

Aplicación para bodegas del Perú: ventas, stock y fiados desde el celular. Esta versión solo muestra si el celular se conecta con el servidor.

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

Aparece un código QR. Escanéalo con Expo Go en el celular. Si todo va bien, la pantalla dice **Conectado**.

## Si algo no funciona

- **El cortafuegos bloquea el puerto 8080 u 8081.** Permite Node.js y Docker en el cortafuegos de Windows, o abre esos puertos.
- **Expo Go dice que el proyecto usa otra versión.** Instala la versión de Expo Go para SDK 58 desde expo.dev/go y vuelve a escanear.
- **El celular está en otra red.** Conecta el celular al mismo wifi que la computadora y vuelve a escanear.

## Cómo apagar todo

- En la terminal donde corre `npm run app`, presiona `Ctrl + C`.
- Para apagar el servidor y la base, corre: `docker compose -f infra/docker-compose.yml down`

Los comandos son iguales en PowerShell.
