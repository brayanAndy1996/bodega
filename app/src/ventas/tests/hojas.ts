// Apoyo de las pruebas de las hojas «Por kilo o monto» y «Otro monto» (spec 008). No es una prueba.
// Quien lo use declara los `jest.mock` de `expo-secure-store` y `expo-crypto`.
//
// Nombres para el lector de pantalla que estas pruebas dan por hechos (diseño `spec_008.py` y
// plan.md, «Pantallas»):
// - Las casillas se llaman como su pregunta: «¿Cuántos soles quiere?», «¿Cuánto pesa?» y
//   «¿Cuánto vas a cobrar?». La «X» es «Cerrar».
// - «Por peso», «Por monto» y los atajos se llaman como se leen; el elegido dice que lo está
//   (`selected` o `checked`). «¼ kilo» puede llamarse «un cuarto de kilo», y así los demás.
// - La casilla de «Inicio» es «Agregar otro monto»; la de algo por kilo,
//   «Agregar Papa amarilla, S/ 3.50 el kilo», y con pesadas «…, van 2».
// - La tarjeta verde de «Escanear», como la de unidades: «Papa amarilla, 0.571 kg · S/ 3.50 el
//   kilo». El precio de la casilla de «Inicio» puede ir sin «el kilo».
// - «Venta actual»: «Cambiar Papa amarilla, 0.15 kg, S/ 0.53», «Quitar Papa amarilla» (puede
//   seguir con el peso) y «Cambiar Otro monto».
import type { Producto } from '@mi-bodega/cliente';
import { act, fireEvent, screen, waitFor } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import { aLaVista, avanzar, elementosTocables } from '../../acceso/tests/apoyo';
import { conControl } from '../../productos/tests/datos';
import { teclaAtras } from '../../productos/tests/stock';
import { botones, elegir, HUEVO, leido, marcada, opcion, opciones, pulsar } from './pantallas';
import { AZAFRAN, GASEOSA, LECHE, PAN, PAPA, QUESO, VELA } from './ventas';

/** Con el código que pone la app: por kilo también salen en «Sin código de barras». */
const sinCodigo = (producto: Producto, n: number): Producto => ({
  ...producto,
  codigo: conControl(`200000${String(n).padStart(6, '0')}`),
});
export const PAPA_P = sinCodigo(PAPA, 21);
export const QUESO_P = sinCodigo(QUESO, 41);
export const AZAFRAN_P = sinCodigo(AZAFRAN, 42);
/** La tienda de estas pruebas: la papa con 2.5 kg, el queso con 3 y el azafrán. */
export const BODEGA_KILO: Producto[] = [LECHE, GASEOSA, PAN, VELA, HUEVO, PAPA_P, QUESO_P, AZAFRAN_P];

export const MONTO = '¿Cuántos soles quiere?';
export const PESO = '¿Cuánto pesa?';
export const COBRAR_OTRO = '¿Cuánto vas a cobrar?';
export const AGREGAR = 'Agregar a la venta';
export const GUARDAR = 'Guardar cambio';
export const OTRO_MONTO = /^Agregar otro monto$/i;

export const botonesDeHoja = () => botones(/^(Agregar a la venta|Guardar cambio)$/);
export const hayHoja = () => botonesDeHoja().length;

const casillas = (etiqueta: string | RegExp) =>
  screen.queryAllByLabelText(etiqueta).filter((e) => e.type === 'TextInput');

export const casilla = (etiqueta: string) =>
  waitFor(() => {
    const halladas = casillas(etiqueta);
    if (halladas.length !== 1) throw new Error(`Se ven ${halladas.length} casillas «${etiqueta}»`);
    return halladas[0]!;
  });

export const hayCasilla = (etiqueta: string) => casillas(etiqueta).length;

/** Lo que dice la casilla, sin el «S/». */
export const escritoEn = async (etiqueta: string) =>
  String((await casilla(etiqueta)).props.value ?? '').replace(/^S\/\s*/, '');

