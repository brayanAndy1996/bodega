// Apoyo de las pruebas de la spec 014: las ventas marcadas y lo que entrega un celular cerrado. No es una
// prueba. Quien lo use declara los `jest.mock` de `expo-secure-store` y `expo-crypto`, y usa relojes
// simulados (`jest.useFakeTimers()` e `irA(EL_23)` antes de tocar el servidor).
//
// Lo que estas pruebas dan por hecho, además de los textos de contrato/valores.md:
// - Las marcadas se olvidan con la sesión, como `hechas.ts` y `useVentasDelDia.ts`: tras `cerrarVentas()`
//   no queda nada en memoria, ni la hora del último pedido.
// - Tras `cerrarEntrega()` tampoco queda nada: `useEntrega` da `null` hasta que se abra otra vez.
// - «Ventas por revisar» va en una `FlatList` con `onEndReached`; cada tarjeta es un botón o enlace que se
//   oye «Venta por revisar, S/ 17.00, hoy, 10:42 a. m.» y después sus motivos.
import type {
  Motivo,
  Resultado,
  Revisadas,
  VentaMarcada,
  VentasMarcadas,
} from '@mi-bodega/cliente';

import {
  almacen,
  avanzar,
  BODEGA,
  DISPOSITIVO,
  type instalarServidor,
  TOKEN,
  token,
} from '../../acceso/tests/apoyo';
import { EL_23, SOLO_DEL_SERVIDOR } from '../../acceso/tests/celulares';
import type { MarcadaDelServidor } from '../../acceso/tests/marcadas';
import { escapar } from '../../productos/tests/pantallas';
import { GASEOSA, nombreLeido } from '../../productos/tests/stock';
import { colaDe, type EnCola, escribirVentasDeLa006, idDeVenta, ventaGuardada } from './archivos';
import { arrancar, botones, leido } from './pantallas';
import { TIENDA } from './ventas';

type Servidor = ReturnType<typeof instalarServidor>;

// ---------------------------------------------------------------- lo que promete `plan.md`

// Escrito aquí, y no tomado de cada archivo: es el contrato, y así falla cada prueba y no todas a la
// vez mientras falte algo.

/** Lo nuevo de `cliente/src/acceso.ts`. */
export const rutasDeMarcadas = () =>
  jest.requireActual<{
    ventasMarcadas: (
      url: string,
      token: string,
      despuesDe?: string,
    ) => Promise<Resultado<VentasMarcadas>>;
    revisarMarcadas: (
      url: string,
      token: string,
      hasta: number,
    ) => Promise<Resultado<Revisadas>>;
  }>('@mi-bodega/cliente');

/** Lo nuevo de `acceso/sesion.ts`. */
export type LosPases = { pasesConBodega: () => Promise<{ bodega: string; token: string }[]> };
export const losPases = () => jest.requireActual<LosPases>('../../acceso/sesion');

export type Entrega = {
  estado: 'enviando' | 'esperando' | 'al_entrar' | 'listo';
  faltan: number;
  /** Cuántas de `faltan` no salen hasta volver a entrar. */
  alEntrar: number;
  entregadas: number;
};
/** `ventas/entrega.ts`. */
export type LaEntrega = { abrirEntrega: () => Promise<void>; cerrarEntrega: () => void };
export const laEntrega = () => jest.requireActual<LaEntrega>('../entrega');
/** `ventas/useEntrega.ts`. */
export const usarEntrega = () =>
  jest.requireActual<{ useEntrega: () => Entrega | null }>('../useEntrega').useEntrega;

/** `sin_respuesta` no trae texto: lo arma la pantalla, con las nuevas que haya. */
export type AlRevisar =
  | { estado: 'listo' }
  | { estado: 'sin_respuesta' }
  | { estado: 'fallo'; mensaje: string };
export type LasMarcadas = {
  ventas: VentaMarcada[];
  nuevas: number;
  estado: 'cargando' | 'lista' | 'sin_conexion' | 'solo_dueno';
  mensaje: string | null;
  hayMas: boolean;
  masFallo: boolean;
  traerMas: () => void;
  refrescar: () => void;
  revisar: () => Promise<AlRevisar>;
};
/** `ventas/useMarcadas.ts`. */
export const usarMarcadas = () =>
  jest.requireActual<{ useMarcadas: () => LasMarcadas }>('../useMarcadas').useMarcadas;

/** Lo nuevo de `ventas/textos.ts`. */
export const elPorQue = () =>
  jest.requireActual<{ porQue: (marcada: VentaMarcada) => string[] }>('../textos').porQue;

