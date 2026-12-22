// Apoyo de las pruebas de las pantallas de productos (spec 004). No es una prueba. Quien lo use
// declara los `jest.mock` de `expo-secure-store` y `expo-crypto`.
import type { Producto } from '@mi-bodega/cliente';
import { fireEvent, renderRouter, screen, waitFor } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import {
  abrirApp,
  aLaVista,
  avanzar,
  campo,
  elementosTocables,
  guardarSesion,
  type instalarServidor,
  tocable,
  tocar,
} from '../../acceso/tests/apoyo';
import { camara } from '../../tests/expo-camera';
import { cerrarApp } from './catalogo';
import { DE_LA_TABLA } from './datos';

type Servidor = ReturnType<typeof instalarServidor>;

/** plan.md, «Pantallas», y valores.md: los textos que se repiten entre archivos. */
export const TEXTO = {
  guardado: 'Listo. Guardamos tu producto.',
  vacia: 'Todavía no tienes productos.',
  vaciaDetalle: 'Escanea el primero o escríbelo.',
  sinResultados: 'No encontramos ese producto.',
  sinResultadosDetalle: 'Prueba con otra palabra o con el número del código.',
  bajando: 'Bajando tus productos…',
  // 007, CA-17: la nota dice de cuándo es la lista. La hora es la de la última bajada.
  notaSinInternet:
    /^Sin internet\. Precios y stock de (hoy|ayer|\d{1,2} de [a-z]+), \d{1,2}:\d{2}\s[ap]\.\sm\.$/,
  /** La de ahora o la de antes (sin fecha): para comprobar que no hay ninguna. */
  algunaNotaSinInternet: /^Sin internet\. /,
  perdido:
    'Tu celular perdió la lista guardada. Conéctate a internet para bajarla otra vez.',
  apunta: 'Apunta al código de barras',
  noLee: '¿No lee? Acércalo, prende la luz o escribe el número.',
  numeroMal: 'Ese número está incompleto o tiene una cifra mal. Revísalo.',
  buscando: 'Buscando…',
  noExiste: 'No está en tus productos',
  otraTienda: 'Ese código lo puso otra tienda',
  otraTiendaDetalle: 'Puede repetirse. Crea el producto y la app le pone uno.',
  noGuardado: 'No está entre los productos guardados',
  noGuardadoDetalle: 'Para buscarlo o crearlo necesitas internet.',
  aMedioBajar: 'Todavía estamos bajando tus productos. Espera un momento.',
  permiso: 'Para escanear, permite usar la cámara.',
  permisoSiempre: 'Abre los ajustes de tu celular y permite la cámara a esta app.',
  camaraFalla: 'No pudimos abrir la cámara.',
  noEncontrado: 'No encontramos ese producto en tu celular.',
  ayudaCodigo: '¿No tiene código? Déjalo vacío y la app crea uno.',
  necesitaInternet: 'Necesitas internet para guardar.',
  sinRespuesta:
    'No hay conexión con el servidor. Toca «Guardar producto» otra vez: no se va a repetir.',
};

export const escapar = (texto: string) => texto.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

// ---------------------------------------------------------------- llegar a cada pantalla

/** Con la sesión guardada y esos productos en la bodega: la lista, ya bajada. */
export async function abrirLista(servidor: Servidor, lista: Producto[] = DE_LA_TABLA) {
  guardarSesion();
  servidor.productos = lista;
  const app = await abrirApp();
  // 006: se entra por «Inicio»; la lista está en «Productos».
  await tocar('Productos');
  if (lista.length) await screen.findByText(lista[0]!.nombre);
  else await screen.findByText(TEXTO.vacia);
  return app;
}

/** Llega un enlace `mibodega://…` que abre la app en esa ruta. */
export const abrirEn = (ruta: string) => renderRouter('./src/app', { initialUrl: ruta });

export async function abrirEscaner(servidor: Servidor, lista?: Producto[]) {
  const app = await abrirLista(servidor, lista);
  await tocar('Escanear');
  await tocable('Escribir el número');
  return app;
}

export async function abrirNuevo(servidor: Servidor, lista?: Producto[]) {
  const app = await abrirLista(servidor, lista);
  await tocar('Producto nuevo');
  await campo('Código de barras');
  return app;
}

export async function abrirDetalle(servidor: Servidor, producto: Producto, lista = [producto]) {
  const app = await abrirLista(servidor, lista);
  await fireEvent.press(await tarjeta(producto.nombre));
  await tocable('Editar producto');
  return app;
}

export async function abrirEdicion(servidor: Servidor, producto: Producto, lista = [producto]) {
  const app = await abrirDetalle(servidor, producto, lista);
  await tocar('Editar producto');
  await campo('Código de barras');
  return app;
}

/** La app se cierra y se vuelve a abrir sin internet, con lo que quedó guardado. */
export async function reabrirSinInternet(servidor: Servidor) {
  await avanzar(100);
  await screen.unmount();
  await cerrarApp();
  servidor.cortado = true;
  const app = await abrirApp();
  await avanzar(1000);
  await tocar('Productos');
  await avanzar(300);
  return app;
}

