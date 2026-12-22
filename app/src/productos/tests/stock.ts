// Apoyo de las pruebas de las pantallas de stock y costo (spec 005). No es una prueba. Quien lo
// use declara los `jest.mock` de `expo-secure-store` y `expo-crypto`.
import type { DatosCorreccion, Producto } from '@mi-bodega/cliente';
import { act, fireEvent, screen, waitFor, within } from 'expo-router/testing-library';
import { BackHandler, StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import tokens from '../../../../docs/diseno/tokens.json';
import {
  aLaVista,
  avanzar,
  campo,
  conEspacioComun,
  elementosTocables,
  type instalarServidor,
  llenarIngreso,
  type Pedido,
  tocable,
  tocar,
} from '../../acceso/tests/apoyo';
import { unProducto } from './datos';
import { abrirDetalle, tarjeta } from './pantallas';

type Servidor = ReturnType<typeof instalarServidor>;

export const ROJO = tokens.color.rojo;
/** El gris de los datos de apoyo del diseño. */
export const GRIS = tokens.color.tintaSuave;

// ---------------------------------------------------------------- productos inventados

/** Contados, con stock. Sin costo hasta que la prueba lo ponga. */
export const PAN = unProducto(20, {
  nombre: 'Pan francés',
  codigo: '2413860000017',
  precio: 30,
  stock: 46,
  contado: true,
});
export const PAPA = unProducto(21, {
  nombre: 'Papa amarilla',
  se_vende_por: 'kilo',
  precio: 350,
  stock: 2500,
  contado: true,
});
/** Sin contar y sin costo. */
export const VELA = unProducto(22, { nombre: 'Vela misionera', precio: 100 });
export const GASEOSA = unProducto(23, {
  nombre: 'Gaseosa 500 ml',
  precio: 300,
  stock: 24,
  contado: true,
});

/** El producto queda en el servidor con ese costo, antes de abrir ninguna pantalla. */
export function conCosto(servidor: Servidor, producto: Producto, pagado: number, cantidad: number) {
  servidor.productos = [producto];
  servidor.ponerCosto(producto.id, pagado, cantidad);
  return producto;
}

// ---------------------------------------------------------------- textos del plan y de valores.md

export const TXT = {
  faltaCosto: 'Falta lo que te costó',
  faltaCostoDetalle: 'Escríbelo y verás cuánto ganas.',
  sinCostoPorRed: 'Para ver lo que te cuesta y lo que ganas necesitas internet.',
  pierdes: 'Lo vendes a menos de lo que te cuesta.',
  negativoCorregir:
    'Vendiste más de lo que tenías anotado. Toca «Llegó más» o «Corregir».',
  negativoContar: 'Vendiste más de lo que tenías anotado. Toca «Llegó más» o «Contar».',
  necesitaInternet: 'Necesitas internet para guardar.',
  sinRespuesta:
    'No hay conexión con el servidor. Toca el botón otra vez: no se va a repetir.',
  nadieLoConto: 'Nadie lo ha contado. Si ya tenías algunos, corrígelo después.',
  loMismo: 'Es lo mismo que dice la app. No hay nada que corregir.',
  eligeMotivo: 'Elige por qué cambió.',
  noEncontrado: 'No encontramos ese producto en tu celular.',
  ayudaStock:
    'Si no lo sabes, déjalo vacío y cuéntalo después. Si no queda nada, escribe 0.',
  paraCambiarStock: 'Para cambiar cuánto hay, guarda y toca «Corregir».',
  escribeCuantoCosto: 'Escribe cuánto te costó.',
  noPudimosVerCosto:
    'No pudimos ver lo que te costó. Si lo dejas vacío, queda igual.',
};

/** valores.md, «Al corregir»: lo que viaja y lo que se lee. */
export const MOTIVOS: [NonNullable<DatosCorreccion['motivo']>, string][] = [
  ['conteo', 'Conté y no coincidía'],
  ['se_malogro', 'Se malogró o se venció'],
  ['se_perdio', 'Se perdió o se lo llevaron'],
  ['uso_propio', 'Lo usamos en casa'],
  ['mal_anotado', 'Me equivoqué al anotar'],
];

/** La parte de una frase, para buscarla dentro de un texto más largo. */
export const parte = (texto: string) => new RegExp(texto.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));

