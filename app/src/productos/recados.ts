// Lo que una pantalla le deja a otra. Va en memoria: un enlace ajeno no puede ponerlo.
import type { Pago, Vendedor } from '@mi-bodega/cliente';
import { useEffect, useState } from 'react';

import type { Centimos } from '../calculo';
import type { FotoElegida } from '../fotos/reducir';
import type { Linea } from '../ventas/lineas';

/** Lo que «Cobrar» le cuenta a «Venta lista». */
export type Vendida = {
  id: string;
  /** Lo vendido, para el papel de la tiquetera. */
  lineas: Linea[];
  productos: number;
  montoExacto: Centimos;
  redondeo: Centimos;
  total: Centimos;
  vuelto: Centimos;
  pago: Pago;
  hora: number;
  /** El envío que empezó al confirmar. */
  envio: Promise<void>;
};

/** Cuándo creó el administrador el código, cuántos celulares se cerraron, o un vendedor con su código. */
export type AlEntrar = { restablecido: number } | { cerrados: number } | { valeSuPin: true };

type Recados = {
  /** Del escáner al formulario nuevo: el código leído, o por qué va vacío. */
  nuevo?: { codigo?: string; aviso?: string };
  /** El formulario pidió un código: el escáner se lo entrega y vuelve. */
  alLeer?: (codigo: string) => void;
  /** El formulario pidió una foto: «Foto» se la entrega y vuelve. */
  alElegirFoto?: (foto: FotoElegida) => void;
  /** El producto que se acaba de guardar y lo que su detalle tiene que decir. */
  guardado?: { id: string; aviso: string };
  /** La venta recién confirmada. */
  vendida?: Vendida;
  /** De «Venta lista» a «Venta»: la venta que se abre con la pregunta de anular puesta. */
  preguntar?: string;
  /** El `id` de a quién se le fía: de «Buscar cliente» o «Cliente nuevo» a «Cobrar». */
  elegido?: string;
  /** Lo que se buscó sin hallarlo, para «Cliente nuevo». */
  nombreEscrito?: string;
  /** El mensaje con el que el servidor cerró la sesión, para «Ingreso». */
  cierre?: string;
  /** Lo que «Inicio» dice una vez a quien entró con un código o cerrando los demás. */
  alEntrar?: AlEntrar;
  /** A quién se le acaba de quitar el acceso, para «Vendedores». */
  quitado?: Vendedor;
};

let recados: Recados = {};

/**
 * Lo que una hoja envió sin saber si llegó, por hoja y producto: repetirlo con el mismo
 * identificador no suma dos veces. Solo en memoria, porque lleva lo pagado. También el pago de un
 * fiado sin respuesta, por cliente.
 */
export const pendientes = new Map<string, object>();

export function dejar<K extends keyof Recados>(clave: K, valor: Recados[K]) {
  recados[clave] = valor;
}

/** Cada recado se entrega una sola vez. */
export function tomar<K extends keyof Recados>(clave: K): Recados[K] {
  const valor = recados[clave];
  delete recados[clave];
  return valor;
}

/**
 * El recado con el que se abre una pantalla. Se borra ya pintada: React puede desechar un primer
 * intento de pintarla, y ahí no se debe gastar.
 */
export function useRecado<K extends keyof Recados>(clave: K): Recados[K] {
  const [valor] = useState(() => recados[clave]);
  useEffect(() => {
    delete recados[clave];
  }, [clave]);
  return valor;
}

export function olvidarRecados() {
  recados = {};
  pendientes.clear();
}
