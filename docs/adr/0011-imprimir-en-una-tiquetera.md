# ADR 0011 · Imprimir en una tiquetera

Estado: aceptado · 2026-12-23, al cerrar la spec 028. Todavía no se probó con una tiquetera real: puede cambiar sus valores (el reposo, `1C 2E`, el corte), no la decisión.

## Contexto

El usuario pidió imprimir las ventas (RF-114 a RF-118). Lo común en una bodega es una impresora de rollo de 58 u 80 mm con Bluetooth, que entiende órdenes ESC/POS. Expo no trae acceso a Bluetooth, y Expo Go solo abre lo que Expo trae.

## Opciones

1. **Módulo propio y mínimo** para Android, dentro de la app: lista lo ya unido al Bluetooth y envía bytes.
2. **Un paquete de terceros**. Revisados en npm: `react-native-thermal-printer-driver` está en 0.1.1, `rn-bluetooth-classic-printer` en 0.2.1 y `react-native-bluetooth-classic` publica una versión de prueba. Ninguno se compiló con SDK 58.
3. **Otra app que imprime**, llamada desde la nuestra. Conserva Expo Go, pero el bodeguero instala y configura dos apps.
4. **El diálogo de impresión de Android** (`expo-print`). Pide elegir impresora y papel en cada venta, y la mayoría de estas impresoras no aparece ahí ◐.

## Decisión

Opción 1. Un módulo local de Expo compila con SDK 58 ✔, también en GitHub.

- El papel se arma en TypeScript, en una función pura: venta y ancho → renglones → bytes. Se prueba sin impresora, con un simulador que solo admite nuestras órdenes.
- El módulo nativo solo dice si hay Bluetooth, lista y envía. Enviar conecta, escribe y cierra en una sola llamada, con plazos. Sin lógica. Pase lo que pase suelta la tiquetera, también si la app se recarga a la mitad.
- Se unen en el Bluetooth del celular, no en la app. Así basta el permiso de Bluetooth y no se pide la ubicación.
- La tiquetera elegida se guarda en el celular, no en el servidor, y no se borra al salir de la cuenta.
- Las letras se eligen mirando un papel de prueba: PC850, Windows 1252 o sin tildes.
- Si el módulo no está (Expo Go), lo demás funciona igual y «Tiquetera» dice que hace falta la app instalada.
- **La app instalada es una de desarrollo** (`expo-dev-client`), que el CI compila y deja para descargar. Abre lo que sirve la computadora, como Expo Go: por eso no lleva la dirección del servidor ni hay que instalarla en cada cambio.

## Consecuencias

- Es el primer código Kotlin del repositorio. Debe ser chico y revisarse entero: ninguna máquina lo prueba, solo comprueba que compila.
- Probar la impresión exige instalar un archivo en el celular. No se puede con Expo Go, que sigue sirviendo para lo demás.
- El archivo se firma con la clave de pruebas pública de la plantilla de Expo. La app publicada tendrá otra, fuera del repositorio.
- Desde 2027 Google pedirá, en todos los países, que quien hace una app esté registrado para instalarla fuera de su tienda.
- Saber que los bytes salieron no es saber que se imprimió: sin papel, muchas no avisan ◐. Por eso siempre se puede imprimir otra vez, y nunca se reintenta solo.
- Quedan fuera por ahora: USB, wifi, cable de red, Bluetooth de bajo consumo e iPhone.
