# Hallazgos

Severidad: baja, media o alta. Uno medio o alto no se cierra sin su commit de ajuste en la fábrica, o «ninguno» con la razón.

| Spec | Hallazgo | Severidad | Causa raíz | Estación | Cambio en la fábrica (commit) |
| --- | --- | --- | --- | --- | --- |
| 001 | Pruebas y código en un mismo commit (a6ceda3), subido sin esperar el control que lo detectó | media | Regla no aplicada | orquestador | `infra/ci/subir.sh`: no sube si el control falla |
| 001 | El hook dejaba pasar `if …; then rm …; fi` sobre una prueba | media | Falta en el plan | arquitecto | Casos 31 a 34 del anexo D y `reglas.mjs` |
| 001 | `Costo` no tenía prueba: `dominio` en 83 % de cobertura | baja | Prueba débil | tester | Ninguno: el umbral del CI lo atrapó |
| 001 | El paso del 503 fallaba aunque el servidor respondía bien | baja | Error del modelo | devops | Ninguno: error puntual en un script |
| 001 | Con monto 0, `por_monto` da «sin resultado» en Rust y 1 g en TypeScript | baja | Falta en el plan | arquitecto | Pendiente: la spec de vender agrega datos inválidos a los vectores |
| 001 | `npm audit` marca 16 avisos en herramientas de compilación de Expo; no viajan en la app | baja | Dependencia externa | devops | Pendiente: revisar con cada versión de Expo |
| 001 | Sobreviven 3 mutantes en `por_peso`: ninguna prueba usa 0 gramos ni precio negativo o 0 | baja | Prueba débil | tester | Pendiente: la 008 agrega esos casos a los vectores. `infra/ci/mutantes.sh` ya lo mide en cada cambio |
