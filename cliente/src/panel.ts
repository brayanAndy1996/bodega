/**
 * Lo que pide el panel del administrador. Se importa de `@mi-bodega/cliente/panel`: la entrada
 * principal no lo reexporta, para que la app no lo cargue.
 */
import { conSesion, esEntero, esObjeto, pedir, type Resultado } from './acceso';
import type { components } from './esquema';
import { crearCliente } from './index';

export type IngresoDelPanel = components['schemas']['IngresoDelPanel'];
export type SesionDelPanel = components['schemas']['SesionDelPanel'];
export type BuscarBodegas = components['schemas']['BuscarBodegas'];
export type ListaDeBodegas = components['schemas']['ListaDeBodegas'];
export type Filtro = components['schemas']['Filtro'];
export type BodegaDelPanel = components['schemas']['BodegaDelPanel'];
export type BodegaConPagos = components['schemas']['BodegaConPagos'];
export type Activacion = components['schemas']['Activacion'];
export type AlDeshacer = components['schemas']['AlDeshacer'];
export type DatosActivacion = components['schemas']['DatosActivacion'];
export type EstadoDeBodega = components['schemas']['EstadoDeBodega'];
export type Plan = components['schemas']['Plan'];
export type CodigoDePin = components['schemas']['CodigoDePin'];

// El tipo obliga a que estén todos los del contrato, y ninguno más.
const PLANES: Record<Plan, true> = { basico: true, negocio: true };
const ESTADOS: Record<EstadoDeBodega, true> = {
  prueba: true,
  activa: true,
  gracia: true,
  solo_ver: true,
};

const esUno = (posibles: object, v: unknown) => typeof v === 'string' && Object.hasOwn(posibles, v);

const esDia = (v: unknown) => typeof v === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(v);

const sonTextos = (...valores: unknown[]) => valores.every((v) => typeof v === 'string');

function leerSesion(cuerpo: unknown): SesionDelPanel | undefined {
  if (!esObjeto(cuerpo) || !sonTextos(cuerpo.token, cuerpo.usuario)) return undefined;
  // Sin `anterior`, o en `null`, es el primer ingreso.
  if (cuerpo.anterior != null && !esEntero(cuerpo.anterior)) return undefined;
  return cuerpo as SesionDelPanel;
}

const esBodega = (v: unknown): v is BodegaDelPanel =>
  esObjeto(v) &&
  sonTextos(v.id, v.nombre) &&
  (v.celular == null || typeof v.celular === 'string') &&
  esUno(PLANES, v.plan) &&
  esUno(ESTADOS, v.estado) &&
  esDia(v.ultimo_dia) &&
  esDia(v.registrada);

function leerLista(cuerpo: unknown): ListaDeBodegas | undefined {
  if (!esObjeto(cuerpo)) return undefined;
  const { hoy, bodegas, siguiente } = cuerpo;
  const bien =
    esDia(hoy) &&
    Array.isArray(bodegas) &&
    bodegas.every(esBodega) &&
    (siguiente == null || typeof siguiente === 'string');
  return bien ? (cuerpo as ListaDeBodegas) : undefined;
}

const esActivacion = (v: unknown): v is Activacion =>
  esObjeto(v) &&
  sonTextos(v.id, v.administrador) &&
  esDia(v.dia) &&
  esUno(PLANES, v.plan) &&
  esEntero(v.meses) &&
  esEntero(v.monto) &&
  (v.monto as number) >= 0 &&
  esDia(v.ultimo_dia) &&
  typeof v.deshecha === 'boolean';

const esAlDeshacer = (v: unknown): v is AlDeshacer =>
  esObjeto(v) &&
  typeof v.activacion_id === 'string' &&
  esUno(PLANES, v.plan) &&
  esUno(ESTADOS, v.estado) &&
  esDia(v.ultimo_dia);

/** La de ese `id`: otra no dice nada de esta. */
function leerConPagos(id: string, cuerpo: unknown): BodegaConPagos | undefined {
  if (!esObjeto(cuerpo)) return undefined;
  const { bodega, si_activas, activaciones, deshacer } = cuerpo;
  const bien =
    esBodega(bodega) &&
    bodega.id === id &&
    Array.isArray(si_activas) &&
    si_activas.every(esDia) &&
    Array.isArray(activaciones) &&
    activaciones.every(esActivacion) &&
    (deshacer == null || esAlDeshacer(deshacer));
  return bien ? (cuerpo as BodegaConPagos) : undefined;
}

