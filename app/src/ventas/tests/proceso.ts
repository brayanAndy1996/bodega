// La app como un proceso que puede morir (spec 006, CA-24). No es una prueba. Cada proceso tiene
// su propia copia de los módulos de la app, así que al encender otro no queda nada en memoria:
// solo lo que llegó a los archivos. No dibuja pantallas; para eso está `app.ts`.
import type { SesionAbierta } from '@mi-bodega/cliente';

import { almacen, almacenSeguro, cripto, olvidarElProceso } from '../../acceso/tests/apoyo';
import { correr, SESION } from '../../productos/tests/catalogo';
import { otroProceso } from '../../tests/expo-sqlite';
import { terminar, type Ventas } from './ventas';

/** Lo que no es de la app y no muere con ella. */
const plataforma: Record<string, unknown> = {
  react: jest.requireActual('react'),
  'react-native': jest.requireActual('react-native'),
  'expo-constants': jest.requireActual('expo-constants'),
  'expo-router': jest.requireActual('expo-router'),
  'expo-secure-store': almacenSeguro,
  'expo-crypto': cripto,
};

export type Proceso = {
  ventas: Ventas;
  /**
   * La app se cierra de golpe: pierde la memoria y lo que el archivo no llegó a confirmar. Antes
   * conviene `correr()`, para que no quede un pedido en camino.
   */
  matar: () => void;
};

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

/** Muere y se vuelve a encender. */
export async function reencender(antes: Proceso, sesion?: SesionAbierta): Promise<Proceso> {
  await correr();
  antes.matar();
  return encender(sesion);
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