// ---------------------------------------------------------------- contrato/valores.md, letra por letra

export const TEXTO_014 = {
  // «Inicio» y «Ventas»
  unaPorRevisar: '1 venta por revisar. Toca para verla.',
  porRevisar: (n: number) => `${n} ventas por revisar. Toca para verlas.`,
  titulo: 'Ventas por revisar',
  // La pantalla
  nuevas: 'Nuevas',
  revisadas: 'Ya las revisaste',
  yaLaRevise: 'Ya la revisé',
  yaRevise: (n: number) => `Ya revisé las ${n}`,
  guardando: 'Guardando…',
  sinRespuesta: 'No hay conexión con el servidor. Toca «Ya revisé las 3» otra vez.',
  sinRespuestaUna: 'No hay conexión con el servidor. Toca «Ya la revisé» otra vez.',
  sinRespuestaCuatro: 'No hay conexión con el servidor. Toca «Ya revisé las 4» otra vez.',
  ninguna: 'No hay ventas por revisar.',
  siLlega: 'Si una llega tarde o con algo raro, la verás aquí.',
  paraVer: 'Para ver estas ventas necesitas internet.',
  probar: 'Probar de nuevo',
  puedeHaberMas:
    'Sin internet. Puede haber más ventas por revisar. Para marcarlas necesitas internet.',
  // «Ingreso» y la bienvenida
  enviando: (n: number) => `Enviando ${n} ventas… Deja la app abierta.`,
  enviandoUna: 'Enviando 1 venta… Deja la app abierta.',
  esperando: (n: number) =>
    `Faltan enviar ${n} ventas. Se enviarán solas cuando haya internet. No borres la app.`,
  esperandoUna:
    'Falta enviar 1 venta. Se enviará sola cuando haya internet. No borres la app.',
  alEntrar: (n: number) =>
    `Faltan enviar ${n} ventas. Se enviarán cuando vuelvas a entrar. No borres la app.`,
  alEntrarUna:
    'Falta enviar 1 venta. Se enviará cuando vuelvas a entrar. No borres la app.',
  // Unas pueden salir (`solas`) y otras no (`luego`). En singular, letra por letra en la prueba.
  enviandoYOtras: (solas: number, luego: number) =>
    `Enviando ${solas} ventas… Deja la app abierta. Otras ${luego} se enviarán cuando vuelvas a entrar.`,
  esperandoYOtras: (todas: number, solas: number, luego: number) =>
    `Faltan enviar ${todas} ventas: ${solas} se enviarán solas cuando haya internet y ${luego}, cuando vuelvas a entrar. No borres la app.`,
  listo: (n: number) => `Listo. Se enviaron las ${n} ventas que faltaban.`,
  listaUna: 'Listo. Se envió la venta que faltaba.',
  noEntro: '1 venta de S/ 12.00 no entró a tus cuentas. Toca para verla.',
  noSeLeen: 'Tu celular no pudo leer algunas ventas que faltaba enviar.',
  // Ventas de otra bodega, con una sesión abierta
  deOtras: (n: number) =>
    `En este celular faltan enviar ${n} ventas de otra bodega. Se enviarán cuando alguien entre a ella. No borres la app.`,
  deOtrasUna:
    'En este celular falta enviar 1 venta de otra bodega. Se enviará cuando alguien entre a ella. No borres la app.',
  filaDeOtras: 'Ventas de otra bodega',
  // La nube de «Ajustes», mientras haya de esas
  nubeDeEsta: 'Lo de esta bodega está guardado en internet',
  loDeOtra: 'Lo de otra bodega, todavía no. No borres la app ni sus datos.',
  loDemasDeEsta:
    'Lo demás de esta bodega ya está guardado en internet. No borres la app ni sus datos hasta que se envíen.',
  // «Ventas por enviar» sin sesión, según cuántas pueden salir. Si pueden todas, el de la 007.
  salenSeisDeOcho:
    'Están guardadas en tu celular. 6 se envían solas cuando hay internet y la app está abierta. Las otras 2 se enviarán cuando vuelvas a entrar.',
  salenDosDeOcho:
    'Están guardadas en tu celular. 2 se envían solas cuando hay internet y la app está abierta. Las otras 6 se enviarán cuando vuelvas a entrar.',
  saleUnaDeDos:
    'Están guardadas en tu celular. 1 se envía sola cuando hay internet y la app está abierta. La otra se enviará cuando vuelvas a entrar.',
  ningunaSale: 'Están guardadas en tu celular. Se enviarán cuando vuelvas a entrar.',
  ningunaSaleUna: 'Está guardada en tu celular. Se enviará cuando vuelvas a entrar.',
  // «Ventas por enviar»
  yaEstaba:
    'Esta venta ya estaba en tus cuentas, con otros datos. Vale la de «Ventas»: mírala antes de anotar nada.',
  yaEstabaSinSesion: 'Esta venta ya estaba en tus cuentas, con otros datos. No la anotes otra vez.',
  verLaQueVale: 'Ver la que vale',
  yaLaVi: 'Ya la vi',
  // Cómo se llega a ella desde «Inicio», «Ajustes» e «Ingreso»
  unaYaEstaba: '1 venta ya estaba en tus cuentas. Toca para verla.',
  yaEstaban: (n: number) => `${n} ventas ya estaban en tus cuentas. Toca para verlas.`,
};

