// Apoyo de las pruebas de las pantallas de fiar (spec 010); las de pagar, en `pantallas-pagos.ts`. No
// es una prueba. Quien lo use declara los `jest.mock` de `expo-secure-store` y `expo-crypto`, y usa
// relojes simulados
// (`jest.useFakeTimers()` e `irA(HOY)` antes de tocar el servidor). Todos los nombres son inventados.
//
// Nombres para el lector de pantalla que estas pruebas dan por hechos, además de los textos de
// `valores.md`:
// - Cada persona, en «Cobrar», en su hoja y en «Fiados», se oye «Nombre, y lo demás de su fila»:
//   «Sra. Carmen, Ya debe S/ 12.50». En «Cobrar» la elegida se dice elegida (`checked` o `selected`).
// - «+ Cliente nuevo» de «Cobrar» y el «+» de «Fiados» se llaman «Cliente nuevo», con o sin «+».
// - La «X» de la hoja es «Cerrar», como en las otras.
// - Un movimiento de «Cuenta» se oye «Se llevó fiado, cuándo, cuánto».
import type { Cliente } from '@mi-bodega/cliente';
import { act, screen } from 'expo-router/testing-library';
import { DeviceEventEmitter, Dimensions } from 'react-native';
import type { TestInstance } from 'test-renderer';

import { avanzar, conEspacioComun, guardarSesion, type instalarServidor } from '../../acceso/tests/apoyo';
import { escapar } from '../../productos/tests/pantallas';
import { nombreLeido, textos } from '../../productos/tests/stock';
import { seEscondePor } from '../../ventas/tests/alturas';
import {
  abrirInicio,
  arrancar,
  botones,
  cerrar,
  elegir,
  HOY,
  irACobrar,
  marcada,
  opciones,
  venderDeTodo,
} from '../../ventas/tests/pantallas';
import {
  CO_01_COMPLETO,
  confirmada,
  fiadoA,
  laVenta,
  type Pedida,
  TIENDA_POR_KILO,
} from '../../ventas/tests/ventas';
import { CLIENTES } from './clientes';

type Servidor = ReturnType<typeof instalarServidor>;

/** contrato/valores.md, «Textos», letra por letra. */
export const TEXTO_010 = {
  nadie: 'Elige a quién le fías',
  buscarOtro: 'Buscar otro cliente',
  sinClientes: 'Todavía no tienes clientes. Agrega al primero.',
  deAyer: 'Sin internet. Deudas de ayer, 6:40 p. m.',
  necesita: 'Necesita internet',
  primero: 'Para agregar a tu primer cliente necesitas internet. Hoy cobra de otra forma.',
  trayendo: 'Trayendo a tus clientes…',
  noEncuentro: (texto: string) => `No encuentro a «${texto}».`,
  agregarNuevo: 'Agregar cliente nuevo',
  sinNombre: 'Escribe el nombre del cliente.',
  nombreLargo: 'Escribe el nombre del cliente con letras o números, 40 como máximo.',
  celularMal: 'Escribe un celular de 9 números que empiece en 9, o déjalo vacío.',
  nombreRepetido: (nombre: string) =>
    `Ya tienes a «${nombre}». Si es otra persona, escribe algo que la distinga, como «${nombre} del 302».`,
  celularRepetido: (nombre: string) =>
    `Ese celular ya es de «${nombre}». Si es otra persona, déjalo vacío.`,
  sinRespuesta:
    'No hay conexión con el servidor. Toca «Guardar cliente» otra vez: no se crea dos veces.',
  sinRespuestaAlCorregir:
    'No hay conexión con el servidor. Toca «Guardar cambios» otra vez.',
  paraGuardar: 'Necesitas internet para guardar un cliente.',
  verCuenta: 'Ver su cuenta',
  fiadosVacia: 'Todavía no tienes clientes. Cuando le fíes a alguien, lo verás aquí.',
  sinLista: 'Para ver tus fiados necesitas internet la primera vez.',
  movimientosSinInternet: 'Para ver sus movimientos necesitas internet.',
  sinMovimientos: 'Todavía no le has fiado.',
  noExiste: 'Ese cliente no está en tu bodega.',
  /** Hasta la 010. Desde la 011 un fiado se anula y esta frase no sale. */
  noSeAnula: 'Una venta fiada todavía no se puede anular. Anótalo en tu cuaderno.',
};

/** Las 6:40 p. m. del 21 de diciembre en Lima: la víspera de `HOY`. */
export const AYER = Date.parse('2026-12-21T23:40:00Z');

// ---------------------------------------------------------------- lo que se toca

export const FIADO = /^Fiado/;
export const CLIENTE_NUEVO = /^(\+\s)?Cliente nuevo$/;
export const NOMBRE = '¿Cómo se llama?';
export const CELULAR = 'Celular (opcional)';
export const BUSCAR_CLIENTE = 'Buscar cliente';

