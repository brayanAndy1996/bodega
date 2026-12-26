// Apoyo de las pruebas de «Celulares con tu cuenta» y de «Ya no entran más celulares» (spec 013). No es
// una prueba. Quien lo use declara los `jest.mock` de `expo-secure-store` y `expo-crypto`, y usa
// relojes simulados (`jest.useFakeTimers()` e `irA(EL_23)` antes de tocar el servidor).
//
// Nombres para el lector de pantalla que estas pruebas dan por hechos, además de los textos de
// contrato/valores.md (plan.md, «Pantallas», y docs/diseno 32 y 33):
// - Cada fila de la lista se oye «Redmi 23053RN02A, se usó ayer, 6:15 p. m.», y su botón, «Cerrar Redmi
//   23053RN02A».
// - Al ingresar, cada celular es una opción (`radio`, o un botón) cuyo nombre empieza en el suyo, y la
//   marcada lo dice (`checked` o `selected`).
import { screen, waitFor } from 'expo-router/testing-library';
import { Dimensions, ScrollView } from 'react-native';
import type { TestInstance } from 'test-renderer';

import { escapar } from '../../productos/tests/pantallas';
import { nombreLeido, textos } from '../../productos/tests/stock';
import {
  conLetraGrande,
  desdeAbajo,
  quedaPegadoAbajo,
  tapadoPor,
  vaEnLoQueSeDesplaza,
} from '../../ventas/tests/alturas';
import { arrancar, botones, marcada, opciones, pulsar, seLee } from '../../ventas/tests/pantallas';
import { recibido } from '../../tests/expo-sqlite';
import {
  aLaVista,
  almacen,
  almacenado,
  avanzar,
  conEspacioComun,
  DISPOSITIVO,
  expuestoEnAlgunLado,
  guardarSesion,
  type instalarServidor,
  llenarIngreso,
  tocar,
} from './apoyo';
import { CINCO_AJENOS, EL_23, TRES } from './celulares';

type Servidor = ReturnType<typeof instalarServidor>;

/** contrato/valores.md, «Textos en la app», letra por letra. */
export const TEXTO_013 = {
  titulo: 'Celulares con tu cuenta',
  mira: 'Mira cuáles están abiertos',
  necesita: 'Necesita internet',
  abiertos: (cuantos: number, tope = 5) => `${cuantos} de ${tope} celulares abiertos`,
  cierraUno: 'Para entrar en otro, cierra uno.',
  unoALaVez: 'Tu plan permite usar un celular a la vez. Si entras en otro, este se cierra.',
  este: 'Este celular',
  pregunta: (nombre: string) => `¿Cerrar ${nombre}?`,
  dejara:
    'Cuando tenga internet, dejará de ver tus ventas y tus datos. Para volver a entrar pedirá el PIN.',
  // La última frase, desde la 014.
  siLeFaltan: 'Si le faltan ventas por enviar, se enviarán solas cuando tenga internet.',
  si: 'Sí, cerrar',
  no: 'No',
  cerrando: 'Cerrando…',
  quedo: (nombre: string) => `${nombre} quedó cerrado.`,
  loPerdiste: '¿Lo perdiste? Cambia también tu PIN.',
  sinRespuesta: 'No hay conexión con el servidor. Toca «Sí, cerrar» otra vez.',
  paraCerrar: 'Necesitas internet para cerrar un celular.',
  paraVer: 'Necesitas internet para ver tus celulares.',
  noEntran: 'Ya no entran más celulares',
  eligeCual: (cuantos: number) =>
    `Tu plan permite ${cuantos} celulares a la vez. Elige cuál cerrar para entrar en este.`,
  eligeUno: 'Elige un celular',
  cerrarYEntrar: 'Cerrar ese y entrar',
  entroOtro: 'Entró otro celular mientras elegías. Elige otra vez.',
  pideleAlDueno:
    'Tu bodega ya usa todos los celulares que permite su plan. Pídele al dueño que cierre uno: en su celular, en «Ajustes».',
};

/** El PIN y el número de `llenarIngreso`. */
export const PIN = '480216';
export const NUMERO = '900480317';

// ---------------------------------------------------------------- «Celulares con tu cuenta»

/** Con la sesión guardada y esos celulares, en esa ruta: por omisión, la lista. */
export async function enCelulares(servidor: Servidor, celulares = TRES, ruta = '/celulares') {
  guardarSesion();
  servidor.celulares = celulares;
  const app = await arrancar(EL_23, ruta);
  await avanzar(500);
  return app;
}

export const cerrarA = (nombre: string | null) => `Cerrar ${nombre ?? 'Celular sin nombre'}`;
/** Los nombres de los que se pueden cerrar, de arriba abajo. */
export const seCierran = () =>
  botones(/^Cerrar /).map((b) =>
    conEspacioComun(String(b.props['aria-label'] ?? b.props.accessibilityLabel)).slice(7),
  );

