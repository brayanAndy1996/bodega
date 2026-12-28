/**
 * Lo que pide el panel del administrador. Se importa de `@mi-bodega/cliente/panel`: la entrada
 * principal no lo reexporta, para que la app no lo cargue.
 */
/* eslint-disable @typescript-eslint/no-unused-vars -- Las firmas van antes que su cuerpo. Quitar al escribirlo. */
import type { Resultado } from './acceso';
import type { components } from './esquema';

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

export function ingresarAlPanel(
  url: string,
  ingreso: IngresoDelPanel,
): Promise<Resultado<SesionDelPanel>> {
  throw new Error('falta');
}

export function salirDelPanel(url: string, token: string): Promise<Resultado<null>> {
  throw new Error('falta');
}

export function buscarBodegas(
  url: string,
  token: string,
  busqueda: BuscarBodegas,
): Promise<Resultado<ListaDeBodegas>> {
  throw new Error('falta');
}

export function verBodega(
  url: string,
  token: string,
  bodegaId: string,
): Promise<Resultado<BodegaConPagos>> {
  throw new Error('falta');
}

export function activarBodega(
  url: string,
  token: string,
  bodegaId: string,
  activacionId: string,
  datos: DatosActivacion,
): Promise<Resultado<BodegaConPagos>> {
  throw new Error('falta');
}

export function deshacerActivacion(
  url: string,
  token: string,
  bodegaId: string,
  activacionId: string,
): Promise<Resultado<BodegaConPagos>> {
  throw new Error('falta');
}
