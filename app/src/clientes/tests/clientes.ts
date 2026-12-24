// Apoyo de las pruebas de clientes y fiados (specs 010 y 011). No es una prueba. Sirve con y sin
// pantallas; todos los nombres, celulares y deudas son inventados. Quien lo use declara los
// `jest.mock` de `expo-secure-store` y `expo-crypto`, y usa relojes simulados.
//
// - El servidor: `servidor.clientes = CLIENTES` y ya se bajan, se corrigen y se les fía. Lo que hace
//   otro celular: `otroCelularFia`, `otroCelularAgrega` y `otroCelularCorrige`.
// - Pagar y anular un pago: `pagos.ts`.
// - Fiar: `await confirmada(ventas, fiadoA(CARMEN))`, con `fiadoA` de `ventas/tests/ventas.ts`.
// - Un hook dentro de una pantalla vacía: `await pintar(() => usarClientes()())`.
// - Lo que quedó en el celular: `rastrosDe('Carmen', '987654321')`.
import type { Cliente, SesionAbierta } from '@mi-bodega/cliente';
import { renderRouter } from 'expo-router/testing-library';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';

import { almacen } from '../../acceso/tests/apoyo';
import type { Saldo } from '../../calculo';
import { correr, SESION } from '../../productos/tests/catalogo';
import { useCatalogo } from '../../productos/useCatalogo';
import { carpeta } from '../../tests/expo-sqlite';
import type { PorEnviar } from '../../ventas/ventas';

// Funciones, para que si falta un archivo falle cada prueba y no todas a la vez.
/** `clientes.ts` entero. */
export type Clientes = typeof import('../clientes');
export const losClientes = () => jest.requireActual<Clientes>('../clientes');
export const laDeuda = () =>
  jest.requireActual<typeof import('../../calculo/deuda')>('../../calculo/deuda');
export const usarClientes = () =>
  jest.requireActual<typeof import('../useClientes')>('../useClientes').useClientes;
export const usarCuenta = () =>
  jest.requireActual<typeof import('../useCuenta')>('../useCuenta').useCuenta;

/** Un cliente como lo entrega `useClientes`. */
export type ClienteQueSeVe = import('../useClientes').ClienteQueSeVe;
/** El mismo, con la deuda del servidor: contra ella se paga (011). */
type ConLaGuardada = ClienteQueSeVe & { deudaGuardada: Saldo };

// ---------------------------------------------------------------- personas inventadas

/** El 22 de diciembre de 2026, 10:42 a. m. en Lima. */
const HOY = Date.parse('2026-12-22T15:42:00Z');
const DIA = 86_400_000;

export const idDeCliente = (n: number) =>
  `00000000-0000-4000-b000-${String(n).padStart(12, '0')}`;

/** El cliente inventado número `n`, sin deuda ni celular y con `version` = 1000 + `n`. */
export const unCliente = (n: number, cambios: Partial<Cliente> = {}): Cliente => ({
  id: idDeCliente(n),
  nombre: `Cliente inventado ${String(n).padStart(4, '0')}`,
  celular: null,
  deuda: 0,
  ultima_vez: null,
  version: 1000 + n,
  edicion: 1,
  ...cambios,
});

/** Debe S/ 12.50, desde ayer. */
export const CARMEN = unCliente(1, {
  nombre: 'Sra. Carmen',
  celular: '987654321',
  deuda: 1250,
  ultima_vez: HOY - DIA,
});
/** Debe S/ 8.50, de hace 5 días. */
export const JULIO = unCliente(2, {
  nombre: 'Don Julio del 302',
  deuda: 850,
  ultima_vez: HOY - 5 * DIA,
});
/** Debe S/ 8.20, de hace 2 días. */
export const LUCIA = unCliente(3, {
  nombre: 'Lucía Peña',
  celular: '912345678',
  deuda: 820,
  ultima_vez: HOY - 2 * DIA,
});
/** Nunca se le ha fiado. */
export const ANGEL = unCliente(4, { nombre: 'Ángel Quispe' });
export const CLIENTES: Cliente[] = [CARMEN, JULIO, LUCIA, ANGEL];

/** Del 1 al `cuantos`, sin deuda. */
export const muchosClientes = (cuantos: number): Cliente[] =>
  Array.from({ length: cuantos }, (_, i) => unCliente(i + 1));

