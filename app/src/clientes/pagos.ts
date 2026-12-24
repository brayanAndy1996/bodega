// Anotar y anular el pago de un fiado (spec 011; plan.md, «Contratos», y contrato/valores.md, «En el
// celular»). No se guarda nada: el que quedó sin respuesta vive en `pendientes`. Nada de aquí lanza.
import {
  anularPago,
  type Cliente,
  type MedioDeCobro,
  type MovimientoDeCuenta,
  type PagoGuardado,
  registrarPago,
  type Resultado,
  type SesionAbierta,
} from '@mi-bodega/cliente';

import type { Centimos } from '../calculo';
import { direccionDelServidor } from '../conexion/direccion';
import { guardarClientes, perderSesion } from '../productos/catalogo';
import { pendientes } from '../productos/recados';
import { abrirVentas, enviarEsta, sesionDeVentas, verVentas } from '../ventas/ventas';
import { AVISO_AL_ANULAR_PAGO } from './textos';

/** `id` nace al abrir la pantalla: sin respuesta, repetirlo no lo resta dos veces. */
export type PagoPorAnotar = { id: string; cliente: string; monto: Centimos; medio: MedioDeCobro };

/** `cerrada`: ya no hay sesión, o es otra. La pantalla a la vista va al ingreso. */
type SinPago =
  | { estado: 'fallo'; mensaje: string }
  | { estado: 'sin_conexion' }
  | { estado: 'cerrada' };

export type Anotado =
  /** `ya_anulado`: es uno repetido, y mientras tanto lo anularon. */
  | { estado: 'anotado' | 'ya_anulado'; pago: MovimientoDeCuenta; cliente: Cliente }
  /** `ya_habia`: con ese `id` entró otro monto; se había cambiado después de quedar sin respuesta. */
  | { estado: 'debe_menos' | 'ya_habia'; cliente: Cliente; mensaje: string }
  | SinPago;

export type PagoAnulado =
  | { estado: 'anulado'; pago: MovimientoDeCuenta; cliente: Cliente }
  | SinPago;

// ---------------------------------------------------------------- antes de pagar

const PLAZO_MS = 3000;

/** Se paga contra lo que sabe el servidor: primero van sus fiados. 3 segundos como máximo entre todos. */
export async function enviarSusFiados(cliente: string): Promise<void> {
  const sesion = sesionDeVentas();
  if (!sesion) return;
  const hasta = Date.now() + PLAZO_MS;
  // Recién abierta la app, todavía no se sabe qué hay en la cola.
  await abrirVentas(sesion);
  const probados = new Set<string>();
  while (sesionDeVentas() === sesion) {
    // Si alguien atrasó el reloj, tampoco se espera más.
    const queda = Math.min(PLAZO_MS, hasta - Date.now());
    const fiado = verVentas().porEnviar.find(
      ({ id, pago }) =>
        pago.medio === 'fiado' && pago.cliente_id === cliente && !probados.has(id),
    );
    if (!fiado || queda <= 0) return;
    probados.add(fiado.id);
    await enviarEsta(fiado.id, queda);
  }
}

// ---------------------------------------------------------------- el que quedó sin respuesta

type EnDuda = { sesion: SesionAbierta; pago: PagoPorAnotar };

const claveDe = (cliente: string) => `pago:${cliente}`;

const dudaDe = (cliente: string) => pendientes.get(claveDe(cliente)) as EnDuda | undefined;

/** El que se pidió y nadie contestó: la pantalla abre con ese. Es de la sesión que lo pidió. */
export function pagoEnDuda(cliente: string): PagoPorAnotar | null {
  const duda = dudaDe(cliente);
  return duda && duda.sesion === sesionDeVentas() ? duda.pago : null;
}

/** Si ya está en su cuenta, valga o lo hayan anulado, no hay nada que terminar. */
export function olvidarSiAparece(cliente: string, movimientos: MovimientoDeCuenta[]): void {
  const id = dudaDe(cliente)?.pago.id;
  if (movimientos.some((movimiento) => movimiento.id === id)) pendientes.delete(claveDe(cliente));
}

// ---------------------------------------------------------------- anotar y anular

/** Lo que se está pidiendo, por sesión y pago: dos toques hacen un solo pedido. */
const anotando = new Map<string, Promise<Anotado>>();
const anulando = new Map<string, Promise<PagoAnulado>>();