/** Con la pregunta abierta y ya pasados sus primeros instantes. */
export async function preguntando(nombre: string) {
  await pulsar(cerrarA(nombre));
  await seLee(TEXTO_013.pregunta(nombre));
  await avanzar(700);
}

// ---------------------------------------------------------------- «Ya no entran más celulares»

/** En «Ingreso», con esos abiertos en la bodega, el formulario lleno y ya enviado. */
export async function alTope(servidor: Servidor, celulares = CINCO_AJENOS) {
  almacen.set('dispositivo', DISPOSITIVO);
  servidor.celulares = celulares;
  const app = await arrancar(EL_23);
  await tocar('Ya tengo cuenta');
  await llenarIngreso(NUMERO, PIN);
  await pulsar('Ingresar');
  await seLee(TEXTO_013.noEntran);
  return app;
}

const comienza = (nombre: string) => new RegExp(`^${escapar(nombre)}`);
export const opcionDe = (nombre: string) =>
  waitFor(() => {
    const [una, ...otras] = opciones(comienza(nombre));
    if (!una || otras.length) throw new Error(`No hay una sola opción «${nombre}»`);
    return una;
  });
/** Los que se dicen marcados, por el comienzo de su nombre. */
export const marcados = () =>
  opciones(/^(Samsung|Redmi|Motorola|OPPO|Infinix|Celular sin nombre)/)
    .filter(marcada)
    .map((e) =>
      conEspacioComun(String(e.props['aria-label'] ?? e.props.accessibilityLabel)).split(',')[0],
    );

/** Cada lugar donde todavía está el PIN: casillas (también tapadas), textos, almacén y archivos. */
export function dondeEstaElPin(pin = PIN): string[] {
  const casillas = (screen.root?.queryAll(({ type }) => type === 'TextInput') ?? []).filter((e) =>
    String(e.props.value ?? '').includes(pin),
  );
  return [
    ...casillas.map((e) => `casilla «${String(e.props['aria-label'] ?? e.props.accessibilityLabel)}»`),
    ...expuestoEnAlgunLado(pin),
    ...[...almacenado, ...almacen.values(), ...recibido].filter((t) => t.includes(pin)),
  ];
}

// ---------------------------------------------------------------- medidas

const deSiempre = Dimensions.get('window');
/** `letra`: cuántas veces más grande la puso la persona en su celular. */
export function medir(width: number, height: number, letra = 1) {
  Dimensions.set({ window: { ...deSiempre, width, height, fontScale: letra } });
  conLetraGrande(letra);
}
export function dejarDeMedir() {
  Dimensions.set({ window: deSiempre });
  conLetraGrande(1);
}

/**
 * Anota cuándo la pantalla sube sola hasta arriba. Se llama antes de abrir la app. `limpiar()` olvida
 * lo anotado; `siSeVe(aviso)` dice si se ve aunque se haya desplazado: o no va en lo que se desplaza,
 * o la pantalla subió.
 */
export function alVolverArriba() {
  let subio = false;
  const anotar = (a?: unknown) => {
    const y = typeof a === 'object' && a !== null ? (a as { y?: number }).y : a;
    if (y === undefined || y === 0) subio = true;
  };
  jest.spyOn(ScrollView.prototype, 'scrollTo').mockImplementation(anotar);
  let antes: TestInstance[] = [];
  const desplazables = () => aLaVista().filter((e) => String(e.type) === 'RCTScrollView');
  return {
    limpiar() {
      subio = false;
      antes = desplazables();
    },
    siSeVe(aviso: TestInstance) {
      // Una lista nueva también empieza arriba.
      const esOtra = !desplazables().some((e) => antes.includes(e));
      return subio || esOtra || !vaEnLoQueSeDesplaza(aviso);
    },
  };
}

/** Los avisos (alertas) de la pantalla que nadie puede llegar a ver enteros. */
export const avisosTapados = () =>
  aLaVista()
    .filter((e) => e.props.accessibilityRole === 'alert' || e.props.role === 'alert')
    .map((e) => tapadoPor(e))
    .filter((puntos) => puntos > 0);

/** De esos, de abajo arriba, los que no quedan pegados abajo, uno encima del otro. */
export const flotan = (...elementos: TestInstance[]) =>
  elementos
    .filter((e, i) => !quedaPegadoAbajo(e, i > 0 ? desdeAbajo(elementos[i - 1]!).hasta : 0))
    .map(nombreLeido);

/** Los textos cuya hora se puede partir en dos renglones. */
export const horasPartidas = () =>
  textos().filter((texto) => /\d:\d\d [ap]\.|\d:\d\d\s[ap]\. m\./.test(texto));
