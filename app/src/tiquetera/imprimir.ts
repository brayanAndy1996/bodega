// La fila de impresión (spec 028; plan.md, «Imprimir, por dentro»). Vive en memoria: si la app se
// cierra, nada se imprime solo al volver. Ninguna función de aquí lanza ni toca la venta.
import { useSyncExternalStore } from 'react';

import type { Centimos } from '../calculo';
import { leerTiquetera, type Tiquetera } from './elegida';
import { nativo, type Falla } from './nativo';
import {
  aBytes,
  renglonesDe,
  renglonesDePrueba,
  type Ancho,
  type Renglon,
  type VentaDePapel,
} from './papel';

export type { Falla };
export type Impresion = {
  /** El de la venta. */
  id: string;
  total: Centimos;
  /** `imprimiendo` también mientras espera su turno. */
  estado: 'imprimiendo' | 'enviado' | Falla;
  /** La persona ya vio cómo terminó. */
  vista: boolean;
};

type Resultado = 'enviado' | Falla;
type Trabajo = {
  /** `null`: es la prueba. */
  id: string | null;
  renglones: (ancho: Ancho) => Renglon[];
  promesa: Promise<Resultado>;
  terminar: (salio: Resultado) => void;
};

/** Para conectar, y para cada trozo del papel. */
const PLAZO_MS = 10_000;
/** Lo que mide un trozo: el módulo los corta así (`TROZO`, en `TiqueteraModule.kt`). */
const TROZO = 512;
/** Lo que se espera antes de soltar la tiquetera: cerrar antes le corta el final a muchas. */
const REPOSO_MS = 1000;
const REPOSO_POR_RENGLON_MS = 60;
const AVISOS_MAXIMOS = 20;

/** El primero es el que se está imprimiendo. */
let fila: Trabajo[] = [];
let imprimiendo = false;
/** Cuántas veces se salió de la cuenta o se entró. */
let veces = 0;
/** De la que se pidió hace más a la más nueva. */
let impresiones: Impresion[] = [];
const suscritos = new Set<() => void>();

// ---------------------------------------------------------------- los avisos

function poner(nuevas: Impresion[]) {
  impresiones = nuevas;
  suscritos.forEach((avisar) => avisar());
}

function suscribir(avisar: () => void) {
  suscritos.add(avisar);
  return () => {
    suscritos.delete(avisar);
  };
}
const ver = () => impresiones;

/** Una por venta; de las terminadas, las 20 últimas. La prueba no está. */
export const useImpresiones = (): Impresion[] => useSyncExternalStore(suscribir, ver);

/** La persona ya vio cómo salió esa. */
export function marcarVista(id: string): void {
  poner(impresiones.map((una) => (una.id === id ? { ...una, vista: true } : una)));
}

/** La venta cambió: cómo salió el papel de antes ya no dice nada del de ahora. */
export function olvidarAviso(id: string): void {
  poner(impresiones.filter((una) => una.id !== id || una.estado === 'imprimiendo'));
}

/** Las demás, sin la de ese identificador. */
const menos = (id: string | null) => impresiones.filter((una) => una.id !== id);

function anotar(id: string | null, estado: Resultado) {
  const nuevas = impresiones.map((una) => (una.id === id ? { ...una, estado } : una));
  const terminadas = nuevas.filter((una) => una.estado !== 'imprimiendo');
  const [masVieja] = terminadas;
  poner(terminadas.length > AVISOS_MAXIMOS ? nuevas.filter((una) => una !== masVieja) : nuevas);
}

// ---------------------------------------------------------------- la fila

async function enviar(
  { renglones }: Trabajo,
  { direccion, ancho, letras }: Tiquetera,
): Promise<Resultado> {
  let tope: ReturnType<typeof setTimeout> | undefined;
  try {
    const papel = renglones(ancho);
    const reposo = REPOSO_MS + REPOSO_POR_RENGLON_MS * papel.length;
    const bytes = aBytes(papel, { ancho, letras });
    // Todo lo que el módulo puede tardar sin fallar. Con menos, saldría otro papel encima.
    const pasos = 1 + Math.ceil(bytes.length / TROZO);
    return await Promise.race([
      nativo!.enviar(direccion, bytes, PLAZO_MS, reposo),
      // Si el módulo no contesta nunca, la fila no se queda trabada.
      new Promise<Falla>((listo) => {
        tope = setTimeout(() => listo('se_corto'), pasos * PLAZO_MS + 2 * reposo);
      }),
    ]);
  } catch {
    return 'se_corto';
  } finally {
    clearTimeout(tope);
  }
}

/** Todo lo que queda en la fila termina así, sin probar: un papel tardío llegaría a otro cliente. */
function caer(falla: Falla) {
  const caen = fila;
  fila = [];
  caen.forEach(({ terminar }) => terminar(falla));
  return caen;
}

/** Imprime de a uno hasta vaciar la fila. */
async function atender() {
  if (imprimiendo) return;
  imprimiendo = true;
  while (fila.length > 0) {
    const tiquetera = await leerTiquetera();
    // Mientras se leía pudieron salir de la cuenta.
    const [turno] = fila;
    if (!turno) break;
    if (!tiquetera) {
      // Sin tiquetera no hay nada que avisar.
      for (const { id } of caer('olvidada')) poner(menos(id));
      break;
    }
    const salio = await enviar(turno, tiquetera);
    if (salio !== 'enviado') {
      for (const { id } of caer(salio)) anotar(id, salio);
    } else if (fila[0] === turno) {
      fila = fila.slice(1);
      anotar(turno.id, salio);
    }
    turno.terminar(salio);
  }
  imprimiendo = false;
}

/** Si ya está en la fila es el mismo papel: devuelve la misma promesa. */
function pedir(id: string | null, renglones: Trabajo['renglones']): Promise<Resultado> {
  const ya = fila.find((trabajo) => trabajo.id === id);
  if (ya) return ya.promesa;
  let terminar: Trabajo['terminar'] = () => {};
  const promesa = new Promise<Resultado>((listo) => {
    terminar = listo;
  });
  fila = [...fila, { id, renglones, promesa, terminar }];
  void atender();
  return promesa;
}

/** `enviado`: los bytes salieron. No dice que haya papel. */
export function imprimir(id: string, venta: VentaDePapel): Promise<Resultado> {
  if (!fila.some((trabajo) => trabajo.id === id)) {
    poner([...menos(id), { id, total: venta.total, estado: 'imprimiendo', vista: false }]);
  }
  return pedir(id, (ancho) => renglonesDe(venta, ancho));
}

export const imprimirPrueba = (bodega: string): Promise<Resultado> =>
  pedir(null, (ancho) => renglonesDePrueba(bodega, ancho));

/** Solo si «Imprimir siempre al cobrar» está encendido. Quien cobra no espera. */
export function imprimirAlCobrar(id: string, venta: VentaDePapel): void {
  const vez = veces;
  void leerTiquetera().then((tiquetera) => {
    // Si ya salieron de la cuenta, esa venta es de otra bodega.
    if (tiquetera?.siempre && vez === veces) void imprimir(id, venta);
  });
}

/** Al salir de la cuenta o entrar: lo que esperaba no sale, y no queda ningún aviso. */
export function olvidarImpresiones(): void {
  veces += 1;
  caer('se_corto');
  poner([]);
}
