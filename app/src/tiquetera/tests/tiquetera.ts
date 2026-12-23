// Una tiquetera, el Bluetooth del celular y la app que les habla (spec 028; plan.md, «Contratos» e
// «Imprimir, por dentro»). No es una prueba. Quien lo use declara los `jest.mock` de
// `expo-secure-store` y `expo-crypto`, y usa relojes simulados.
//
// - `crearBluetooth`: el módulo `Tiquetera` falso. Cambia `bluetooth.pasa` para que falle, y mira
//   `bluetooth.envios`. No muere con la app: la tiquetera sigue ahí.
// - `encender`: la app como un proceso que puede morir, con su propia copia de cada módulo.
import type { SesionAbierta } from '@mi-bodega/cliente';
import { renderHook } from 'expo-router/testing-library';

import {
  almacen,
  almacenSeguro,
  avanzar,
  cripto,
  olvidarElProceso,
} from '../../acceso/tests/apoyo';
import { correr, SESION } from '../../productos/tests/catalogo';
import { otroProceso } from '../../tests/expo-sqlite';
import type { Falla } from '../imprimir';
import type { Tiquetera } from '../elegida';
import { CO_01, idDe } from './papeles';

export const DIRECCION = '00:11:22:33:44:55';
export const ELEGIDA: Tiquetera = {
  direccion: DIRECCION,
  nombre: 'Impresora 58',
  ancho: 32,
  letras: 1,
  siempre: false,
};
export const FALLAS: Falla[] = ['apagado', 'sin_permiso', 'olvidada', 'no_conecta', 'se_corto'];

// ---------------------------------------------------------------- el módulo falso

type Envio = {
  direccion: string;
  bytes: Uint8Array;
  plazoMs: number;
  reposoMs: number;
  desde: number;
  /** En qué quedó, o `null` si todavía no contesta. */
  salio: string | null;
};

/** Lo que tarda en conectar y escribir. */
export const TARDA = 400;

export function crearBluetooth() {
  const bluetooth = {
    /** `contesta`, una falla, `colgada` (no contesta nunca), `lanza` o `rechaza`. */
    pasa: 'contesta' as 'contesta' | Falla | 'colgada' | 'lanza' | 'rechaza',
    /** Todo lo que la app mandó a imprimir, en orden. */
    envios: [] as Envio[],
    /** Cuántos envíos llegaron a estar en curso a la vez. */
    aLaVez: 0,
    /** Suelta los que quedaron colgados, con ese resultado. */
    soltar(salio: 'enviado' | Falla) {
      colgados.splice(0).forEach((contestar) => contestar(salio));
    },
    modulo: {
      bluetooth: (): 'prendido' | 'apagado' | 'no_hay' =>
        bluetooth.pasa === 'apagado' ? 'apagado' : 'prendido',
      unidas: () =>
        Promise.resolve(
          bluetooth.pasa === 'sin_permiso'
            ? null
            : bluetooth.pasa === 'olvidada'
              ? []
              : [{ direccion: DIRECCION, nombre: 'Impresora 58', impresora: true }],
        ),
      enviar(direccion: string, bytes: Uint8Array, plazoMs: number, reposoMs: number) {
        const { pasa } = bluetooth;
        const envio: Envio = {
          direccion,
          // Una copia: después la app no puede cambiar lo que ya salió.
          bytes: Uint8Array.from(bytes),
          plazoMs,
          reposoMs,
          desde: Date.now(),
          salio: null,
        };
        bluetooth.envios.push(envio);
        const enCurso = bluetooth.envios.filter((otro) => otro.salio === null).length;
        bluetooth.aLaVez = Math.max(bluetooth.aLaVez, enCurso);
        if (pasa === 'lanza') {
          envio.salio = pasa;
          throw new Error('El módulo falló');
        }
        return new Promise<string>((listo, mal) => {
          const contestar = (salio: string) => {
            envio.salio = salio;
            if (salio === 'rechaza') mal(new Error('El módulo falló'));
            else listo(salio);
          };
          if (pasa === 'colgada') return void colgados.push(contestar);
          const bien = pasa === 'contesta';
          setTimeout(() => contestar(bien ? 'enviado' : pasa), bien ? TARDA + reposoMs : TARDA);
        });
      },
    },
  };
  const colgados: ((salio: string) => void)[] = [];
  return bluetooth;
}
export type Bluetooth = ReturnType<typeof crearBluetooth>;

// ---------------------------------------------------------------- la app