// ---------------------------------------------------------------- lo que se ve y se toca

/** Las tarjetas (o la tarjeta del escáner) que nombran ese producto. */
export const tarjetas = (nombre: string) => {
  const name = new RegExp(escapar(nombre));
  return [
    ...screen.queryAllByRole('button', { name }),
    ...screen.queryAllByRole('link', { name }),
  ];
};

export const tarjeta = (nombre: string) =>
  waitFor(() => {
    const halladas = tarjetas(nombre);
    if (halladas.length !== 1) {
      throw new Error(`Se ven ${halladas.length} tarjetas de «${nombre}», no 1`);
    }
    return halladas[0]!;
  });

/**
 * 006: la tarjeta verde de «Escanear» se llama «nombre, S/ … · stock». Las líneas de la venta, que
 * van debajo, también nombran el producto.
 */
export const verdes = (nombre: string) =>
  screen.queryAllByRole('button', { name: new RegExp(`^${escapar(nombre)}, S/`) });

export const tarjetaVerde = (nombre: string) =>
  waitFor(() => {
    const halladas = verdes(nombre);
    if (halladas.length !== 1) {
      throw new Error(`Se ven ${halladas.length} tarjetas verdes de «${nombre}», no 1`);
    }
    return halladas[0]!;
  });

/** «Por unidad» o «Por kilo» del formulario, sea botón, opción o pestaña. */
export const opcion = (nombre: string) =>
  waitFor(() => {
    const halladas = [
      ...screen.queryAllByRole('radio', { name: nombre }),
      ...screen.queryAllByRole('button', { name: nombre }),
      ...screen.queryAllByRole('tab', { name: nombre }),
    ];
    if (halladas.length !== 1) throw new Error(`Se ven ${halladas.length} «${nombre}», no 1`);
    return halladas[0]!;
  });

export async function elegir(nombre: string) {
  await fireEvent.press(await opcion(nombre));
}

/** Lo que el lector de pantalla diría elegido. */
export async function elegida(nombre: string): Promise<boolean> {
  const { props } = await opcion(nombre);
  const estado = (props.accessibilityState ?? {}) as { selected?: boolean; checked?: boolean };
  return Boolean(
    estado.selected || estado.checked || props['aria-selected'] || props['aria-checked'],
  );
}

/** Salir de una casilla: en un celular llegan los dos eventos. */
export async function salirDeCasilla(etiqueta: string) {
  const casilla = await campo(etiqueta);
  const text = casilla.props.value as string;
  await fireEvent(casilla, 'blur', { nativeEvent: { text } });
  await fireEvent(casilla, 'endEditing', { nativeEvent: { text } });
}

const andar = (e: TestInstance, ver: (e: TestInstance) => void) => {
  ver(e);
  for (const hijo of e.children) if (typeof hijo !== 'string') andar(hijo, ver);
};

/** El nombre del archivo de cada dibujo de `docs/diseno/iconos/` que hay dentro. */
function dibujos(elementos: TestInstance[]): string[] {
  const hallados: string[] = [];
  for (const e of elementos) {
    if (e.type !== 'Image') continue;
    for (const fuente of [e.props.source].flat() as { testUri?: string }[]) {
      const nombre = /([a-z]+)\.webp$/.exec(fuente?.testUri ?? '')?.[1];
      if (nombre) hallados.push(nombre);
    }
  }
  return hallados;
}

export function dibujosDe(elemento: TestInstance): string[] {
  const dentro: TestInstance[] = [];
  andar(elemento, (e) => dentro.push(e));
  return dibujos(dentro);
}

export const dibujosALaVista = () => dibujos(aLaVista());

// ---------------------------------------------------------------- las barras de 10b

type Color = [number, number, number, number];

function leerColor(valor: unknown): Color | undefined {
  if (typeof valor === 'number') {
    const n = valor >>> 0;
    return [(n >>> 16) & 255, (n >>> 8) & 255, n & 255, (n >>> 24) / 255];
  }
  if (typeof valor !== 'string') return undefined;
  const v = valor.trim().toLowerCase();
  if (v === 'white') return [255, 255, 255, 1];
  if (v === 'black') return [0, 0, 0, 1];
  if (v === 'transparent' || v === 'none') return [0, 0, 0, 0];
  const hex = /^#([0-9a-f]{3}|[0-9a-f]{6}|[0-9a-f]{8})$/.exec(v)?.[1];
  if (hex) {
    const largo = hex.length === 3 ? [...hex].map((c) => c + c).join('') : hex;
    const [r, g, b, a = 255] = largo.match(/../g)!.map((p) => parseInt(p, 16));
    return [r!, g!, b!, a / 255];
  }
  const rgb = /^rgba?\(([^)]*)\)$/.exec(v)?.[1]?.split(',').map(Number);
  return rgb ? [rgb[0]!, rgb[1]!, rgb[2]!, rgb[3] ?? 1] : undefined;
}