// ---------------------------------------------------------------- la pantalla de encima

/** La pantalla de encima: en las hojas, la hoja y no el detalle que queda detrás. */
export function laPantalla(): TestInstance {
  const pantallas = aLaVista().filter((e) => /^RNS(Modal)?Screen$/.test(String(e.type)));
  return pantallas.at(-1) ?? screen.root!;
}

export const encima = () => within(laPantalla());

const contenido = (e: TestInstance): string =>
  e.children.map((h) => (typeof h === 'string' ? h : contenido(h))).join('');

const estiloDe = (e: TestInstance) =>
  (StyleSheet.flatten(e.props.style as never) ?? {}) as Record<string, unknown>;

/** Los textos de la pantalla de encima, en el orden en que se leen. */
export function textos(): string[] {
  const hallados: string[] = [];
  const andar = (e: TestInstance) => {
    if (estiloDe(e).display === 'none') return;
    if (e.type === 'Text') return void hallados.push(contenido(e));
    for (const hijo of e.children) if (typeof hijo !== 'string') andar(hijo);
  };
  andar(laPantalla());
  return hallados;
}

/**
 * «S/ 4.50» como tiene que verse: «S/» y su cifra con un espacio que no corta (spec 006, plan.md,
 * «Pantallas»). Las pruebas lo escriben con el espacio común.
 */
export const sinCortar = (texto: string) => texto.replace(/S\/ (?=[0-9])/g, 'S/\u00a0');

/** `valores` si se leen uno detrás del otro; si no, todo lo que se lee, para ver la falla. */
export function seguidos(...valores: string[]): string[] {
  const todos = textos();
  const estan = todos.some((_, i) => valores.every((v, j) => todos[i + j] === sinCortar(v)));
  return estan ? valores : todos;
}

/** Espera a que esos textos se lean seguidos: el valor y el rótulo de cada cuadro. */
export const seLeen = (...valores: string[]) =>
  waitFor(() => expect(seguidos(...valores)).toEqual(valores));

/** El color con el que se pinta ese texto. */
export function colorDe(texto: string | RegExp): unknown {
  for (let e: TestInstance | null = encima().getByText(texto); e; e = e.parent) {
    const { color } = estiloDe(e);
    if (color) return color;
  }
  return undefined;
}

/** Los textos en rojo de la pantalla de encima. */
export function enRojo(): string[] {
  const rojos: string[] = [];
  const andar = (e: TestInstance, color: unknown) => {
    if (estiloDe(e).display === 'none') return;
    const suyo = estiloDe(e).color ?? color;
    if (e.type === 'Text' && suyo === ROJO) return void rojos.push(contenido(e));
    for (const hijo of e.children) if (typeof hijo !== 'string') andar(hijo, suyo);
  };
  andar(laPantalla(), undefined);
  return rojos;
}

/**
 * El nombre que oye el lector de pantalla: la etiqueta o, sin ella, lo que se lee dentro. El
 * espacio que no corta se oye igual.
 */
export const nombreLeido = (e: TestInstance): string =>
  conEspacioComun(
    String(e.props['aria-label'] ?? e.props.accessibilityLabel ?? contenido(e)).trim(),
  );

/** Lo que se puede tocar en la pantalla de encima. */
export function tocablesDeEncima(): TestInstance[] {
  const pantalla = laPantalla();
  return elementosTocables().filter((e) => {
    for (let n: TestInstance | null = e; n; n = n.parent) if (n === pantalla) return true;
    return false;
  });
}

// ---------------------------------------------------------------- las hojas

const CANTIDAD = /^¿Cuánto (llegó|hay|hay de verdad)\?$/;

/** La casilla de la cantidad, se llame como se llame en esa hoja. */
export const casillaDeCantidad = () =>
  waitFor(() => {
    const halladas = encima()
      .queryAllByLabelText(CANTIDAD)
      .filter((e) => e.type === 'TextInput');
    if (halladas.length !== 1) throw new Error(`Se ven ${halladas.length} casillas de cantidad`);
    return halladas[0]!;
  });

export async function escribirCuanto(texto: string) {
  await fireEvent.changeText(await casillaDeCantidad(), texto);
}