/** El aviso de las que ya estaban, para tocarlo o para ver que no está. */
export const AVISO_YA_ESTABAN = /^\d+ ventas? ya estaban? en tus cuentas/;
export const hayAvisoYaEstaban = () =>
  /\d ventas? ya estaban? en tus cuentas/.test(leido());

/** Cualquier cosa que «Ingreso» diga de las ventas de este celular. */
export const DE_LA_ENTREGA = /Enviando \d|Faltan? enviar|Listo\. Se envi|no entr(ó|aron) a tus cuentas/;

// ---------------------------------------------------------------- marcadas inventadas

/** Las horas de los ejemplos, vistas el 23 a las 10:45 a. m. */
export const enLima = (texto: string) => Date.parse(`${texto}:00-05:00`);
export const AYER_6 = enLima('2026-12-22T18:00');
export const HOY_1042 = enLima('2026-12-23T10:42');
/** El reloj adelantado 2 años. */
export const EN_2028 = enLima('2028-12-20T10:42');

export const TRAS_UN_CIERRE: Motivo = { motivo: 'tras_un_cierre', cierre: AYER_6, despues: true };
export const ANTES_DEL_CIERRE: Motivo = { ...TRAS_UN_CIERRE, despues: false };
export const HORA_CORREGIDA: Motivo = { motivo: 'hora_corregida', hora_celular: EN_2028 };
export const TOTAL_DISTINTO: Motivo = { motivo: 'total_distinto', declarado: 100 };
export const PRECIO_DISTINTO: Motivo = {
  motivo: 'precio_distinto',
  productos: [
    { nombre: 'Papa amarilla', se_vende_por: 'kilo', cobrado: 350, catalogo: 400 },
  ],
  mas: 0,
};
export const LLEGO_TRAS_CONTAR: Motivo = {
  motivo: 'llego_tras_contar',
  productos: [{ nombre: 'Leche Gloria 400 g', se_vende_por: 'unidad', cantidad: 2 }],
  mas: 0,
};
/** Uno que la app no conoce: lo agregará otra spec. */
export const DESCONOCIDO = { motivo: 'cliente_oculto' } as unknown as Motivo;

/** La marcada `n`, tal como la guarda la bodega: S/ 4.50 en efectivo, hoy a las 10:42, `version` = `n`. */
export function unaMarcada(
  n: number,
  venta: Partial<VentaMarcada['venta']> = {},
  motivos: Motivo[] = [HORA_CORREGIDA],
): MarcadaDelServidor {
  return {
    venta: {
      id: idDeVenta(n),
      hora: HOY_1042,
      primero: 'Leche Gloria 400 g',
      lineas: 1,
      medio: 'efectivo',
      total: 450,
      anulada: false,
      ...venta,
    },
    motivos,
    version: n,
  };
}
/** La misma, como la recibe la app. */
export const comoLlega = (
  { venta, motivos }: MarcadaDelServidor,
  nueva = true,
): VentaMarcada => ({ venta, motivos, nueva });

