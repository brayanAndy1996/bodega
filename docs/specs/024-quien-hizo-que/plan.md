# 024 · Plan

## Archivos (crear / modificar)

| Dónde | Qué |
| --- | --- |
| `api/crates/contratos/src/historial.rs` | nuevo: los tipos de `openapi.json` |
| `api/crates/datos/` | `migrations/0022_historial.sql`; `src/historial.rs`, nuevo; `src/bitacora.rs`: `anotar` escribe `version` |
| `api/crates/servidor/src/historial.rs` | nuevo: las cuatro rutas |
| `cliente/src/acceso.ts` | cuatro llamadas |
| `app/src/historial/` | nuevo: `textos.ts`, `porVer.ts`, `useHistorial.ts`, `FilaDeHecho.tsx`, `NotaPorVer.tsx`, `QuienVendio.tsx` |
| `app/src/app/` | `historial.tsx` y `de-tus-vendedores.tsx`, nuevas; `inicio`, `ajustes`, `ventas/[id]` |
| `app/src/ventas/marcadas.ts` | lo común sale a una pieza que usan las dos listas |

## Contratos

`contrato/openapi.json`. La base, probada en PostgreSQL 16 sobre la 0021 ✔:

```sql
ALTER TABLE bitacora ADD COLUMN version bigint;           -- vacía en lo de antes y en lo de la plataforma
GRANT INSERT (version) ON bitacora TO mb_tienda;
ALTER TABLE bodegas ADD COLUMN vistos_hasta bigint NOT NULL DEFAULT 0;
GRANT UPDATE (vistos_hasta) ON bodegas TO mb_tienda;
GRANT SELECT (bodega_id, id, dispositivo, modelo, creada_en) ON sesiones TO mb_tienda;
CREATE INDEX bitacora_en ON bitacora (bodega_id, en, id);
CREATE INDEX bitacora_bajas ON bitacora (bodega_id, version)
    WHERE accion = 'precio_cambiado' AND despues < antes;
CREATE INDEX anulaciones_version ON anulaciones (bodega_id, version);
CREATE INDEX movimientos_cuenta_pagos ON movimientos_cuenta (bodega_id, en, id)
    WHERE tipo IN ('pago', 'anulacion');
```

```rust
// datos · `Hecho` y `QuienVendio` llevan nombres: sin `Debug`
Lectura::historial(antes_de: Option<(i64, Uuid)>) -> Historial      // microsegundos
Lectura::por_ver(antes_de: Option<i64>) -> PorVer
Lectura::quien_vendio(venta: Uuid) -> Option<QuienVendio>
Escritura::ya_lo_vi(hasta: i64) -> i64                              // cuántos faltan
```

**La consulta**: cada una de las tres tablas da sus 21 más nuevas por su índice; se juntan, se cortan en 21 y **recién entonces** se buscan los nombres. Al revés, recorre todo.

**Ojo:**
- `now()` es la hora de empezar, no la de guardar: por eso `version` (ADR 0018).
- `insertar` la usan los dos roles, y `mb_plataforma` no puede escribir `version`: `anotar` lleva su propia orden.
- Los microsegundos vuelven a ser hora con `'epoch'::timestamptz + $1 * interval '1 microsecond'`, exacto ✔.
- El motivo y la forma salen de `movimientos_stock` por producto y `version`. Al recibir puede haber dos filas: vale la `llegada`.
- En una compra completada o anulada, `objeto` es la llegada: el producto se busca por ahí.
- Una `anulacion` de la cuenta puede ser de un fiado o de un redondeo: solo sale si devuelve un `pago`.

## Qué usa de la 022 y la 023

- `esDueno`, `SoloDueno`, `Dueno` y `escribir_como(quien, Puede::Dueno)`. «Ya lo vi» confirma con `confirmar_aunque_solo_ver`, como «Ya revisé».
- `usuarios.nombre` y `rol`, que `mb_tienda` ya lee, y `ventas.entrego_id`.

Está escrito sobre `31497bc`, con la 023 en verificación: K0 lo compara otra vez.

## Pantallas

Con ▫, también a 360 × 640. 17 imágenes, con las piezas de 34, 25b y 26:

- **53 Historial**, 4: un día con vendedores y «3 por ver» ▫; un dueño solo; sin internet.
- **54 De tus vendedores**, 5: tres nuevas y una vista ▫; todo visto; ninguna; sin internet con la lista a la vista.
- **02n Inicio**, 3: una baja con «Leche Gloria 400 g»; con «Ventas por revisar» a la vez ▫.
- **26g Venta**, 4: vendida por María ▫; anulada por ella; fiada y enviada por otra persona.
- **18i Ajustes** con «Historial», 1.

Sin dibujo, por ser solo un texto: lo demás.

## Decisiones y alternativas descartadas

- **ADR 0018**: el historial se arma de los libros al leerlo; lo visto se cuenta por `version`.
- **Dos pantallas**, como «Ventas» y «Ventas por revisar»: el dueño ya conoce el gesto.
- **Meter las anulaciones en «Ventas por revisar»**: una marca se fija al vender y no se cambia.
- **El nombre en la lista de «Ventas»**: esa ruta es de todos.
- **Filtrar por persona**: se agrega si hace falta.
- Sin dependencias nuevas.

## Listo para lo que sigue

- **026**: ocultar, mostrar y anonimizar son acciones nuevas: variante, fila en «Qué sale» y texto. Anonimizar cambia también lo viejo.
- **027**: el aviso de privacidad dice a los vendedores que lo que hacen queda anotado y lo ve el dueño.
- **Publicación**: la limpieza de lo de más de 2 años. El servidor se actualiza antes que la app; mientras el viejo siga encendido, una baja se guarda sin `version` y no avisa.

## Riesgos

- El vendedor que usa el celular del dueño queda como «Tú». Lo cuida la clave del celular.
- Crear un producto repetido y barato, o cambiar códigos, no avisa: se ve en «Historial».
- Dos vendedores con el mismo nombre no se distinguen aquí; en «Vendedores», sí, por su número.
- `marcadas.ts` tiene mucho cuidado con las carreras: se comparte sin tocar sus pruebas. Si no se puede, se copia y se anota.
- **Corte, si no cabe**: quién la hizo en «Venta» (CA-7 y CA-18) sale aparte.

## Checklist de la fábrica

- [x] ¿Acceso nuevo? CA-7 a CA-9. ¿Sin internet? Lo dice. ¿Dinero? Solo se muestra: CA-2.
- [x] ¿Espera algo de afuera? La base: CA-12. ¿Texto de una persona? Ninguno nuevo.
- [x] ¿Secretos? CA-10. ¿Enlace? CA-16.
- [x] ¿Qué crece? La bitácora: 18 MB por bodega en 2 años; páginas de 20.
- [x] ¿Versión anterior? CA-11 y CA-19. ¿Función con permisos propios? Ninguna.
- [x] ¿Dato que cambia mientras tanto? CA-4 y CA-5. ¿Dos programas? `valores.md`.
- [x] ¿Algo al lado de un nombre? Nada: monto y persona van debajo.
