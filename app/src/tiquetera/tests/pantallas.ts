// Apoyo de las pruebas de las pantallas de la tiquetera (spec 028). No es una prueba. Quien lo use
// declara los `jest.mock` de `expo-secure-store`, `expo-crypto` y `expo` (con `expo.ts`), y llama a
// `preparar` antes de cada prueba y a `terminar` después.
//
// Nombres que estas pruebas dan por hechos, además de los textos de la spec y del diseño:
// - Se tocan: «Imprimir», «Imprimiendo…» (apagado y ocupado), «Ir al inicio», «Abrir el
//   Bluetooth», «Dar permiso», «Abrir los ajustes», «Imprimir una prueba», «Quitar la tiquetera»,
//   «Cambiar», «Volver», la fila «Tiquetera» de Ajustes, cada aparato por su nombre, «1», «2», «3».
// - «Angosto…» y «Ancho…» son botones u opciones que se dicen elegidos.
// - «Imprimir siempre al cobrar» es un `switch` que se dice encendido o apagado.
import { fireEvent, waitFor } from 'expo-router/testing-library';
import { Dimensions, Linking, PermissionsAndroid, Platform, StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import {
  aLaVista,
  almacen,
  avanzar,
  guardarSesion,
  prepararCelular,
} from '../../acceso/tests/apoyo';
import { abrirRuta, junto } from '../../ventas/tests/anular';
import { cerrarApp } from '../../productos/tests/catalogo';
import {
  abrirInicio,
  billete,
  confirmar,
  elegir,
  HOY,
  irACobrar,
  venderDeTodo,
} from '../../ventas/tests/pantallas';
import { CO_01_COMPLETO, irA, TIENDA_POR_KILO } from '../../ventas/tests/ventas';
import type { Tiquetera } from '../elegida';
import type { Falla } from '../imprimir';
import { puesto } from './expo';
import { imprimirEn } from './impresora';
import { type Bluetooth, crearBluetooth, ELEGIDA, yaElegida } from './tiquetera';

/** plan.md, «Pantallas» y «Si no sale»; y el diseño de P1. */
export const TEXTO = {
  noSePudo: 'No se pudo imprimir.',
  guardada: 'Tu venta ya está guardada.',
  enviado: 'Enviado a tu tiquetera. Si no salió, revisa el papel.',
  imprimiendo: 'Imprimiendo…',
  conecta: 'Conecta una para imprimir tus ventas',
  sinModulo: 'Esta app no puede imprimir.',
  sinModuloDetalle:
    'Para usar tu tiquetera, instala «Mi Bodega» con su archivo. Lo demás funciona igual.',
  sinBluetooth: 'Este celular no tiene Bluetooth.',
  faltaPermiso:
    'Para ver tu tiquetera, la app necesita un permiso. Tu celular lo llama «Dispositivos cercanos». No usa tu ubicación.',
  negado:
    'Sin ese permiso no se puede imprimir. En los ajustes, toca «Permisos», «Dispositivos cercanos» y «Permitir».',
  apagado: 'El Bluetooth de tu celular está apagado.',
  ninguna: 'Tu celular todavía no está conectado a ninguna tiquetera.',
  cual: '¿Cuál es tu tiquetera?',
  paso1: 'Prende tu tiquetera.',
  paso2:
    'Conéctala en el Bluetooth de tu celular. Si pide una clave, prueba con 0000 o 1234.',
  paso3: 'Vuelve aquí y tócala en la lista.',
  ancho: '¿Qué ancho tiene el papel?',
  siempre: 'Si está apagado, tocas «Imprimir» cuando el cliente lo pida.',
  leyenda:
    'Este papel no es boleta ni factura. Si te toca dar boleta, sigue dándola como hasta ahora.',
  noGuardo: 'Tu celular no pudo guardarlo. Toca otra vez.',
  mira: 'Mira el papel. ¿Qué número se lee mejor?',
  tieneQueDecir: 'Tiene que decir: ¿Compró maíz, piña y café?',
  raya: 'Si la raya salió partida en dos, tu papel es angosto. Si no salió nada, revisa que tenga papel; si tiene, puede que esa tiquetera no sirva con la app.',
  listo: 'Listo. Así saldrán tus papeles.',
};

/** plan.md, «Si no sale»: la falla, lo que se dice y el botón. */
export const SI_NO_SALE: [Falla, string, string | null][] = [
  ['apagado', 'Prende el Bluetooth de tu celular.', 'Abrir el Bluetooth'],
  ['sin_permiso', 'La app necesita tu permiso para usar la tiquetera.', 'Dar permiso'],
  [
    'olvidada',
    'Tu celular ya no conoce a «Impresora 58». Conéctala otra vez en el Bluetooth.',
    'Abrir el Bluetooth',
  ],
  [
    'no_conecta',
    'Revisa que la tiquetera esté prendida y cerca, y que otro celular no la esté usando.',
    null,
  ],
  [
    'se_corto',
    'Se cortó a la mitad. Revisa que esté prendida, cerca y con papel. Al imprimir otra vez sale completo.',
    null,
  ],
];
export const BOTONES_DE_FALLA = ['Abrir el Bluetooth', 'Dar permiso'];

export const CONECTAR = 'android.permission.BLUETOOTH_CONNECT';

// ---------------------------------------------------------------- el celular

/** El celular es un Android de esa versión (31 es Android 12; 34, el 14; 36, el 16). */
export function android(version: number) {
  jest.replaceProperty(Platform, 'OS', 'android');
  jest.spyOn(Platform as unknown as { Version: number }, 'Version', 'get').mockReturnValue(version);
}

/** Lo que el celular haría fuera de la app, anotado. `respuesta` es lo que contesta al permiso. */
function fueraDeLaApp(bluetooth: Bluetooth) {
  const celular = { respuesta: 'granted' as 'granted' | 'denied' | 'never_ask_again' };
  const contestar = () => {
    if (celular.respuesta === 'granted' && bluetooth.pasa === 'sin_permiso') {
      bluetooth.pasa = 'contesta';
    }
    return celular.respuesta;
  };
  // Algunos ya vienen simulados: se les borran las llamadas de la prueba anterior.
  const pedir = jest
    .spyOn(PermissionsAndroid, 'request')
    .mockClear()
    .mockImplementation(() => Promise.resolve(contestar()));
  const pedirVarios = jest
    .spyOn(PermissionsAndroid, 'requestMultiple')
    .mockClear()
    .mockImplementation((permisos) =>
      Promise.resolve(
        Object.fromEntries(permisos.map((p) => [p, contestar()])) as Awaited<
          ReturnType<typeof PermissionsAndroid.requestMultiple>
        >,
      ),
    );
  jest
    .spyOn(PermissionsAndroid, 'check')
    .mockImplementation(() => Promise.resolve(bluetooth.pasa !== 'sin_permiso'));
  const intento = jest.spyOn(Linking, 'sendIntent').mockClear().mockResolvedValue(undefined);
  const ajustes = jest.spyOn(Linking, 'openSettings').mockClear().mockResolvedValue(undefined);
  return Object.assign(celular, {
    intento,
    ajustes,
    /** Todo lo que se pidió al celular, por cualquiera de las dos formas. */
    pedidos: (): string[] => [
      ...pedir.mock.calls.map(([p]) => p as string),
      ...pedirVarios.mock.calls.flatMap(([p]) => p as string[]),
    ],
  });
}

export function preparar(version = 34) {
  jest.useFakeTimers();
  irA(HOY);
  const servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  const bluetooth = crearBluetooth();
  puesto.bluetooth = bluetooth;
  android(version);
  return { servidor, bluetooth, celular: fueraDeLaApp(bluetooth) };
}
export type Todo = ReturnType<typeof preparar>;

/** El archivo de la app, o nada si todavía no existe: así cada prueba falla por lo que mira. */
function siExiste<T>(traer: () => T): T | undefined {
  try {
    return traer();
  } catch (fallo) {
    if (String(fallo).includes('Cannot find module')) return undefined;
    throw fallo;
  }
}
const lasImpresiones = () =>
  siExiste(() => jest.requireActual<typeof import('../imprimir')>('../imprimir'));
const laElegida = () =>
  siExiste(() => jest.requireActual<typeof import('../elegida')>('../elegida'));

/**
 * Esa tiquetera ya estaba elegida (o ninguna, con `null`). Además de dejarla en el almacén se le
 * dice a la app, que puede tenerla en memoria de la prueba anterior.
 */
export async function dejarElegida(cambios: Partial<Tiquetera> | null = {}) {
  if (cambios) yaElegida(cambios);
  else almacen.delete('tiquetera');
  const guardada = laElegida()?.guardarTiquetera(cambios ? { ...ELEGIDA, ...cambios } : null);
  await avanzar(20);
  await guardada;
}

/** Cierra la app y olvida lo que la tiquetera dejó en memoria. */
export async function terminar({ bluetooth }: Todo) {
  bluetooth.pasa = 'contesta';
  bluetooth.soltar('enviado');
  await avanzar(60_000);
  // La pantalla ya la desmontó Testing Library: queda cerrar la app.
  await cerrarApp();
  lasImpresiones()?.olvidarImpresiones();
  await dejarElegida(null);
}

export function medidaDe(width: number, height: number) {
  Dimensions.set({ window: { ...Dimensions.get('window'), width, height } });
}

// ---------------------------------------------------------------- llegar

export async function irATiquetera(todo: Todo) {
  const app = await abrirRuta(todo.servidor, '/tiquetera');
  await waitFor(() => expect(app.getPathname()).toBe('/tiquetera'));
  return app;
}

/** CO-01 en «Cobrar», con S/ 20.00, sin confirmar todavía. */
export async function cobrandoCo01({ servidor }: Todo) {
  const app = await abrirInicio(servidor, TIENDA_POR_KILO);
  await venderDeTodo(...CO_01_COMPLETO);
  await irACobrar();
  await elegir(billete('S/ 20'));
  return app;
}

/** CO-01 cobrada: «Venta lista». */
export async function ventaLista(todo: Todo) {
  const app = await cobrandoCo01(todo);
  await confirmar();
  return app;
}

export { abrirRuta, guardarSesion };

// ---------------------------------------------------------------- leer

/** Algo que se lee y contiene esas palabras, partidas como se partan. */
export const seDice = (...frases: string[]) =>
  waitFor(() => {
    const todo = junto();
    for (const frase of frases) expect(todo).toContain(junto(frase));
  });

const contenido = (e: TestInstance): string =>
  e.children.map((h) => (typeof h === 'string' ? h : contenido(h))).join('');

/** El lector de pantalla lo dice solo al aparecer: aviso o zona que se anuncia. */
export function anunciado(frase: string): boolean {
  return aLaVista()
    .filter((e) => e.type === 'Text' && junto(contenido(e)).includes(junto(frase)))
    .some((e) => {
      for (let n: TestInstance | null = e; n; n = n.parent) {
        const { accessibilityLiveRegion, accessibilityRole, role } = n.props;
        if (accessibilityLiveRegion === 'polite' || accessibilityLiveRegion === 'assertive') {
          return true;
        }
        if (accessibilityRole === 'alert' || role === 'alert' || role === 'status') return true;
      }
      return false;
    });
}

/** El botón «Imprimiendo…»: apagado y ocupado. */
export function imprimiendo(boton: TestInstance) {
  const estado = (boton.props.accessibilityState ?? {}) as { disabled?: boolean; busy?: boolean };
  return { apagado: Boolean(estado.disabled), ocupado: Boolean(estado.busy) };
}

/** El alto que se le pide a un elemento. */
export function alto(e: TestInstance): number {
  const estilo = (StyleSheet.flatten(e.props.style as never) ?? {}) as {
    height?: number;
    minHeight?: number;
  };
  return Math.max(estilo.height ?? 0, estilo.minHeight ?? 0);
}

// ---------------------------------------------------------------- la llave

// Se busca por su papel y su nombre en lo que está a la vista: el `Switch` de Android no lo
// encuentra `queryAllByRole`.
const nombreDeLlave = (e: TestInstance): string =>
  (e.props.accessibilityLabel as string | undefined) ??
  (e.props['aria-label'] as string | undefined) ??
  contenido(e);

export const llave = () =>
  waitFor(() => {
    const [una, ...otras] = aLaVista().filter(
      (e) =>
        (e.props.accessibilityRole === 'switch' || e.props.role === 'switch') &&
        nombreDeLlave(e).startsWith('Imprimir siempre al cobrar'),
    );
    if (!una || otras.length) throw new Error('No se ve una llave «Imprimir siempre al cobrar»');
    return una;
  });

export function encendida({ props }: TestInstance): boolean {
  const estado = (props.accessibilityState ?? {}) as { checked?: boolean };
  return Boolean(estado.checked ?? props.on ?? props.value ?? props['aria-checked']);
}

export async function tocarLlave() {
  const esta = await llave();
  if (typeof esta.props.onValueChange === 'function') {
    await fireEvent(esta, 'valueChange', !encendida(esta));
  } else if (typeof esta.props.onChange === 'function') {
    await fireEvent(esta, 'change', { nativeEvent: { value: !encendida(esta) } });
  } else await fireEvent.press(esta);
  await avanzar(300);
}

// ---------------------------------------------------------------- el papel

/** Los renglones del papel número `n` (desde 0), como salen en una tiquetera de ese ancho. */
export function papel({ envios }: Bluetooth, n = 0, ancho: 32 | 48 = 32) {
  const envio = envios[n];
  if (!envio) throw new Error(`Salieron ${envios.length} papeles: no hay el número ${n + 1}`);
  return imprimirEn(ancho, envio.bytes).map(
    ({ texto, negrita }) => texto + (negrita ? '  [negrita]' : ''),
  );
}

/** CO-01 como sale de esta bodega y a la hora de estas pruebas (papel.md, «Papeles exactos»). */
export const PAPEL_CO_01 = [
  '        Bodega inventada  [negrita]',
  '    22/12/2026   10:42 a. m.',
  '--------------------------------',
  '1 x Leche Gloria 400 g      4.50',
  '3 x Gaseosa 500 ml          9.00',
  '0.571 kg Papa amarilla      2.00',
  '5 x Pan francés             1.50',
  '--------------------------------',
  'TOTAL                   S/ 17.00  [negrita]',
  'Pagó en efectivo           20.00',
  'Vuelto                      3.00',
  '--------------------------------',
  '    ¡Gracias por su compra!',
  '',
  '    No es boleta ni factura.',
];
