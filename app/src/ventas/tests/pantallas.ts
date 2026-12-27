// Apoyo de las pruebas de las pantallas de vender (specs 006 y 008). No es una prueba. Quien lo use
// declara los `jest.mock` de `expo-secure-store` y `expo-crypto`.
//
// Nombres para el lector de pantalla que estas pruebas dan por hechos (los del diseño de P1):
// - Cuadrícula de «Inicio»: «Agregar Huevo, S/ 0.70», y con la venta «…, van 2».
// - Tarjeta al buscar: empieza en «Agregar Leche Gloria 400 g».
// - Tarjeta verde: empieza en «Leche Gloria 400 g, S/ 4.50 · » (como la de la 004).
// - Venta actual: «Agregar uno de X», «Quitar uno de X» y, en 1, «Quitar X». La cantidad, sea
//   botón o casilla, empieza en «Cantidad de X»; el botón abre la casilla con ese mismo nombre.
import type { Producto } from '@mi-bodega/cliente';
import { act, fireEvent, screen, waitFor } from 'expo-router/testing-library';
import { Vibration } from 'react-native';
import type { TestInstance } from 'test-renderer';

import {
  abrirApp,
  avanzar,
  conEspacioComun,
  demora,
  guardarSesion,
  type instalarServidor,
  tocable,
  tocar,
} from '../../acceso/tests/apoyo';
import { cerrarApp } from '../../productos/tests/catalogo';
import { conControl, unProducto } from '../../productos/tests/datos';
import { abrirEn, escapar } from '../../productos/tests/pantallas';
import { textos } from '../../productos/tests/stock';
import { enfocar } from '../../tests/expo-camera';
import { irA, laVenta, llenar, llevar, type Pedida, sueltas, TIENDA } from './ventas';

type Servidor = ReturnType<typeof instalarServidor>;

/** Las 10:42 a. m. del 22 de diciembre en Lima. */
export const HOY = Date.parse('2026-12-22T15:42:00Z');

/** Con código puesto por la app: van en «Sin código de barras». */
export const propio = (n: number, nombre: string, cambios: Partial<Producto> = {}) =>
  unProducto(n, { nombre, codigo: conControl(`200000${String(n).padStart(6, '0')}`), ...cambios });
export const HUEVO = propio(60, 'Huevo', { precio: 70 });
export const BOLSA = propio(61, 'Bolsa chica', { precio: 20 });
/** S/ 2.37: en efectivo se cobran S/ 2.30. */
export const CARAMELO = unProducto(62, { nombre: 'Caramelo surtido', precio: 237 });

// ---------------------------------------------------------------- abrir y cerrar

/**
 * Abre la app (en esa ruta, si se da) con la hora del celular en `ahora`. El almacén tarda un
 * poco para que la hora quede puesta antes de que la app lea nada.
 */
export async function arrancar(ahora = HOY, ruta?: string) {
  demora.ms = 10;
  const app = ruta ? await abrirEn(ruta) : await abrirApp();
  irA(ahora);
  await avanzar(200);
  demora.ms = 0;
  await avanzar(300);
  return app;
}

/** Con la sesión guardada y esos productos: «Inicio», con la lista ya bajada. */
export async function abrirInicio(servidor: Servidor, lista: Producto[] = TIENDA, ahora = HOY) {
  guardarSesion();
  servidor.productos = lista;
  const app = await arrancar(ahora);
  await tocable('Ajustes');
  // La primera pantalla al entrar es «Inicio» (CA-29).
  expect(app.getPathname()).toBe('/inicio');
  return app;
}

export async function cerrar() {
  await avanzar(100);
  await screen.unmount();
  await cerrarApp();
}

export async function reiniciar(ahora = HOY) {
  await cerrar();
  return arrancar(ahora);
}

// ---------------------------------------------------------------- tocar y leer

/** El único botón o enlace cuyo nombre cumple. */
export const boton = (nombre: RegExp | string) =>
  waitFor(() => {
    const hallados = botones(nombre);
    if (hallados.length !== 1) {
      throw new Error(`Se ven ${hallados.length} botones «${String(nombre)}», no 1`);
    }
    return hallados[0]!;
  });

