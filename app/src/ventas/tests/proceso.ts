// La app como un proceso que puede morir (spec 006, CA-24). No es una prueba. Cada proceso tiene
// su propia copia de los módulos de la app, así que al encender otro no queda nada en memoria:
// solo lo que llegó a los archivos. No dibuja pantallas; para eso está `app.ts`.
//
// - `encender`: solo las ventas, para lo que no depende del catálogo.
// - `encenderEntera`: las ventas y el catálogo, como al abrir la app (spec 007).
import type { SesionAbierta } from '@mi-bodega/cliente';

import { almacen, almacenSeguro, cripto, olvidarElProceso } from '../../acceso/tests/apoyo';
import { correr, SESION } from '../../productos/tests/catalogo';
import { otroProceso } from '../../tests/expo-sqlite';
import { type Clientes, losClientes } from '../../clientes/tests/clientes';
import { losPagos, type Pagos } from '../../clientes/tests/pagos';
import { type Hechas, lasHechas } from './hechas';
import { irA, terminar, type Ventas } from './ventas';

/** Lo que no es de la app y no muere con ella. */
const plataforma: Record<string, unknown> = {
  react: jest.requireActual('react'),
  'react-native': jest.requireActual('react-native'),
  'expo-constants': jest.requireActual('expo-constants'),
  'expo-router': jest.requireActual('expo-router'),
  'expo-secure-store': almacenSeguro,
  'expo-crypto': cripto,
};

/** `catalogo.ts` entero, el de un proceso aparte. */
export type CatalogoDeLaApp = typeof import('../../productos/catalogo');

export type Proceso = {
  ventas: Ventas;
  /** Abrir y anular una venta ya hecha (009). */
  hechas: Hechas;
  /** `clientes.ts` entero: crear, corregir, ordenar y buscar (010). */
  clientes: Clientes;
  /** `pagos.ts` entero: anotar y anular un pago (011). */
  pagos: Pagos;
  /** El catálogo de ese mismo proceso: el que `ventas` conoce. */
  catalogo: CatalogoDeLaApp;
  /**
   * La app se cierra de golpe: pierde la memoria y lo que el archivo no llegó a confirmar. Antes
   * conviene `correr()`, para que no quede un pedido en camino.
   */
  matar: () => void;
};

/** Se piden al encender, que es cuando salen de ese proceso. Si faltan, lanzan al usarlas. */
function deEsteProceso<T extends object>(pedir: () => T): T {
  try {
    return pedir();
  } catch (fallo) {
    return new Proxy({} as T, {
      get() {
        throw fallo;
      },
    });
  }
}

/** Enciende la app, sin abrir todavía ninguna sesión. */
export function encenderSola(): Proceso {
  const sqlite = otroProceso();
  let proceso: Proceso | undefined;
  jest.isolateModules(() => {
    for (const [nombre, suyo] of Object.entries({ ...plataforma, 'expo-sqlite': sqlite.modulo })) {
      jest.doMock(nombre, () => suyo);
    }
    proceso = {
      ventas: jest.requireActual<Ventas>('../ventas'),
      hechas: deEsteProceso(lasHechas),
      clientes: deEsteProceso(losClientes),
      pagos: deEsteProceso(losPagos),
      catalogo: jest.requireActual<CatalogoDeLaApp>('../../productos/catalogo'),
      matar() {
        sqlite.morir();
        olvidarElProceso();
      },
    };
  });
  return proceso!;
}

/** Enciende la app con esa sesión guardada y abre sus ventas. El catálogo queda sin abrir. */
export async function encender(sesion: SesionAbierta = SESION): Promise<Proceso> {
  almacen.set('sesion', JSON.stringify(sesion));
  const proceso = encenderSola();
  void proceso.ventas.abrirVentas(sesion);
  await correr();
  return proceso;
}

/**
 * Enciende la app con esa sesión guardada y abre sus ventas y su catálogo, como cualquier
 * pantalla: sigue bajando cada 30 segundos y al volver a la vista. `antes` corre con la app
 * encendida y nada abierto: sirve para mirar desde el primer instante.
 */
export async function encenderEntera(
  sesion: SesionAbierta = SESION,
  antes: (proceso: Proceso) => void = () => {},
): Promise<Proceso> {
  almacen.set('sesion', JSON.stringify(sesion));
  const proceso = encenderSola();
  antes(proceso);
  void proceso.catalogo.abrirCatalogo(sesion, proceso.ventas.abrirVentas(sesion));
  await correr();
  return proceso;
}

/** Muere y se vuelve a encender entera, a esa hora si se da. */
export async function reencenderEntera(
  antes: Proceso,
  hora?: number,
  sesion?: SesionAbierta,
): Promise<Proceso> {
  await correr();
  antes.matar();
  if (hora !== undefined) irA(hora);
  return encenderEntera(sesion);
}

/** Muere y se vuelve a encender. */
export async function reencender(antes: Proceso, sesion?: SesionAbierta): Promise<Proceso> {
  await correr();
  antes.matar();
  return encender(sesion);
}

/** Lo que hace «Salir»: se va el catálogo y lo de la persona, y la cola queda. */
export async function salirEntera(proceso: Proceso) {
  const borrado = proceso.catalogo.borrarCatalogo();
  await correr();
  await borrado;
  await salir(proceso);
}

/** Lo que hace «Salir» con las ventas: se va lo de la persona y la cola queda. */
export async function salir({ ventas }: Proceso) {
  almacen.delete('sesion');
  expect(await terminar(ventas.olvidarVentaActual())).toBeUndefined();
  ventas.cerrarVentas();
  await correr();
}

/** El servidor cerró la sesión: la venta a medias y la cola quedan, y ya no se envía nada. */
export async function sesionCerrada({ ventas }: Proceso) {
  almacen.delete('sesion');
  ventas.cerrarVentas();
  await correr();
}

/** Entra una cuenta sin cerrar la app. */
export async function entrar({ ventas }: Proceso, sesion: SesionAbierta) {
  almacen.set('sesion', JSON.stringify(sesion));
  void ventas.abrirVentas(sesion);
  await correr();
}
