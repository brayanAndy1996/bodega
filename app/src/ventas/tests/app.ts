// Las ventas junto con el catálogo que ven las pantallas (spec 006, CA-25 y CA-27; spec 008, CA-23). No es una
// prueba. Usa los mismos módulos que la app dibujada: aquí la app se cierra con `cerrarApp`.
import type { Producto, SesionAbierta } from '@mi-bodega/cliente';
import { renderRouter } from 'expo-router/testing-library';

import { almacen } from '../../acceso/tests/apoyo';
import { gramosDeMonto } from '../../acceso/tests/ventas';
import { suscribirCatalogo, verCatalogo } from '../../productos/catalogo';
import { correr, SESION } from '../../productos/tests/catalogo';
import { useCatalogo } from '../../productos/useCatalogo';
import { laVenta, type LineaSuelta, sueltas, type Ventas } from './ventas';

let vistos: Producto[][] = [];
/** Lo que decía el servidor y lo que faltaba enviar, cada vez que algo cambió. */
let instantes: { catalogo: Producto[]; porEnviar: ReturnType<Ventas['verVentas']>['porEnviar'] }[];
let dejarDeSeguir = () => {};

/** Una pantalla cualquiera de productos: anota la lista cada vez que se pinta. */
function Pantalla() {
  vistos.push(useCatalogo().catalogo.productos);
  return null;
}

/**
 * Una pantalla con el catálogo y las ventas de esa sesión. Para la app de verdad, `abrirApp`.
 */
export async function abrirPantalla(sesion: SesionAbierta = SESION) {
  const { abrirVentas, suscribirVentas, verVentas } = laVenta();
  almacen.set('sesion', JSON.stringify(sesion));
  vistos = [];
  instantes = [];
  dejarDeSeguir();
  // Las pruebas pintan todo junto y esconderían un salto. En un celular se pinta apenas termina
  // lo que se estaba haciendo: en ese momento se anota.
  const anotar = () =>
    void Promise.resolve().then(() => {
      instantes.push({ catalogo: verCatalogo().productos, porEnviar: verVentas().porEnviar });
    });
  const dejar = [suscribirCatalogo(anotar), suscribirVentas(anotar)];
  dejarDeSeguir = () => dejar.forEach((hacer) => hacer());
  void abrirVentas(sesion);
  await renderRouter({ index: Pantalla });
  await correr();
}

/** El producto como se ve ahora en la pantalla. */
export const seVe = ({ id }: Producto) => vistos.at(-1)?.find((p) => p.id === id);

/**
 * Los stocks de ese producto en cada pintada, sin repetir los seguidos (spec 007, CA-19): lo que
 * decide la pantalla, no la resta que hace `stocksVistos`.
 */
export const stocksPintados = ({ id }: Producto): number[] =>
  vistos
    .flatMap((lista) => lista.filter((p) => p.id === id).map((p) => p.stock))
    .filter((stock, i, todos) => stock !== todos[i - 1]);

/** Lo que esa línea resta de algo que se vende así. La cuenta se hace aparte de la app. */
function resta({ cantidad, gramos, monto, precio }: LineaSuelta, forma: Producto['se_vende_por']) {
  if (forma === 'unidad') return cantidad ?? 0;
  if (gramos !== undefined) return gramos;
  return monto === undefined ? 0 : gramosDeMonto(monto, precio!);
}

/** Los stocks por los que pasó ese producto, en orden y sin repetir los seguidos. */
export const stocksVistos = ({ id }: Producto): number[] =>
  instantes
    .flatMap(({ catalogo, porEnviar }) => {
      const vendidas = sueltas(porEnviar.flatMap((v) => v.lineas)).filter(
        (l) => l.producto_id === id,
      );
      return catalogo
        .filter((p) => p.id === id)
        .map((p) => vendidas.reduce((queda, l) => queda - resta(l, p.se_vende_por), p.stock));
    })
    .filter((stock, i, todos) => stock !== todos[i - 1]);
