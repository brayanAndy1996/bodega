// Apoyo de las pruebas de las pantallas sin señal (spec 007). No es una prueba. Quien lo use
// declara los `jest.mock` de `expo-secure-store` y `expo-crypto`.
//
// Los celulares «con historia» se escriben con la app cerrada: la lista, desde cuándo no hay
// internet, la venta a medias y la cola. Los textos son los de plan.md, «Pantallas».
import type { Producto } from '@mi-bodega/cliente';
import { screen } from 'expo-router/testing-library';

import { guardarSesion, type instalarServidor, avanzar } from '../../acceso/tests/apoyo';
import { escribirCatalogoAnterior } from '../../productos/tests/catalogo';
import { DIA, escribirConexion, type Horas, HORA, LUNES } from '../../productos/tests/conexion';
import { colaDe, type EnCola, escribirVentasDeLa006, idDeVenta, ventaGuardada } from './archivos';
import { arrancar, BOLSA, botones, HUEVO, leido } from './pantallas';
import {
  comoSeGuardan,
  efectivo,
  GASEOSA,
  LECHE,
  lineaDeLa006,
  PAN,
  type Pedida,
  TARJETA,
  TIENDA,
  VELA,
  YAPE,
} from './ventas';

type Servidor = ReturnType<typeof instalarServidor>;

export { colaDe, DIA, HORA, idDeVenta, LUNES, ventaGuardada };

/** `HUEVO` y `BOLSA` van en la cuadrícula de «Inicio»: se venden con un toque. */
export const LISTA = [...TIENDA, HUEVO, BOLSA];

/** Los límites de CA-9, contados desde el lunes 21 a las 4:15 p. m. */
export const A_LAS_48 = LUNES + 48 * HORA;
export const A_LAS_72 = LUNES + 72 * HORA;
/** El miércoles 23, pasadas las 48 horas; y el jueves 24, pasadas las 72. */
export const DOS_DIAS = A_LAS_48 + HORA;
export const TRES_DIAS = A_LAS_72 + 60_000;

export const TEXTO_007 = {
  sinVentas: 'Sin internet. Puedes seguir vendiendo: las ventas se guardan en tu celular.',
  seguir: 'Sin internet. Puedes seguir vendiendo.',
  termina: 'Termina esta venta. Para empezar otra, conéctate a internet.',
  dosDias: (cuando: string) =>
    `Llevas 2 días sin internet. Tienes hasta ${cuando}, 4:15 p. m., para conectarte. Después no podrás empezar otra venta.`,
  tituloDias: 'Conéctate para seguir vendiendo',
  textoDias: 'Llevas 3 días sin internet. Tus ventas están guardadas en tu celular.',
  tituloReloj: 'La hora de tu celular cambió',
  textoReloj:
    'Está más atrasada que antes. Ponla bien, o conéctate a internet, para seguir vendiendo. Tus ventas están guardadas.',
  todaviaNo: 'Todavía no hay conexión. Prende los datos o acércate a un wifi.',
  guardadas:
    'Están guardadas en tu celular. Se envían solas cuando hay internet y la app está abierta.',
  noBorres: 'No borres la app ni sus datos: estas ventas se perderían.',
  noTodas: 'No todas entraron. La app sigue probando sola.',
  trabada: 'El servidor todavía no pudo recibirla. La app sigue probando.',
  avisale: 'Avísale a quien te alquila la app.',
  vacia: 'No falta enviar ninguna venta.',
  anotadas: 'Anotadas aparte',
  tampoco:
    'Tampoco entró esta vez. Anótala en tu cuaderno y toca «Ya la anoté».',
  pregunta: '¿Ya está en tu cuaderno?',
  noPudoAnotar: 'Tu celular no pudo guardarlo. Toca otra vez.',
  necesitaGuardar: 'Necesitas internet para guardar.',
  necesitaSalir: 'Necesitas internet para salir',
  necesitaPin: 'Necesitas internet para cambiar tu PIN.',
  necesitaEntrar: 'Para entrar necesitas internet.',
  necesitaCrear: 'Para crear tu cuenta necesitas internet.',
  loDemas:
    'Lo demás ya está guardado en internet. No borres la app ni sus datos hasta que se envíen.',
  noEntraron: 'Ventas que no entraron a tus cuentas',
  guardada:
    'Guardada en tu celular. Se enviará sola cuando haya internet y la app esté abierta.',
  noPuede:
    'Tu celular no puede guardar la venta. Quizá está lleno: borra fotos o videos y toca «Confirmar venta» otra vez. Si no puedes, anótala en tu cuaderno.',
  noPudoGuardar: 'Tu celular no pudo guardar la venta. Toca «Confirmar venta» otra vez.',
};

/** Cualquiera de las notas de conexión de «Inicio»: solo puede verse una. */
export const NOTAS_DE_CONEXION = [
  /Termina esta venta\./,
  /Llevas \d+ días sin internet\. Tienes hasta/,
  /Sin internet\. Puedes seguir vendiendo/,
  /Deja la app abierta hasta que terminen\./,
  /Faltan? enviar \d+ ventas?\. La app sigue probando\./,
];
export const notasDeConexion = () => NOTAS_DE_CONEXION.filter((n) => n.test(leido())).length;