export const botones = (nombre: RegExp | string) => [
  ...screen.queryAllByRole('button', { name: nombre }),
  ...screen.queryAllByRole('link', { name: nombre }),
];

export async function pulsar(nombre: RegExp | string) {
  await fireEvent.press(await boton(nombre));
  await avanzar(300);
}

/** «Ver venta · S/ …», y no «Ver ventas» (009). */
export const VER_VENTA = /^Ver venta(?!s)/;
export const agregar = (nombre: string) => new RegExp(`^Agregar ${escapar(nombre)}(,|$)`);
/** La tarjeta verde del escáner. */
export const tarjetaVerde = (nombre: string) => new RegExp(`^${escapar(nombre)}, S/`);

/** Todo lo que se lee en la pantalla de encima, seguido y con espacios comunes. */
export const leido = () => textos().join(' ').replace(/\s+/g, ' ');

/** Espera a que se lea. */
export const seLee = (...trozos: string[]) =>
  waitFor(() => {
    for (const trozo of trozos) expect(leido()).toContain(trozo);
  });

/** `valores` si cada uno está en un texto y van uno detrás del otro; si no, lo que se lee. */
export function fila(...valores: string[]): string[] {
  const todos = textos().map((t) => conEspacioComun(t));
  return todos.some((_, i) => valores.every((v, j) => todos[i + j] === v)) ? valores : todos;
}

/** Los nombres de la barra de abajo, «Ajustes» aparte. */
export const BARRA = ['Inicio', 'Productos', 'Escanear', 'Fiados', 'Resumen'];

// ---------------------------------------------------------------- vender

export const venta = () => laVenta().verVentas();
/**
 * Cada línea de la venta a medias: `[nombre, cantidad]`; por kilo, `[nombre, { gramos }]` o
 * `[nombre, { monto }]`; y «Otro monto», `['Otro monto', { monto }]`.
 */
export const lineas = () =>
  sueltas(venta().lineas).map(({ nombre = 'Otro monto', cantidad, gramos, monto }) => [
    nombre,
    cantidad ?? (gramos === undefined ? { monto } : { gramos }),
  ]);

/** Arma la venta sin pasar por las pantallas. */
export async function vender(...que: [Producto, number][]) {
  await llenar(laVenta(), ...que);
  await avanzar(100);
}

/** Lo mismo con los cuatro modos: `await venderDeTodo(...COMPRA)`. */
export async function venderDeTodo(...que: Pedida[]) {
  await llevar(laVenta(), ...que);
  await avanzar(100);
}

export async function irAEscanear() {
  await tocar('Escanear');
  await tocable('Escribir el número');
  await avanzar(300);
}

/** Pasa algo más de un segundo, para que el mismo código cuente otra vez, y lo lee. */
export async function escanear({ codigo }: { codigo: string }) {
  await avanzar(1100);
  await enfocar(codigo);
  await avanzar(300);
}

export async function irAVenta() {
  await pulsar(VER_VENTA);
  await tocable('Agregar otro producto');
}

export async function irACobrar() {
  await irAVenta();
  await pulsar('Cobrar');
  await tocable('Confirmar venta');
}

export async function confirmar() {
  await pulsar('Confirmar venta');
  await seLee('Venta registrada');
}

/** Desde «Inicio»: arma esa venta y la deja en «Cobrar». */
export async function cobrando(...que: [Producto, number][]) {
  await vender(...que);
  await irACobrar();
}

/** «Justo», «S/ 20», «Efectivo»…: sea botón, opción o pestaña. */
export const opcion = (nombre: RegExp) =>
  waitFor(() => {
    const halladas = opciones(nombre);
    if (halladas.length !== 1) {
      throw new Error(`Se ven ${halladas.length} «${String(nombre)}», no 1`);
    }
    return halladas[0]!;
  });

