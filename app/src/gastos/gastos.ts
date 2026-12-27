// Anotar y quitar un gasto (spec 016; contrato/valores.md, «En el celular»). Nada de esto se guarda en
// el celular ni se escribe en registros. Nada de aquí lanza.
import {
  anotarGasto,
  type DatosGasto,
  type Gasto,
  quitarGasto,
  type Resultado,
} from '@mi-bodega/cliente';

import { direccionDelServidor } from '../conexion/direccion';
import { perderSesion } from '../productos/catalogo';
import { algoCambio } from '../resumen/resumen';
import { sesionDeVentas } from '../ventas/ventas';

/** `cerrada`: ya no hay sesión, o es otra: la respuesta se descarta. */
export type DeUnGasto = Resultado<Gasto> | { estado: 'cerrada' };

/** Con estos, la lista era otra: la cifra de «Resumen» que sigue no espera. */
const LA_LISTA_ERA_OTRA = ['gasto_ya_guardado', 'gasto_no_existe'];

async function pedir(
  enviar: (url: string, token: string) => Promise<Resultado<Gasto>>,
): Promise<DeUnGasto> {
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
