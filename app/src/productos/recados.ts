// Lo que una pantalla le deja a otra. Va en memoria: un enlace ajeno no puede ponerlo.
import { useEffect, useState } from 'react';

type Recados = {
  /** Del escáner al formulario nuevo: el código leído, o por qué va vacío. */
  nuevo?: { codigo?: string; aviso?: string };
  /** El formulario pidió un código: el escáner se lo entrega y vuelve. */
  alLeer?: (codigo: string) => void;
  /** El producto que se acaba de guardar y lo que su detalle tiene que decir. */
  guardado?: { id: string; aviso: string };
};

let recados: Recados = {};

/**
 * Lo que una hoja envió sin saber si llegó, por hoja y producto: repetirlo con el mismo
 * identificador no suma dos veces. Solo en memoria, porque lleva lo pagado.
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