/** Los tres datos van como se escribieron: solo el servidor los limpia. */
export function ingresarAlPanel(
  url: string,
  ingreso: IngresoDelPanel,
): Promise<Resultado<SesionDelPanel>> {
  return pedir(
    (signal) => crearCliente(url).POST('/v1/panel/sesiones', { body: ingreso, signal }),
    [201],
    leerSesion,
  );
}

export function salirDelPanel(url: string, token: string): Promise<Resultado<null>> {
  return pedir(
    (signal) =>
      crearCliente(url).DELETE('/v1/panel/sesiones/actual', { headers: conSesion(token), signal }),
    [204],
    () => null,
  );
}

/** Una página; con el `siguiente` de la anterior, la que sigue. */
export function buscarBodegas(
  url: string,
  token: string,
  busqueda: BuscarBodegas,
): Promise<Resultado<ListaDeBodegas>> {
  return pedir(
    (signal) =>
      crearCliente(url).POST('/v1/panel/bodegas/buscar', {
        headers: conSesion(token),
        body: busqueda,
        signal,
      }),
    [200],
    leerLista,
  );
}

export function verBodega(
  url: string,
  token: string,
  bodegaId: string,
): Promise<Resultado<BodegaConPagos>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/panel/bodegas/{bodega_id}', {
        headers: conSesion(token),
        params: { path: { bodega_id: bodegaId } },
        signal,
      }),
    [200],
    (cuerpo) => leerConPagos(bodegaId, cuerpo),
  );
}

/**
 * `activacionId` nace en el panel: repetirlo no anota otro pago. Lo que llega es la bodega de ahora: si
 * ese pago ya se deshizo, no revive.
 */
export function activarBodega(
  url: string,
  token: string,
  bodegaId: string,
  activacionId: string,
  datos: DatosActivacion,
): Promise<Resultado<BodegaConPagos>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/panel/bodegas/{bodega_id}/activaciones/{activacion_id}', {
        headers: conSesion(token),
        params: { path: { bodega_id: bodegaId, activacion_id: activacionId } },
        body: datos,
        signal,
      }),
    [200],
    (cuerpo) => leerConPagos(bodegaId, cuerpo),
  );
}

/** Repetirlo no cambia nada. */
export function deshacerActivacion(
  url: string,
  token: string,
  bodegaId: string,
  activacionId: string,
): Promise<Resultado<BodegaConPagos>> {
  return pedir(
    (signal) =>
      crearCliente(url).DELETE('/v1/panel/bodegas/{bodega_id}/activaciones/{activacion_id}', {
        headers: conSesion(token),
        params: { path: { bodega_id: bodegaId, activacion_id: activacionId } },
        signal,
      }),
    [200],
    (cuerpo) => leerConPagos(bodegaId, cuerpo),
  );
}

function leerCodigo(cuerpo: unknown): CodigoDePin | undefined {
  if (!esObjeto(cuerpo)) return undefined;
  const { codigo, vence } = cuerpo;
  const bien = typeof codigo === 'string' && /^\d{12}$/.test(codigo) && esEntero(vence);
  return bien ? (cuerpo as CodigoDePin) : undefined;
}

/** Cada vez que se crea, el anterior deja de servir. */
export function crearCodigoDePin(
  url: string,
  token: string,
  bodegaId: string,
): Promise<Resultado<CodigoDePin>> {
  return pedir(
    (signal) =>
      crearCliente(url).POST('/v1/panel/bodegas/{bodega_id}/codigos-de-pin', {
        headers: conSesion(token),
        params: { path: { bodega_id: bodegaId } },
        signal,
      }),
    [201],
    leerCodigo,
  );
}

/** La bodega como quedó. Repetirlo no cambia nada. */
export function liberarNumero(
  url: string,
  token: string,
  bodegaId: string,
): Promise<Resultado<BodegaConPagos>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/panel/bodegas/{bodega_id}/liberacion', {
        headers: conSesion(token),
        params: { path: { bodega_id: bodegaId } },
        signal,
      }),
    [200],
    (cuerpo) => leerConPagos(bodegaId, cuerpo),
  );
}
