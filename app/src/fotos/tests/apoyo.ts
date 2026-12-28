// Apoyo de las pruebas de fotos (spec 019). No es una prueba. Los textos van letra por letra como en
// contrato/valores.md, «Textos en la app»: no se importan de la app.
//
// Lo que estas pruebas dan por hecho, además de plan.md, «Contratos»:
// - `fotos/reducir.ts` da `reducir`; `fotos/guardadas.ts`, `useFoto` y dos más que el plan no nombra:
//   `fotoDanada(id)`, cuando el archivo está y no se puede abrir (lo dice el `onError` de la imagen), y
//   `guardarPuesta(token, id, uri)`, que deja la que se acaba de poner con las guardadas.
// - `cerrarCatalogo` olvida lo que las fotos tienen en memoria, como si la app se cerrara.
// - Una foto se dibuja con `Image` de React Native y su dirección en `source.uri`.
// - La caja del formulario con foto lleva la etiqueta «Foto del producto».
import type { Producto, Resultado } from '@mi-bodega/cliente';
import { fireEvent, screen } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import {
  aLaVista,
  avanzar,
  BODEGA,
  type instalarServidor,
  tocable,
  tocar,
} from '../../acceso/tests/apoyo';
import { correr } from '../../productos/tests/catalogo';
import { laPantalla } from '../../productos/tests/stock';
import { CACHE, celular, enDisco, type Hecha, jpeg, laHecha, queDice } from './modulos';

type Servidor = ReturnType<typeof instalarServidor>;

export const T = {
  tomarOpcional: 'Tomar foto (opcional)',
  delProducto: 'Foto del producto',
  cambiar: 'Cambiar foto',
  quitar: 'Quitar foto',
  dentro: 'Pon el producto dentro del cuadro',
  soloTuBodega: 'Solo la ve tu bodega.',
  tomar: 'Tomar foto',
  galeria: 'Elegir de tu galería',
  preparando: 'Preparando la foto…',
  faltaPermiso: 'Para tomar la foto, permite usar la cámara.',
  permitir: 'Permitir cámara',
  negadoSiempre: 'Abre los ajustes de tu celular y permite la cámara a esta app.',
  ajustes: 'Abrir ajustes',
  camaraFalla: 'No pudimos abrir la cámara.',
  probar: 'Probar de nuevo',
  noSeAbre: 'No pudimos abrir esa foto. Elige otra.',
  sinEspacio: 'Tu celular no pudo guardar la foto. Revisa que tenga espacio.',
  sinModulo:
    'Esta app no puede poner fotos. Instala otra vez «Mi Bodega» con su archivo nuevo.',
  faltaLaFoto:
    'Tu producto ya está guardado, pero la foto no. Toca «Guardar producto» otra vez.',
  faltaPorque: (mensaje: string) => `Tu producto ya está guardado, pero la foto no. ${mensaje}`,
  noSeQuito:
    'Tu producto ya está guardado, pero la foto sigue ahí. Toca «Guardar producto» otra vez.',
};

// ---------------------------------------------------------------- lo que se prueba

export type Reducida =
  | { estado: 'lista'; id: string; uri: string }
  | { estado: 'no_se_abre' | 'sin_espacio' | 'sin_modulo' };
/** `PictureRef` de `expo-camera`: aquí, lo que devuelve la cámara simulada. */
type Tomada = { width: number; height: number; n: number };
export type Reducir = { reducir: (origen: string | Tomada) => Promise<Reducida> };
export type Guardadas = {
  useFoto: (id?: string) => string | null;
  fotoDanada: (id: string) => void;
  guardarPuesta: (token: string, id: string, uri: string) => Promise<void>;
};
export type ClienteDeFotos = {
  ponerFoto: (
    url: string,
    token: string,
    producto: string,
    foto: string,
    antes: string | null,
    jpeg: Uint8Array,
  ) => Promise<Resultado<Producto>>;
  quitarFoto: (
    url: string,
    token: string,
    producto: string,
    foto: string,
  ) => Promise<Resultado<Producto>>;
  bajarFoto: (url: string, token: string, foto: string) => Promise<Resultado<Uint8Array>>;
};
/** Son funciones para que, si falta el archivo, falle cada prueba y no todas a la vez. */
export const loDeReducir = () => jest.requireActual<Reducir>('../reducir');
export const lasGuardadas = () => jest.requireActual<Guardadas>('../guardadas');
export const elCliente = () => jest.requireActual<ClienteDeFotos>('@mi-bodega/cliente');

// ---------------------------------------------------------------- fotos inventadas

