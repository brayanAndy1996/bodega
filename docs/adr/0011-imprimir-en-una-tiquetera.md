# ADR 0011 · Imprimir en una tiquetera

Estado: propuesto · 2026-12-22. Lo confirma la spec 028 con una tiquetera real.

## Contexto

El usuario pidió imprimir las ventas (RF-114 a RF-118). Lo común en una bodega es una impresora de rollo de 58 u 80 mm con Bluetooth, que entiende órdenes ESC/POS. Expo no trae acceso a Bluetooth, y Expo Go solo abre lo que Expo trae.

## Opciones

1. **Módulo propio y mínimo** para Android, dentro de la app: lista lo ya unido al Bluetooth y envía bytes.
2. **Un paquete de terceros**. Revisados en npm: `react-native-thermal-printer-driver` está en 0.1.1, `rn-bluetooth-classic-printer` en 0.2.1 y `react-native-bluetooth-classic` publica una versión de prueba. Ninguno se compiló con SDK 58.
3. **Otra app que imprime**, llamada desde la nuestra. Conserva Expo Go, pero el bodeguero instala y configura dos apps.
4. **El diálogo de impresión de Android** (`expo-print`). Pide elegir impresora y papel en cada venta, y la mayoría de estas impresoras no aparece ahí ◐.

## Decisión

Opción 1.

- El papel se arma en TypeScript, en una función pura: venta y ancho → renglones → bytes. Se prueba sin impresora.
- El módulo nativo solo lista, conecta, envía y cierra. Sin lógica.
- Se unen en el Bluetooth del celular, no en la app. Así basta el permiso de Bluetooth y no se pide la ubicación.
- La tiquetera elegida se guarda en el celular, no en el servidor.
- Si el módulo no está (Expo Go), lo demás funciona igual y «Tiquetera» dice que hace falta la app instalada.

## Consecuencias

- Es el primer código Kotlin del repositorio. Debe ser chico y revisarse entero.
- Probar la impresión exige instalar un archivo en el celular. No se puede con Expo Go.
- Saber que los bytes salieron no es saber que se imprimió: sin papel, muchas no avisan ◐. Por eso siempre se puede imprimir otra vez.
- Tildes y «ñ» dependen de la tabla de letras de cada modelo ◐. La prueba de impresión las incluye.
- Quedan fuera por ahora: USB, wifi, cable de red e iPhone.