export type Historia = {
  lista?: Producto[];
  /** Lo que queda anotado de la conexión; `null`: nada, como quien viene de la 006. */
  conexion?: (Pick<Horas, 'contacto'> & Partial<Horas>) | null;
  cola?: EnCola[];
  /**
   * La venta a medias: de cuándo es su último cambio y qué lleva. Con solo unidades queda como la
   * dejaba la 006; con algo por kilo u «Otro monto», como la deja la 008.
   */
  aMedias?: { cambio: number; lineas?: Pedida[] };
};

function comoQuedaron(pedidas: Pedida[]): object[] {
  const porUnidad = pedidas.filter((p): p is [Producto, number] => typeof p[0] === 'object');
  return porUnidad.length === pedidas.length
    ? porUnidad.map(([producto, cantidad]) => lineaDeLa006(producto, cantidad))
    : comoSeGuardan(...pedidas);
}

/** Con la sesión guardada y la app cerrada, deja esa historia en el celular. */
export function prepararHistoria(servidor: Servidor, historia: Historia = {}) {
  const { lista = LISTA, conexion = { contacto: LUNES }, cola, aMedias } = historia;
  guardarSesion();
  servidor.productos = lista;
  escribirCatalogoAnterior(lista);
  if (conexion) escribirConexion(conexion);
  escribirVentasDeLa006({
    cola,
    actual: aMedias && {
      id: idDeVenta(900),
      lineas: comoQuedaron(aMedias.lineas ?? [[LECHE, 1]]),
      cambio: aMedias.cambio,
    },
  });
}

/** Abre la app sin internet a esa hora, con esa historia, y deja fallar el primer intento. */
export async function sinSenal(
  servidor: Servidor,
  ahora: number,
  historia: Historia = {},
  ruta?: string,
) {
  prepararHistoria(servidor, historia);
  servidor.cortado = true;
  const app = await arrancar(ahora, ruta);
  await avanzar(1000);
  return app;
}

/** Igual, con internet. */
export async function conSenal(
  servidor: Servidor,
  ahora: number,
  historia: Historia = {},
  ruta?: string,
) {
  prepararHistoria(servidor, historia);
  const app = await arrancar(ahora, ruta);
  await avanzar(1000);
  return app;
}

export async function vuelveLaSenal(servidor: Servidor) {
  servidor.cortado = false;
  await avanzar(31_000);
}

/**
 * Las tres ventas de CA-1: S/ 17.00 por Yape, S/ 4.50 en efectivo y S/ 24.00 con tarjeta, de la
 * más antigua a la más nueva. La última es de hace 70 segundos.
 */
export function tresVentas(ahora: number): EnCola[] {
  return [
    ventaGuardada(1, 1700, [[LECHE, 2], [GASEOSA, 2], [VELA, 2]], {
      hora: ahora - 180_000,
      pago: YAPE,
    }),
    ventaGuardada(2, 450, [[LECHE, 1]], { hora: ahora - 120_000, pago: efectivo(450) }),
    ventaGuardada(3, 2400, [[GASEOSA, 8]], { hora: ahora - 70_000, pago: TARJETA }),
  ];
}

export const NO_ENCONTRADO = 'Ese producto ya no está en tu bodega.';

/** Una no aceptada de S/ 12.00: 3 gaseosas y 10 panes, en efectivo. */
export const noAceptada = (n: number, ahora: number, cambios: Partial<EnCola> = {}) =>
  ventaGuardada(n, 1200, [[GASEOSA, 3], [PAN, 10]], {
    hora: ahora - 3_600_000,
    pago: efectivo(1200),
    rechazo: NO_ENCONTRADO,
    ...cambios,
  });

/** La misma, ya anotada en el cuaderno (plan.md, «La cola»: va dentro de `datos`). */
export const anotada = (n: number, ahora: number) =>
  noAceptada(n, ahora, { anotada: true });

/** Si ese botón está a la vista y apagado para el lector de pantalla. */
export function apagado(nombre: string): boolean {
  const [boton, ...otros] = botones(nombre);
  if (!boton || otros.length) throw new Error(`No hay un solo botón «${nombre}»`);
  const estado = (boton.props.accessibilityState ?? {}) as { disabled?: boolean };
  return Boolean(estado.disabled || boton.props['aria-disabled']);
}

/** En qué puesto se lee cada trozo; sirve para ver el orden. -1: no está. */
export const puestos = (...trozos: string[]) => {
  const todo = leido();
  return trozos.map((t) => todo.indexOf(t));
};

/** Los trozos están todos y en ese orden. */
export function enOrden(...trozos: string[]) {
  const donde = puestos(...trozos);
  expect(donde.filter((d) => d < 0)).toEqual([]);
  expect(donde).toEqual([...donde].sort((a, b) => a - b));
}

export const hayCasilla = (etiqueta: string) => screen.queryAllByLabelText(etiqueta).length;