export const opciones = (nombre: RegExp) => [
  ...screen.queryAllByRole('radio', { name: nombre }),
  ...screen.queryAllByRole('button', { name: nombre }),
  ...screen.queryAllByRole('tab', { name: nombre }),
];

export async function elegir(nombre: RegExp) {
  await fireEvent.press(await opcion(nombre));
  await avanzar(100);
}

/** Lo que el lector de pantalla diría elegido. */
export function marcada({ props }: TestInstance): boolean {
  const estado = (props.accessibilityState ?? {}) as { selected?: boolean; checked?: boolean };
  return Boolean(
    estado.selected || estado.checked || props['aria-selected'] || props['aria-checked'],
  );
}

export const EFECTIVO = /^Efectivo/;
export const YAPE_PLIN = /^Yape \/ Plin/;
export const CON_TARJETA = /^Tarjeta/;
export const JUSTO = /^Justo$/;
export const OTRO = /^Otro$/;
export const billete = (texto: string) => new RegExp(`^${escapar(texto)}$`);

/** La cantidad de esa línea en «Venta actual», como se lee o como está en su casilla. */
export function cantidadDe(nombre: string): string {
  const name = new RegExp(`^Cantidad de ${escapar(nombre)}`);
  const casilla = screen.queryAllByLabelText(name).find((e) => e.type === 'TextInput');
  if (casilla) return String(casilla.props.value);
  const venta_ = sueltas(venta().lineas).find((l) => l.nombre === nombre);
  const hallados = botones(name);
  if (hallados.length !== 1) throw new Error(`No se ve la cantidad de «${nombre}»`);
  const contenido = (e: TestInstance): string =>
    e.children.map((h) => (typeof h === 'string' ? h : contenido(h))).join('');
  const texto = contenido(hallados[0]!).trim();
  return texto || String(venta_?.cantidad);
}

export async function escribirCantidad(nombre: string, texto: string) {
  const name = new RegExp(`^Cantidad de ${escapar(nombre)}`);
  const casillas = () =>
    screen.queryAllByLabelText(name).filter((e) => e.type === 'TextInput');
  if (!casillas().length) await pulsar(name);
  const casilla = await waitFor(() => {
    const [una] = casillas();
    if (!una) throw new Error(`No hay casilla para la cantidad de «${nombre}»`);
    return una;
  });
  await fireEvent.changeText(casilla, texto);
  // En un celular, al tocar «Listo» del teclado llegan estos tres.
  for (const evento of ['submitEditing', 'blur', 'endEditing']) {
    const [sigue] = casillas();
    if (sigue) await fireEvent(sigue, evento, { nativeEvent: { text: texto } });
  }
  await avanzar(100);
}

// ---------------------------------------------------------------- la vibración

export function vibraciones() {
  const espia = jest.spyOn(Vibration, 'vibrate').mockImplementation(() => {});
  // El de React Native ya es un simulacro: trae las llamadas de las pruebas anteriores.
  espia.mockClear();
  return () => {
    const hechas = espia.mock.calls.map(([patron]) => {
      const p = [patron].flat();
      // `60` y `[0, 60]` son lo mismo: una de 60 ms.
      if (p.join() === '60' || p.join() === '0,60') return 'entró';
      return p.join() === '0,60,80,60' ? 'no entró' : `vibrate(${p.join()})`;
    });
    espia.mockClear();
    return hechas;
  };
}

// ---------------------------------------------------------------- ventas que no salen

/** Vende sin señal y deja esa venta sin poder guardarse (503) aunque vuelva. */
export async function ventaTrabada(servidor: Servidor, ...que: [Producto, number][]) {
  servidor.cortado = true;
  const antes = new Set(venta().porEnviar.map((v) => v.id));
  await vender(...que);
  await act(() => void laVenta().confirmar({ medio: 'yape_plin' }));
  await avanzar(300);
  const nueva = venta().porEnviar.find((v) => !antes.has(v.id))!;
  servidor.trabadas.add(nueva.id);
  servidor.cortado = false;
  return nueva.id;
}