/** Las cuatro del dibujo 34, de la primera que llegó a la última: la primera ya la revisó el dueño. */
export const LAS_DEL_DIBUJO: MarcadaDelServidor[] = [
  unaMarcada(
    1,
    { primero: 'Papa amarilla', total: 230, hora: enLima('2026-12-22T10:40') },
    [PRECIO_DISTINTO],
  ),
  unaMarcada(2, { primero: 'Pan francés', total: 150 }),
  unaMarcada(3, { total: 900, hora: enLima('2026-12-23T09:00') }, [LLEGO_TRAS_CONTAR]),
  unaMarcada(
    4,
    { lineas: 4, medio: 'yape_plin', total: 1700, hora: enLima('2026-12-22T18:40') },
    [TRAS_UN_CIERRE],
  ),
];
/** Tres nuevas y una revisada. */
export function lasDelDibujo(servidor: Servidor) {
  servidor.marcadas = LAS_DEL_DIBUJO;
  servidor.revisadasHasta = 1;
}
/** Del 1 al `cuantas`, todas iguales menos su total: la `n`, de `n` soles. */
export const muchasMarcadas = (cuantas: number) =>
  Array.from({ length: cuantas }, (_, i) => unaMarcada(i + 1, { total: (i + 1) * 100 }));

/** Las tarjetas a la vista: cómo se oyen, de arriba abajo. */
export const tarjetas = () => botones(/^Venta por revisar, S\//).map(nombreLeido);
/** La de ese total. */
export const tarjetaDe = (soles: string) =>
  new RegExp(`^Venta por revisar, S/\\s${escapar(soles)},`);

// ---------------------------------------------------------------- un celular cerrado, con ventas

export const NUMERO = '900480317';
/** `[número, token, bodega]`. */
export const PASE: [string, string, string] = [NUMERO, TOKEN, BODEGA.id];
/** Como lo dejaba la app hasta la 013. */
export const PASE_ANTERIOR = [NUMERO, TOKEN];

/** Seis gaseosas, una por venta: S/ 3.00 cada una. La última, un minuto antes. */
export const SEIS = colaDe(6, GASEOSA, EL_23);
export const IDS = SEIS.map(({ id }) => id);

/** Una no aceptada de S/ 12.00: cuatro gaseosas. */
export const rechazada = (n: number, cambios: Partial<EnCola> = {}): EnCola =>
  ventaGuardada(n, 1200, [[GASEOSA, 4]], {
    hora: EL_23 - 3_600_000,
    rechazo: 'Esta venta se hizo más de 3 días después de cerrarse la sesión de este celular.',
    ...cambios,
  });

/** Una de S/ 3.00 que el servidor ya tenía con otros datos: una gaseosa. */
export const yaGuardada = (n: number, cambios: Partial<EnCola> = {}): EnCola => ({
  ...ventaGuardada(n, 300, [[GASEOSA, 1]], {
    hora: EL_23 - 3_600_000,
    rechazo: 'Esta venta ya se había guardado con otros datos. Vale la primera.',
    ...cambios,
  }),
  ...{ enCuentas: true },
});
/** La misma, ya apartada con «Ya la vi» por la app de antes. */
export const yaVista = (n: number, cambios: Partial<EnCola> = {}) =>
  yaGuardada(n, { ...cambios, anotada: true });

/**
 * Con la app cerrada: un celular al que el servidor le cerró la sesión y que ya lo sabe. Queda su pase, y
 * su cola en `ventas.db`.
 */
export function celularCerrado(
  servidor: Servidor,
  cola: EnCola[] = SEIS,
  pases: unknown[] = [PASE],
) {
  servidor.productos = TIENDA;
  almacen.set('dispositivo', DISPOSITIVO);
  almacen.set('pases', JSON.stringify(pases));
  escribirVentasDeLa006({ cola });
  servidor.cerrarEste(SOLO_DEL_SERVIDOR, TOKEN);
}

/** Un pase inventado: el del número `n`, con su bodega. */
export const unPase = (n: number, bodega: string): [string, string, string] => [
  `91122${String(n).padStart(4, '0')}`,
  token(n),
  bodega,
];
/** La bodega inventada `n`, que también usó este celular. */
export const otraBodega = (n: number) =>
  `00000000-0000-4000-b000-${String(n).padStart(12, '0')}`;
/** Una venta por enviar de S/ 3.00 de esa bodega: una gaseosa, vendida la víspera. */
export function unaDe(bodega: string, n: number, cambios: Partial<EnCola> = {}) {
  const una = ventaGuardada(n, 300, [[GASEOSA, 1]], { hora: EL_23 - 90_000_000, ...cambios });
  escribirVentasDeLa006({ cola: [una] }, bodega);
  return una.id;
}

/** Ese celular, con «Ingreso» a la vista y ya pasado un rato. */
export async function enIngreso(ahora = EL_23, ruta = '/ingreso') {
  const app = await arrancar(ahora, ruta);
  await avanzar(1000);
  return app;
}