export const cuantoEscrito = async () => (await casillaDeCantidad()).props.value as unknown;

/** El botón que guarda: «Sumar … al stock» o «Guardar…». */
export const botonDeHoja = () =>
  waitFor(() => {
    const hallados = encima().queryAllByRole('button', { name: /^(Sumar|Guardar)/ });
    if (hallados.length !== 1) {
      throw new Error(`Se ven ${hallados.length} botones de guardar, no 1`);
    }
    return hallados[0]!;
  });

export async function enviar() {
  await fireEvent.press(await botonDeHoja());
  await avanzar(300);
}

/** Del detalle a «Llegó mercadería». */
export async function abrirLlegada(servidor: Servidor, producto = PAN, lista = [producto]) {
  const app = await abrirDetalle(servidor, producto, lista);
  await tocar('Llegó más');
  await campo('¿Cuánto llegó?');
  await avanzar(300);
  return app;
}

/** Del detalle a «Corregir el stock» o, sin contar, a «Contar». */
export async function abrirCorregir(servidor: Servidor, producto = PAN, lista = [producto]) {
  const app = await abrirDetalle(servidor, producto, lista);
  await tocar(producto.contado ? 'Corregir' : 'Contar');
  await campo(producto.contado ? '¿Cuánto hay de verdad?' : '¿Cuánto hay?');
  await avanzar(300);
  return app;
}

/** Desde un detalle: vuelve a la lista y abre el de otro producto. */
export async function otroDetalle(producto: Producto) {
  await tocar('Volver');
  await fireEvent.press(await tarjeta(producto.nombre));
  await tocable('Editar producto');
}

/** «Salir» desde una pantalla con la barra, y volver a entrar. */
export async function salirYEntrar(deVuelta: string) {
  await tocar('Ajustes');
  await tocar('Salir');
  await tocar('Ya tengo cuenta');
  await llenarIngreso();
  await tocar('Ingresar');
  await screen.findByText(deVuelta);
}

// ---------------------------------------------------------------- la red y la tecla atrás

/**
 * El próximo pedido `PUT` a una dirección que tenga `trozo` llega al servidor, que hace lo suyo,
 * pero la respuesta se pierde.
 */
export function perderRespuesta(trozo: string) {
  const original = globalThis.fetch;
  globalThis.fetch = async (entrada: RequestInfo | URL, opciones?: RequestInit) => {
    const pedido = entrada instanceof Request ? entrada : new Request(entrada, opciones);
    if (pedido.method !== 'PUT' || !pedido.url.includes(trozo)) return original(pedido, opciones);
    globalThis.fetch = original;
    await original(pedido, opciones);
    throw new TypeError('Network request failed');
  };
}

/**
 * La tecla «atrás» del celular: contesta la última pantalla que la pidió y, si ninguna la
 * atiende, la siguiente. Se llama antes de abrir la app.
 */
export function teclaAtras() {
  type Oyente = Parameters<typeof BackHandler.addEventListener>[1];
  const oyentes: Oyente[] = [];
  jest.spyOn(BackHandler, 'addEventListener').mockImplementation((_, oyente) => {
    oyentes.push(oyente);
    return {
      remove: () => {
        const i = oyentes.lastIndexOf(oyente);
        if (i >= 0) oyentes.splice(i, 1);
      },
    };
  });
  return async () => {
    await act(() => {
      for (let i = oyentes.length - 1; i >= 0; i -= 1) {
        // La misma llamada que hace React Native: sin argumentos.
        const oyente = oyentes[i] as () => boolean | null | undefined;
        if (oyente()) return;
      }
    });
    await avanzar(300);
  };
}

/** El cuerpo de un pedido sin los opcionales en `null`, que valen lo mismo que no ir. */
export function sinNulos(valor: unknown): unknown {
  if (!valor || typeof valor !== 'object' || Array.isArray(valor)) return valor;
  return Object.fromEntries(
    Object.entries(valor)
      .filter(([, v]) => v !== null && v !== undefined)
      .map(([clave, v]) => [clave, sinNulos(v)]),
  );
}

export const cuerpoDe = (pedido: Pedido) => sinNulos(pedido.cuerpo);
export const idDeRuta = (pedido: Pedido) => pedido.ruta.split('/').pop()!;