function unaVez<T extends { estado: string }>(
  enCurso: Map<string, Promise<T | { estado: 'cerrada' }>>,
  id: string,
  pedir: (sesion: SesionAbierta) => Promise<T>,
): Promise<T | { estado: 'cerrada' }> {
  const sesion = sesionDeVentas();
  if (!sesion) return Promise.resolve({ estado: 'cerrada' });
  const cual = `${sesion.token} ${id}`;
  const anterior = enCurso.get(cual);
  if (anterior) return anterior;
  const pidiendo = pedir(sesion).finally(() => enCurso.delete(cual));
  enCurso.set(cual, pidiendo);
  return pidiendo;
}

/** Con cualquier respuesta que traiga su deuda, esta cambia en ese instante en todas las pantallas. */
export const anotarPago = (pago: PagoPorAnotar): Promise<Anotado> =>
  unaVez(anotando, pago.id, (sesion) => pedirAnotar(sesion, pago));

/** Repetirlo no lo anula dos veces. */
export const anularUnPago = (id: string): Promise<PagoAnulado> =>
  unaVez(anulando, id, (sesion) => pedirAnular(sesion, id));

/**
 * Lo común de las dos. La deuda no pasa por `recibirCliente`, que espera a los fiados por enviar: con
 * uno trabado seguiría la de antes, y se cobraría otra vez.
 */
async function pedir(
  sesion: SesionAbierta,
  enviar: (url: string, token: string) => Promise<Resultado<PagoGuardado>>,
): Promise<Resultado<PagoGuardado> | { estado: 'cerrada' }> {
  const { token } = sesion;
  const resultado = await enviar(direccionDelServidor(), token);
  if (sesionDeVentas() !== sesion) return { estado: 'cerrada' };
  if (resultado.estado === 'listo') void guardarClientes(token, resultado.datos.cliente);
  if (resultado.estado !== 'rechazado') return resultado;
  if (resultado.codigo === 'sesion_cerrada') {
    await perderSesion(token, resultado);
    return { estado: 'cerrada' };
  }
  if (resultado.cliente) void guardarClientes(token, resultado.cliente);
  return resultado;
}

async function pedirAnotar(sesion: SesionAbierta, pago: PagoPorAnotar): Promise<Anotado> {
  const { id, cliente: deQuien, monto, medio } = pago;
  // Antes de pedirlo: si la pantalla se va sin respuesta, el identificador queda.
  const duda: EnDuda = { sesion, pago };
  pendientes.set(claveDe(deQuien), duda);
  const resultado = await pedir(sesion, (url, token) =>
    registrarPago(url, token, deQuien, id, { monto, medio }),
  );
  // Un 503 no dice si entró: sigue en duda, como sin respuesta.
  const noSeSabe =
    resultado.estado === 'sin_conexion' ||
    (resultado.estado === 'rechazado' && resultado.codigo === 'no_disponible');
  if (!noSeSabe && dudaDe(deQuien) === duda) pendientes.delete(claveDe(deQuien));

  if (resultado.estado === 'listo') {
    const { pago: anotado, cliente } = resultado.datos;
    return { estado: anotado.anulado == null ? 'anotado' : 'ya_anulado', pago: anotado, cliente };
  }
  if (resultado.estado !== 'rechazado') return resultado;
  const { codigo, mensaje, cliente } = resultado;
  if (cliente?.id === deQuien) {
    if (codigo === 'pago_mayor_que_la_deuda') return { estado: 'debe_menos', cliente, mensaje };
    if (codigo === 'pago_ya_guardado') return { estado: 'ya_habia', cliente, mensaje };
  }
  return { estado: 'fallo', mensaje };
}

async function pedirAnular(sesion: SesionAbierta, id: string): Promise<PagoAnulado> {
  const resultado = await pedir(sesion, (url, token) => anularPago(url, token, id));
  if (resultado.estado === 'listo') return { estado: 'anulado', ...resultado.datos };
  if (resultado.estado !== 'rechazado') return resultado;
  const { codigo, mensaje } = resultado;
  return {
    estado: 'fallo',
    mensaje: codigo === 'solo_dueno' ? AVISO_AL_ANULAR_PAGO.soloDueno : mensaje,
  };
}