export async function teclear(etiqueta: string, texto: string) {
  await fireEvent.changeText(await casilla(etiqueta), texto);
  await avanzar(100);
}

/** «S/ 2», con el espacio que no corta o con el común. */
export const soles = (texto: string) => new RegExp(`^${texto.replace('S/ ', 'S\\/\\s')}$`);

const EN_PALABRAS: Record<string, string> = {
  '¼ kilo': 'un cuarto de kilo',
  '½ kilo': 'medio kilo',
  '¾ kilo': 'tres cuartos de kilo',
};
export const peso = (texto: string) =>
  new RegExp(`^(${texto}${EN_PALABRAS[texto] ? `|${EN_PALABRAS[texto]}` : ''})$`, 'i');

export const ladoMarcado = async () => {
  const [p, m] = [await opcion(/^Por peso$/), await opcion(/^Por monto$/)];
  return [marcada(p) && 'peso', marcada(m) && 'monto'].filter(Boolean).join(' y ');
};
export const porPeso = () => elegir(/^Por peso$/);
export const porMontoLado = () => elegir(/^Por monto$/);

export const estaMarcado = async (nombre: RegExp) => marcada(await opcion(nombre));
export const hayOpcion = (nombre: RegExp) => opciones(nombre).length;

/** «Agregar a la venta» o «Guardar cambio», el que esté. */
export async function guardar() {
  const [boton, ...otros] = botonesDeHoja();
  expect(otros).toEqual([]);
  expect(boton).toBeEnabled();
  await fireEvent.press(boton!);
  await avanzar(300);
}

export const cerrarHoja = () => pulsar('Cerrar');

/** El velo de detrás: lo que se puede pulsar, cubre toda la pantalla y el lector no nombra. */
const velos = (): TestInstance[] =>
  aLaVista().filter((e) => {
    const { onClick, onPress, onResponderRelease, accessible } = e.props;
    const estilo = (StyleSheet.flatten(e.props.style as never) ?? {}) as Record<string, unknown>;
    return (
      accessible === false &&
      [onClick, onPress, onResponderRelease].some((f) => typeof f === 'function') &&
      estilo.position === 'absolute' &&
      estilo.top === 0 &&
      estilo.bottom === 0
    );
  });

export async function tocarFuera() {
  const hallados = velos();
  expect(hallados).toHaveLength(1);
  await fireEvent.press(hallados[0]!);
  await avanzar(300);
}

/**
 * El botón de atrás del celular. Si la hoja es un `Modal`, es quien lo recibe. Se llama antes de
 * abrir la app.
 */
export function botonAtras() {
  const atras = teclaAtras();
  return async () => {
    const modal = aLaVista()
      .filter((e) => e.type === 'Modal' && e.props.visible !== false)
      .at(-1);
    if (!modal) return atras();
    await act(() => void (modal.props.onRequestClose as () => void)());
    await avanzar(300);
  };
}

/**
 * Los textos a la vista con un peso que se puede partir: la cifra y «kg» con un espacio común. El
 * aviso de stock queda fuera: su texto es el de `valores.md` y lo comprueban otras pruebas.
 */
export const pesosQueSeCortan = (): string[] =>
  aLaVista()
    .filter((e) => e.type === 'Text')
    .map((e) => textoDe(e))
    .filter((t) => /[0-9] kg/.test(t) && !/^(La app dice|Ya falta)/.test(t));

const textoDe = (e: TestInstance): string =>
  e.children.map((h) => (typeof h === 'string' ? h : textoDe(h))).join('');

/** El puesto del elemento tocable con ese nombre, de arriba abajo. */
export const puestoDe = (nombre: RegExp) => {
  const todos = elementosTocables();
  return botones(nombre).map((b) => todos.indexOf(b));
};

/** Cuántas veces se lee ese trozo. */
export const veces = (trozo: string) => leido().split(trozo).length - 1;