function luminancia([r, g, b]: Color): number {
  const [a, b2, c] = [r, g, b].map((v) => {
    const x = v / 255;
    return x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * a! + 0.7152 * b2! + 0.0722 * c!;
}

/**
 * Las barras dibujadas como texto ('1' negro, '0' blanco), de la primera a la última barra
 * oscura. Se leen los `Rect` de `react-native-svg` que hay dentro de `testID="barras"`, en
 * cualquier escala; la barra más a la izquierda (la guarda) mide un módulo.
 */
export function barrasDibujadas(): string {
  const marcos = aLaVista().filter((e) => e.props.testID === 'barras');
  if (!marcos.length) throw new Error('No se ve ningún dibujo con testID="barras"');
  const rects: { x: number; ancho: number }[] = [];
  andar(marcos[0]!, (e) => {
    if (e.type !== 'RNSVGRect') return;
    const relleno = e.props.fill as { payload?: number } | undefined;
    const color = leerColor(relleno?.payload ?? 0xff000000)!;
    if (color[3] === 0 || luminancia(color) > 0.5) return;
    rects.push({ x: Number(e.props.x ?? 0), ancho: Number(e.props.width) });
  });
  rects.sort((a, b) => a.x - b.x);
  const juntos: { desde: number; hasta: number }[] = [];
  for (const { x, ancho } of rects) {
    const ultimo = juntos.at(-1);
    if (ultimo && x <= ultimo.hasta + 1e-6) ultimo.hasta = Math.max(ultimo.hasta, x + ancho);
    else juntos.push({ desde: x, hasta: x + ancho });
  }
  if (!juntos.length) throw new Error('El dibujo de las barras no tiene ningún `Rect` oscuro');
  const inicio = juntos[0]!.desde;
  const modulo = juntos[0]!.hasta - inicio;
  const enModulos = (v: number) => {
    const n = (v - inicio) / modulo;
    if (Math.abs(n - Math.round(n)) > 0.05) throw new Error(`Barra fuera de la rejilla: ${n}`);
    return Math.round(n);
  };
  let texto = '';
  for (const { desde, hasta } of juntos) {
    texto = texto.padEnd(enModulos(desde), '0').padEnd(enModulos(hasta), '1');
  }
  return texto;
}

// ---------------------------------------------------------------- contraste (RNF-09)

const estiloDe = (e: TestInstance) =>
  (StyleSheet.flatten(e.props.style as never) ?? {}) as Record<string, unknown>;

const mezclar = (arriba: Color, abajo: Color): Color => [
  arriba[0] * arriba[3] + abajo[0] * (1 - arriba[3]),
  arriba[1] * arriba[3] + abajo[1] * (1 - arriba[3]),
  arriba[2] * arriba[3] + abajo[2] * (1 - arriba[3]),
  1,
];

/** El color de fondo que pone un elemento: el suyo, o el promedio de su degradado. */
function fondoDe(e: TestInstance): Color | undefined {
  const degradado = String(e.type).includes('LinearGradient')
    ? (e.props.colors as unknown[] | undefined)?.map(leerColor)
    : undefined;
  if (degradado?.length) {
    const medio = (i: number) =>
      degradado.reduce((total, c) => total + c![i]!, 0) / degradado.length;
    return [medio(0), medio(1), medio(2), medio(3)];
  }
  return leerColor(estiloDe(e).backgroundColor);
}

const apagado = (e: TestInstance) =>
  Boolean(
    (e.props.accessibilityState as { disabled?: boolean } | undefined)?.disabled ||
      e.props['aria-disabled'],
  );

/**
 * Textos a la vista que no llegan a 4.5 contra el fondo de los elementos que los contienen. Un
 * botón apagado no cuenta.
 */
export function contrasteBajo(): string[] {
  const bajos: string[] = [];
  for (const e of aLaVista()) {
    const palabras = e.children.filter((h) => typeof h === 'string').join('');
    if (e.type !== 'TextInput' && !palabras.trim()) continue;
    const cadena: TestInstance[] = [];
    for (let n: TestInstance | null = e; n; n = n.parent) cadena.push(n);
    if (cadena.some(apagado)) continue;
    const tinta =
      cadena
        .filter((n) => n.type === 'Text' || n.type === 'TextInput')
        .map((n) => leerColor(estiloDe(n).color))
        .find(Boolean) ?? ([0, 0, 0, 1] as Color);
    let fondo: Color = [255, 255, 255, 1];
    for (const n of [...cadena].reverse()) {
      const capa = fondoDe(n);
      if (capa) fondo = mezclar(capa, fondo);
    }
    const [a, b] = [luminancia(mezclar(tinta, fondo)), luminancia(fondo)];
    const razon = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
    if (razon < 4.5) bajos.push(`${palabras || 'casilla'}: ${razon.toFixed(2)}`);
  }
  return bajos;
}

// ---------------------------------------------------------------- cámara

export const camaraEncendida = () => camara.actual !== null;

export const casillas = () =>
  elementosTocables().filter((e) => e.type === 'TextInput');
