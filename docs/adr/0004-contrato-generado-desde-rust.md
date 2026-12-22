# ADR 0004 · Contrato: tipos en Rust → OpenAPI → cliente TypeScript

Estado: propuesto (Puerta 2) · 2026-12-22

## Contexto

Backend y frontend trabajan en paralelo. El frontend no debe inventar rutas ni campos.

## Opciones

1. **Tipos en Rust como fuente**, OpenAPI generado y cliente TypeScript generado.
2. Escribir `openapi.yaml` a mano y generar ambos lados.
3. Tipos escritos a mano en los dos lados.

## Decisión

Opción 1.

- Los tipos viven en `contratos` con `serde` y `utoipa::ToSchema`. Cada ruta lleva `#[utoipa::path]`.
- `servidor openapi` escribe `api/openapi.json`, que se guarda en el repositorio.
- `openapi-typescript` genera los tipos en el paquete `cliente/`, que usan la app y el panel con `openapi-fetch`.
- El CI regenera ambos archivos y falla si difieren de los guardados.
- Las rutas llevan versión: `/v1/…`.
- Todo lo que se crea desde el celular usa `PUT` con un identificador creado en el celular: repetir el pedido no duplica.

## Consecuencias

- Comprobado: axum 0.8.9, sqlx 0.9.1 y utoipa 6.0.0 compilan juntos; el OpenAPI 3.1 que sale lo convierte openapi-typescript 7.13.0, incluidas las uniones por tipo de línea.
- `Dinero` llega a TypeScript como `number`. La app lo envuelve en un tipo marcado `Centimos`.
- Hueco conocido: utoipa no verifica que el tipo declarado en `responses` sea el que devuelve la función. Lo cubren las pruebas de la API, que leen cada respuesta con el tipo de `contratos`.
- `openapi.json` permite pruebas genéricas: recorrer todas las rutas con identificadores de otra bodega, y revisar que ninguna ruta fuera de `/dueno/` alcance el tipo `Costo`. El segundo script ya se probó.
- `contratos` lo edita solo el arquitecto.