/** La fila de esa persona, y no la de otra que se llame parecido. */
export const persona = (nombre: string) => new RegExp(`^${escapar(nombre)},`);

/** Las personas que se pueden tocar, como se oyen, de arriba abajo. */
export const filas = (): string[] => {
  const name = /,.*(debe|deuda|vez|hace\s\d|al día|a favor)/i;
  return [...opciones(name), ...screen.queryAllByRole('link', { name })].map(nombreLeido);
};
/** Solo sus nombres. */
export const quienes = () => filas().map((fila) => fila.slice(0, fila.indexOf(',')));
/** Los nombres de quienes se dicen elegidos. */
export const elegidos = () =>
  opciones(/,.*(debe|deuda|a favor)/i).filter(marcada).map((e) => nombreLeido(e).split(',')[0]);

/** Los medios de pago que se dicen elegidos. */
export const medioElegido = () =>
  opciones(/^(Efectivo|Yape \/ Plin|Tarjeta|Fiado)/).filter(marcada).map(nombreLeido);

// ---------------------------------------------------------------- llegar

/** CO-01, S/ 17.00, en «Cobrar» y todavía en efectivo. */
export async function cobrandoCo01(servidor: Servidor, clientes: Cliente[] = CLIENTES) {
  servidor.clientes = clientes;
  const app = await abrirInicio(servidor, TIENDA_POR_KILO);
  await venderDeTodo(...CO_01_COMPLETO);
  await irACobrar();
  return app;
}

/** Lo mismo, ya con «Fiado». */
export async function fiandoCo01(servidor: Servidor, clientes?: Cliente[]) {
  const app = await cobrandoCo01(servidor, clientes);
  await elegir(FIADO);
  return app;
}

/** Con la sesión guardada y esos clientes, abre en esa ruta con la lista ya bajada. */
export async function abrirEn(servidor: Servidor, ruta: string, clientes: Cliente[] = CLIENTES) {
  guardarSesion();
  servidor.productos = TIENDA_POR_KILO;
  if (servidor.clientes.length === 0) servidor.clientes = clientes;
  const app = await arrancar(HOY, ruta);
  await avanzar(500);
  return app;
}

/**
 * Un celular que bajó todo ayer a las 6:40 p. m. y hoy se abre sin internet en esa ruta.
 */
export async function sinInternetDesdeAyer(
  servidor: Servidor,
  { ruta, clientes = CLIENTES }: { ruta?: string; clientes?: Cliente[] } = {},
) {
  guardarSesion();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = clientes;
  await arrancar(AYER);
  await avanzar(500);
  await cerrar();
  servidor.cortado = true;
  const app = await arrancar(HOY, ruta);
  await avanzar(1000);
  return app;
}

export async function vuelveLaSenal(servidor: Servidor) {
  servidor.cortado = false;
  await avanzar(31_000);
}

/** Le fía eso a esa persona sin pasar por las pantallas. Devuelve la venta. */
export async function fiar(cliente: { id: string }, ...pedidas: Pedida[]) {
  await venderDeTodo(...pedidas);
  const id = await confirmada(laVenta(), fiadoA(cliente));
  await avanzar(100);
  return id;
}

// ---------------------------------------------------------------- medidas

const deSiempre = Dimensions.get('window');
export const medirDe = (width: number, height: number) =>
  Dimensions.set({ window: { ...deSiempre, width, height } });
export const medidasDeSiempre = () => Dimensions.set({ window: deSiempre });

/** Sale el teclado: le quita eso a la pantalla. */
export async function saleElTeclado(teclado = 240) {
  const { width, height } = Dimensions.get('window');
  await act(() => {
    Dimensions.set({ window: { ...deSiempre, width, height: height - teclado } });
    DeviceEventEmitter.emit('keyboardDidShow', {
      endCoordinates: { screenX: 0, screenY: height - teclado, width, height: teclado },
    });
  });
  await avanzar(300);
}

/** Los que no se ven enteros sin desplazar, con cuántos puntos les faltan. */
export const escondidos = (...elementos: TestInstance[]) =>
  elementos
    .map((e) => `${conEspacioComun(nombreLeido(e))}: ${seEscondePor(e)}`)
    .filter((sobra) => !sobra.endsWith(': 0'));

/** Los textos con una hora que podría partirse en dos renglones: «6:40 p. m.» con espacios comunes. */
export const horasQueSeCortan = () =>
  textos().filter((texto) => /\d:\d\d [ap]\.|\d:\d\d\s[ap]\. m\./.test(texto));

/** Lo que dice la dirección de la pantalla, con su consulta. */
export const direccion = (app: { getPathnameWithParams(): string }) =>
  decodeURIComponent(app.getPathnameWithParams());

export const hay = (nombre: RegExp | string) => botones(nombre).length;