/** Lo que no es de la app y no muere con ella. */
const plataforma: Record<string, unknown> = {
  react: jest.requireActual('react'),
  'react-native': jest.requireActual('react-native'),
  'expo-constants': jest.requireActual('expo-constants'),
  'expo-router': jest.requireActual('expo-router'),
  'expo-secure-store': almacenSeguro,
  'expo-crypto': cripto,
};

type Modulos = {
  imprimir: typeof import('../imprimir');
  elegida: typeof import('../elegida');
  nativo: typeof import('../nativo');
  venta: typeof import('../venta');
  ventas: typeof import('../../ventas/ventas');
  catalogo: typeof import('../../productos/catalogo');
  sesion: typeof import('../../acceso/sesion');
};

/** Enciende la app con ese módulo, o sin él si es `null`, como en Expo Go. */
export function encender(bluetooth: Bluetooth | null) {
  const sqlite = otroProceso();
  let modulos: Modulos | undefined;
  const expo = {
    requireOptionalNativeModule: (nombre: string) =>
      nombre === 'Tiquetera' ? (bluetooth?.modulo ?? null) : null,
  };
  jest.isolateModules(() => {
    for (const [nombre, suyo] of Object.entries({
      ...plataforma,
      expo,
      'expo-sqlite': sqlite.modulo,
    })) {
      jest.doMock(nombre, () => suyo);
    }
    modulos = {
      imprimir: jest.requireActual<Modulos['imprimir']>('../imprimir'),
      elegida: jest.requireActual<Modulos['elegida']>('../elegida'),
      nativo: jest.requireActual<Modulos['nativo']>('../nativo'),
      venta: jest.requireActual<Modulos['venta']>('../venta'),
      ventas: jest.requireActual<Modulos['ventas']>('../../ventas/ventas'),
      catalogo: jest.requireActual<Modulos['catalogo']>('../../productos/catalogo'),
      sesion: jest.requireActual<Modulos['sesion']>('../../acceso/sesion'),
    };
  });
  const app = {
    ...modulos!,
    /** Lo que ve ahora una pantalla que usa `useImpresiones`. */
    async impresiones() {
      const { result, unmount } = await renderHook(() => modulos!.imprimir.useImpresiones());
      const vistas = result.current;
      await unmount();
      return vistas;
    },
    /** La tiquetera que ve una pantalla, después de leer lo guardado. */
    async tiquetera() {
      const { result, unmount } = await renderHook(() => modulos!.elegida.useTiquetera());
      await correr();
      const vista = result.current;
      await unmount();
      return vista;
    },
    /** La app se cierra de golpe: lo que estaba en memoria se pierde. */
    matar() {
      sqlite.morir();
      olvidarElProceso();
    },
  };
  return app;
}
export type App = ReturnType<typeof encender>;

/** Enciende la app con la sesión abierta: sus ventas y su catálogo, como cualquier pantalla. */
export async function encenderConSesion(bluetooth: Bluetooth, sesion: SesionAbierta = SESION) {
  almacen.set('sesion', JSON.stringify(sesion));
  const app = encender(bluetooth);
  void app.catalogo.abrirCatalogo(sesion, app.ventas.abrirVentas(sesion));
  await correr();
  return app;
}

/** Esa tiquetera ya estaba elegida. */
export const yaElegida = (cambios: Partial<Tiquetera> = {}) =>
  almacen.set('tiquetera', JSON.stringify({ ...ELEGIDA, ...cambios }));

/** La venta `n`: CO-01, pero la bodega lleva su número para saber qué papel salió. */
export const laVenta = (n: number) => ({ ...CO_01, bodega: `Venta ${n}` });

/** Una promesa y en qué va, sin esperarla. */
export function seguir(promesa: Promise<string>) {
  const toque = { promesa, salio: 'esperando' };
  promesa.then(
    (salio) => (toque.salio = salio),
    () => (toque.salio = 'lanzó'),
  );
  return toque;
}

/** Toca «Imprimir» en la venta `n`. */
export const tocarImprimir = (app: App, n: number) =>
  seguir(app.imprimir.imprimir(idDe(n), laVenta(n)));

/** De qué venta es cada papel que se mandó: «Venta 1», «Venta 2»… */
export const mandadas = ({ envios }: Bluetooth) =>
  envios.map(({ bytes }) => /Venta \d+/.exec(Buffer.from(bytes).toString('latin1'))?.[0] ?? '?');

/** Mucho después: lo que fuera a salir solo ya habría salido. */
export async function muchoDespues() {
  for (let i = 0; i < 10; i += 1) await avanzar(60_000);
}