/** El mismo, como lo entrega `useClientes` si no tiene nada por enviar. */
export function seVeComo(cliente: Cliente, cambios: Partial<ConLaGuardada> = {}): ClienteQueSeVe {
  const deuda = laDeuda().saldo(cliente.deuda);
  const visto: ConLaGuardada = {
    id: cliente.id,
    nombre: cliente.nombre,
    celular: cliente.celular ?? null,
    deuda,
    deudaGuardada: deuda,
    ultimaVez: cliente.ultima_vez ?? null,
    edicion: cliente.edicion,
    porEnviar: [],
    ...cambios,
  };
  return visto;
}

// ---------------------------------------------------------------- en memoria

type Modulos = {
  catalogo: Pick<typeof import('../../productos/catalogo'), 'verCatalogo' | 'suscribirCatalogo'>;
  ventas: Pick<typeof import('../../ventas/ventas'), 'verVentas' | 'suscribirVentas'>;
};

/** El cliente como lo dice el servidor, según el celular. */
export const guardado = ({ catalogo }: Pick<Modulos, 'catalogo'>, { id }: { id: string }) =>
  catalogo.verCatalogo().clientes.find((c) => c.id === id);

const suyas = (porEnviar: PorEnviar[], id: string) =>
  porEnviar.filter(({ pago }) => pago.medio === 'fiado' && pago.cliente_id === id);

/** «La deuda que se ve», sumada aparte: la del servidor más cada fiado suyo por enviar. */
export const deudaVista = (modulos: Modulos, cliente: { id: string }): number | undefined => {
  const suya = guardado(modulos, cliente)?.deuda;
  return suya === undefined
    ? undefined
    : suyas(modulos.ventas.verVentas().porEnviar, cliente.id)
        .map((venta) => Number(venta.total))
        .reduce((suma, total) => suma + total, suya);
};

/**
 * Las deudas por las que pasa ese cliente desde ahora, sin repetir las seguidas. En un celular se
 * pinta apenas termina lo que se estaba haciendo: en ese momento se anota, aunque dure un instante.
 */
export function seguirDeuda(modulos: Modulos, cliente: { id: string }): () => number[] {
  const vistas = [deudaVista(modulos, cliente)];
  const anotar = () =>
    void Promise.resolve().then(() => {
      const ahora = deudaVista(modulos, cliente);
      if (ahora !== vistas.at(-1)) vistas.push(ahora);
    });
  modulos.catalogo.suscribirCatalogo(anotar);
  modulos.ventas.suscribirVentas(anotar);
  return () => vistas.filter((deuda) => deuda !== undefined);
}

// ---------------------------------------------------------------- en una pantalla

/**
 * Usa ese hook en una pantalla vacía, con el catálogo y las ventas de esa sesión, como cualquier
 * pantalla de la app. `ahora()` es lo último que entregó; `pintadas`, todo.
 */
export async function pintar<T>(usar: () => T, sesion: SesionAbierta = SESION) {
  almacen.set('sesion', JSON.stringify(sesion));
  const pintadas: T[] = [];
  function Pantalla() {
    useCatalogo();
    pintadas.push(usar());
    return null;
  }
  await renderRouter({ index: Pantalla });
  await correr();
  return { pintadas, ahora: () => pintadas.at(-1)! };
}

// ---------------------------------------------------------------- en los archivos

/**
 * Los de esos textos que aún se pueden leer en algún archivo de la app, byte por byte y sin pasar
 * por SQLite: también lo borrado que siga ahí. Mira `catalogo.db`, `ventas*.db`, sus auxiliares y
 * el almacén seguro. Dice en qué archivo.
 */
export function rastrosDe(...textos: string[]): string[] {
  const archivos = readdirSync(carpeta, { recursive: true, withFileTypes: true })
    .filter((e) => e.isFile())
    .map((e): [string, Buffer] => [e.name, readFileSync(path.join(e.parentPath, e.name))]);
  const seguro: [string, Buffer][] = [...almacen].map(([clave, valor]) => [
    clave,
    Buffer.from(valor),
  ]);
  return [...archivos, ...seguro].flatMap(([nombre, bytes]) =>
    textos.filter((texto) => bytes.includes(texto)).map((texto) => `${nombre}: ${texto}`),
  );
}
