// Anotar y quitar un gasto (spec 016; contrato/valores.md, «En el celular») y completar y anular una
// compra (spec 023). Nada de esto se guarda en el celular ni se escribe en registros, salvo el producto
// que vuelve al anular, que va al catálogo. Nada de aquí lanza.
import {
  anotarGasto,
  anularCompra,
  completarCompra,
  type DatosDeCompra,
  type DatosGasto,
  quitarGasto,
  type Resultado,
} from '@mi-bodega/cliente';

import { direccionDelServidor } from '../conexion/direccion';
import { guardarEnCatalogo, perderSesion } from '../productos/catalogo';
import { algoCambio } from '../resumen/resumen';
import { sesionDeVentas } from '../ventas/ventas';

/** `cerrada`: ya no hay sesión, o es otra: la respuesta se descarta. */
export type Respuesta<T> = Resultado<T> | { estado: 'cerrada' };

/** Con estos, la lista era otra: la cifra de «Resumen» que sigue no espera. */
const LA_LISTA_ERA_OTRA = [
  'gasto_ya_guardado',
  'gasto_no_existe',
  'compra_ya_completada',
  'compra_anulada',
  'compra_no_existe',
];

async function pedir<T>(
  enviar: (url: string, token: string) => Promise<Resultado<T>>,
): Promise<Respuesta<T>> {
  const sesion = sesionDeVentas();
  if (!sesion) return { estado: 'cerrada' };
  const resultado = await enviar(direccionDelServidor(), sesion.token);
  if (sesionDeVentas() !== sesion) return { estado: 'cerrada' };
  if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
    await perderSesion(sesion.token, resultado);
    return { estado: 'cerrada' };
  }
  if (
    resultado.estado === 'listo' ||
    (resultado.estado === 'rechazado' && LA_LISTA_ERA_OTRA.includes(resultado.codigo))
  ) {
    algoCambio();
  }
  return resultado;
}

/** `id` nace al abrir la hoja: repetirlo no lo suma dos veces. */
export const anotar = (id: string, datos: DatosGasto) =>
  pedir((url, token) => anotarGasto(url, token, id, datos));

export const quitar = (id: string) => pedir((url, token) => quitarGasto(url, token, id));

export const completar = (id: string, datos: DatosDeCompra) =>
  pedir((url, token) => completarCompra(url, token, id, datos));

export const anular = (id: string) =>
  pedir(async (url, token) => {
    const resultado = await anularCompra(url, token, id);
    // Con otra cuenta adentro, el catálogo no lo toma.
    if (resultado.estado === 'listo') await guardarEnCatalogo(token, resultado.datos.producto);
    return resultado;
  });
