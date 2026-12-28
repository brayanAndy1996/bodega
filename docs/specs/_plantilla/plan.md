# NNN · Plan

<!-- Máximo 900 palabras. Se omite en nivel D. -->

## Archivos (crear / modificar)

## Contratos (tipos, endpoints, tablas)

## Decisiones y alternativas descartadas

## Riesgos

## Checklist de la fábrica

- [ ] ¿Crea un acceso nuevo a datos de bodegas? → nivel A y su prueba de aislamiento
- [ ] ¿Funciona sin internet, o dice claramente que necesita conexión?
- [ ] ¿Toca dinero o cálculos legales? → tipo correcto y casos de oro
- [ ] ¿Espera algo de afuera (pedido, base, servicio)? → límite de tiempo y su prueba
- [ ] ¿Guarda un texto que escribe una persona? → largo máximo y sin caracteres invisibles
- [ ] ¿Se revisa un archivo o un dato antes de dárselo a otro programa? → el tope se mira también en lo que ese programa entendió: dos lecturas pueden no coincidir
- [ ] ¿Toca secretos? → nunca en registros ni respuestas
- [ ] ¿Se abre desde un enlace o recibe datos en la dirección? → nada de eso se muestra ni se ejecuta
- [ ] ¿Qué crece con cada pedido (filas, memoria), también cuando sale bien? → tope y su prueba
- [ ] ¿Cambia lo que el celular guarda o espera del servidor? → qué pasa con quien viene de la versión anterior
- [ ] ¿Una función de la base corre con permisos propios (`SECURITY DEFINER`)? → nadie puede ejecutarla ni engancharla a otra tabla
- [ ] ¿Alguien escribe un dato mirando otro que puede cambiar mientras tanto? → el pedido dice cuál veía
- [ ] ¿Una fila pone algo al lado de un nombre? → se mira a 360 con «Mantequilla» y el texto más largo del otro lado: ninguna palabra se parte
