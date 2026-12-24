// Apoyo de las pruebas de pagar y anular (spec 011). No es una prueba. Sirve con y sin pantallas.
// Quien lo use declara los `jest.mock` de `expo-secure-store` y `expo-crypto`, y usa relojes
// simulados. Todos los nombres y montos son inventados.
//
// Con `servidor.clientes = CLIENTES`, el servidor simulado ya cobra y anula con sus reglas:
// - Lo que hace otro celular: `servidor.otroCelularPaga(CARMEN.id, 1000)`, con su medio y su hora si
//   se dan, devuelve el pago; `servidor.otroCelularAnulaPago(pago)`; `servidor.otroCelularAnula(venta)`
//   también con una fiada.
// - Lo que sale mal: `servidor.responder('registrar_pago', 'se_pierde')` anota el pago y pierde la
//   respuesta; `'sin_conexion'`, no lo anota; `'colgado'`, no contesta; `error(403, 'solo_dueno', …)`
//   es un vendedor. Lo mismo con `anular_pago` y `anular_venta`. `servidor.retener(…)`: contesta
//   cuando se le diga.
// - Un fiado suyo que no termina de enviarse: `fiadoTrabado(servidor, fiar)`.
// - Lo que quedó: `servidor.cliente(id).deuda`, `servidor.cuentas(id)` y `servidor.de('anular_pago')`.
import type {
  Cliente,
  DatosPago,
  MedioDeCobro,
  MovimientoDeCuenta,
  PagoGuardado,
  Resultado,
} from '@mi-bodega/cliente';

import { error, type instalarServidor, MENSAJE } from '../../acceso/tests/apoyo';
import { type Centimos, centimos, type Medio, type Saldo } from '../../calculo';

type Servidor = ReturnType<typeof instalarServidor>;

// ---------------------------------------------------------------- lo que promete `plan.md`

// Escrito aquí, y no tomado de cada archivo: es el contrato, y así falla cada prueba y no todas a la
// vez mientras falte algo.

export type PagoPorAnotar = {
  id: string;
  cliente: string;
  monto: Centimos;
  medio: MedioDeCobro;
};
type SinEl = { estado: 'fallo'; mensaje: string } | { estado: 'sin_conexion' } | { estado: 'cerrada' };

/** `clientes/pagos.ts`. */
export type Pagos = {
  enviarSusFiados: (cliente: string) => Promise<void>;
  anotarPago: (
    pago: PagoPorAnotar,
  ) => Promise<
    | { estado: 'anotado' | 'ya_anulado'; pago: MovimientoDeCuenta; cliente: Cliente }
    | { estado: 'debe_menos' | 'ya_habia'; cliente: Cliente; mensaje: string }
    | SinEl
  >;
  pagoEnDuda: (cliente: string) => PagoPorAnotar | null;
  olvidarSiAparece: (cliente: string, movimientos: { id: string }[]) => void;
  anularUnPago: (
    id: string,
  ) => Promise<{ estado: 'anulado'; pago: MovimientoDeCuenta; cliente: Cliente } | SinEl>;
};
export const losPagos = () => jest.requireActual<Pagos>('../pagos');

/** Lo nuevo de `calculo/deuda.ts`. */
export type DeudaConPagos = {
  paraQuedarEnCero: (deuda: Saldo, medio: MedioDeCobro) => Centimos;
  pagoDe: (
    deuda: Saldo,
    monto: Centimos,
    medio: Medio,
  ) => { redondeo: Centimos; queda: Centimos } | null;
  vueltoDePago: (deuda: Saldo, entrega: Centimos) => Centimos;
  aFavor: (deuda: Saldo) => Centimos;
  loQueVuelve: (movimiento: MovimientoDeCuenta) => Centimos;
};
export const deudaConPagos = () => jest.requireActual<DeudaConPagos>('../../calculo/deuda');

/** Las dos funciones nuevas de `cliente/src/acceso.ts`. */
export type RutasDePagos = {
  registrarPago: (
    url: string,
    token: string,
    clienteId: string,
    pagoId: string,
    datos: DatosPago,
  ) => Promise<Resultado<PagoGuardado>>;
  anularPago: (url: string, token: string, pagoId: string) => Promise<Resultado<PagoGuardado>>;
};
export const rutasDePagos = () => jest.requireActual<RutasDePagos>('@mi-bodega/cliente');

// ---------------------------------------------------------------- pagos inventados

export const idDePago = (n: number) => `00000000-0000-4000-9000-${String(n).padStart(12, '0')}`;

/** El pago número `n` de esa persona, en céntimos y en efectivo si no se dice otra cosa. */
export const unPago = (
  n: number,
  { id }: { id: string },
  monto: number,
  medio: MedioDeCobro = 'efectivo',
): PagoPorAnotar => ({ id: idDePago(n), cliente: id, monto: centimos(monto), medio });

/** Como viaja ese pago. */
export const comoViajaElPago = ({ monto, medio }: PagoPorAnotar): DatosPago => ({ monto, medio });

/**
 * `fiar` le fía algo a alguien y devuelve la venta: el servidor contesta siempre 503 a esa y sigue
 * bien con lo demás. Con `servidor.trabadas.clear()` ya puede entrar.
 */
export async function fiadoTrabado(servidor: Servidor, fiar: () => Promise<string>) {
  servidor.responder('vender', error(503, 'no_disponible', MENSAJE.noDisponible));
  const id = await fiar();
  servidor.trabadas.add(id);
  return id;
}