export const idDeFoto = (n: number) => `00000000-0000-4000-b000-${String(n).padStart(12, '0')}`;
/** Lo que el servidor entrega de la foto `n`. */
export const laDelServidor = (n: number, bytes?: number) => jpeg(`del servidor ${n}`, bytes);

/** Ese producto con la foto `n`, que el servidor ya tiene. */
export function conFoto(servidor: Servidor, producto: Producto, n: number): Producto {
  const foto = idDeFoto(n);
  servidor.fotos.set(foto, laDelServidor(n));
  return { ...producto, foto };
}

/** Dónde la guarda el celular (valores.md, «En el celular»). */
export const rutaDeFoto = (n: number, bodega = BODEGA.id) =>
  `${CACHE}fotos/${bodega}/${idDeFoto(n)}.jpg`;

/** Deja correr disco y red simulados: una bajada son varios pasos seguidos. */
export async function asentar() {
  for (let i = 0; i < 6; i += 1) await correr();
}

// ---------------------------------------------------------------- lo que se ve

const direccionDe = (e: TestInstance) =>
  String(([e.props.source].flat() as ({ uri?: string } | undefined)[])[0]?.uri ?? '');
const esFoto = (e: TestInstance) => e.type === 'Image' && direccionDe(e).startsWith(CACHE);

export function dentroDe(elemento: TestInstance): TestInstance[] {
  return [
    elemento,
    ...elemento.children.flatMap((h) => (typeof h === 'string' ? [] : dentroDe(h))),
  ];
}

/** Las imágenes que son fotos, y no dibujos, en la pantalla de encima o en ese elemento. */
export function imagenesDeFoto(donde: TestInstance = laPantalla()): TestInstance[] {
  const visibles = new Set(aLaVista());
  return dentroDe(donde).filter((e) => visibles.has(e) && esFoto(e));
}

/** De cada foto a la vista, lo que dice su archivo; `no está`, si su dirección no lleva a nada. */
export const fotosALaVista = (donde?: TestInstance) =>
  imagenesDeFoto(donde).map((e) => {
    const bytes = celular.disco.get(direccionDe(e).replace(/\?.*$/, ''));
    return laHechaONada(bytes)?.n ?? queDice(bytes) ?? 'no está';
  });
function laHechaONada(bytes: Uint8Array | undefined): Hecha | null {
  try {
    return laHecha(bytes);
  } catch {
    return null;
  }
}
/** La foto `n` del servidor, como la dice `fotosALaVista`. */
export const delServidor = (n: number) => `del servidor ${n}`;

/** El lado del cuadro que la foto ocupa: el suyo, o el de la caja que llena. */
export function ladoDe(imagen: TestInstance): [unknown, unknown] {
  for (let e: TestInstance | null = imagen; e; e = e.parent) {
    const { width, height } = (StyleSheet.flatten(e.props.style as never) ?? {}) as Record<
      string,
      unknown
    >;
    if (typeof width === 'number') return [width, height];
  }
  return [undefined, undefined];
}

/** La caja del formulario, si muestra una foto. */
export const laCaja = () => screen.queryAllByLabelText(T.delProducto);
/** Qué foto muestra la caja; `null`, ninguna. */
export function enLaCaja(): string | number | null {
  const cajas = laCaja();
  if (cajas.length > 1) throw new Error(`Se ven ${cajas.length} cajas con foto`);
  return cajas[0] ? (fotosALaVista(cajas[0])[0] ?? 'el dibujo') : null;
}

// ---------------------------------------------------------------- lo que se toca

/** Del formulario a «Foto». */
export async function irAFoto(boton: string = T.tomarOpcional) {
  await tocar(boton);
  await avanzar(300);
  await tocable(T.galeria);
}

/** Toca «Elegir de tu galería», elige una y espera a que esté lista. */
export async function elegirUna(boton?: string) {
  await irAFoto(boton);
  await tocar(T.galeria);
  await avanzar(500);
}
/** Lo mismo con la cámara. */
export async function tomarUna(boton?: string) {
  await irAFoto(boton);
  await tocar(T.tomar);
  await avanzar(500);
}

export async function guardar() {
  await tocar('Guardar producto');
  await avanzar(500);
}

export async function volver() {
  await tocar('Volver');
  await avanzar(500);
}

/** La imagen no se pudo abrir: lo avisa el celular. */
export async function noSeAbre(imagen: TestInstance) {
  await fireEvent(imagen, 'error', { nativeEvent: { error: 'Could not decode image' } });
  await asentar();
}

/** Lo que queda en el celular y no es una foto guardada de esa bodega. */
export const deSobra = (bodega = BODEGA.id) =>
  enDisco().filter((uri) => !uri.startsWith(`${CACHE}fotos/${bodega}/`));
