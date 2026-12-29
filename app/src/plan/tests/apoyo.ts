// Apoyo de las pruebas del plan y de «Solo ver» (spec 022). No es una prueba. Quien lo use declara los
// `jest.mock` de `expo-secure-store` y `expo-crypto`, y usa relojes simulados (`jest.useFakeTimers()` e
// `irA(HOY)` antes de tocar el servidor).
//
// Lo que estas pruebas dan por hecho, además de los textos de contrato/valores.md:
// - `verCatalogo()` dice además `soloVer`: lo último que dijo el servidor (`plan.md` no le pone nombre).
// - `permisoDe` recibe `soloVer` como cuarto dato, y sin él vale como antes.
// - `plan/usePlan.ts` da `usePlan()`, y se olvida con la sesión de las ventas, como `useMarcadas`.
// - «Mi plan» se abre en `/mi-plan`. El aviso de «Inicio» es un botón que se oye como se lee.
//
// El servidor: `servidor.vence(VENCIDA)` y `servidor.activan(RECIEN_BASICO)`; los planes, en
// `acceso/tests/plan.ts`. Todos los números y nombres son inventados.
import type { MiSuscripcion, Resultado } from '@mi-bodega/cliente';

import { avanzar, guardarSesion, type instalarServidor } from '../../acceso/tests/apoyo';
import { VENCIDA } from '../../acceso/tests/plan';
import { verCatalogo } from '../../productos/catalogo';
import { arrancar, cerrar, HOY, leido } from '../../ventas/tests/pantallas';
import { TIENDA_POR_KILO } from '../../ventas/tests/ventas';

type Servidor = ReturnType<typeof instalarServidor>;

// ---------------------------------------------------------------- lo que promete `plan.md`

/** El módulo, o qué falta. Así falla cada prueba y no todas a la vez. */
function elModulo<T>(archivo: string, pedir: () => T): T {
  try {
    return pedir();
  } catch (fallo) {
    if (String(fallo).includes('Cannot find module')) {
      throw new Error(`falta ${archivo}`, { cause: fallo });
    }
    throw fallo;
  }
}

export type PlanQueSeVe = {
  plan: MiSuscripcion | null;
  estado: 'cargando' | 'listo' | 'sin_conexion' | 'no_es_dueno';
  /** El del servidor, solo con `no_es_dueno`. */
  mensaje: string | null;
  refrescar: () => void;
};
export const usarPlan = () =>
  elModulo('app/src/plan/usePlan.ts', () =>
    jest.requireActual<{ usePlan: () => PlanQueSeVe }>('../usePlan'),
  ).usePlan;

/** Lo nuevo de `cliente/src/acceso.ts`. */
export const pedirElPlan = (url: string, token: string): Promise<Resultado<MiSuscripcion>> =>
  jest
    .requireActual<typeof import('@mi-bodega/cliente')>('@mi-bodega/cliente')
    .verSuscripcion(url, token);

/** Lo que el celular sabe de «Solo ver», en ese catálogo o en el de la app a la vista. */
export function estaEnSoloVer(catalogo: object = verCatalogo()): boolean {
  const { soloVer } = catalogo as { soloVer?: unknown };
  if (typeof soloVer !== 'boolean') throw new Error('falta `soloVer` en `verCatalogo()`');
  return soloVer;
}

// ---------------------------------------------------------------- contrato/valores.md, letra por letra

/** «Textos», «La app en «Solo ver»» y «Avisos antes de vencer». */
export const T = {
  // La tarjeta
  titulo: 'Tu bodega está en «Solo ver»',
  dueno:
    'Tu plan terminó el 6 de febrero. Puedes ver todo lo tuyo, pero no vender ni anotar. Tus datos siguen guardados.',
  duenoSinFecha:
    'Tu plan terminó. Puedes ver todo lo tuyo, pero no vender ni anotar. Tus datos siguen guardados.',
  noEsDueno: 'Por ahora no se puede vender ni anotar. Avísale al dueño.',
  verMiPlan: 'Ver mi plan',
  probar: 'Probar de nuevo',
  todaviaNo: 'Todavía no está activo.',
  conectate: 'Para saber si ya se activó, conéctate a internet.',
  // Con una venta a medias
  termina:
    'Termina esta venta. Después no se podrá empezar otra: tu bodega está en «Solo ver».',
  // Donde se apaga algo
  noSeAnota: 'En «Solo ver» no se puede anotar.',
  // «Ventas por revisar»
  marcada: 'Se hizo cuando tu bodega ya estaba en «Solo ver». Está en tus cuentas.',
  marcadaYAnulada: 'Se hizo cuando tu bodega ya estaba en «Solo ver».',
  // «Mi plan»
  miPlan: 'Mi plan',
  prueba: 'Tu prueba gratis termina el 6 de enero de 2027.',
  activa: 'Lo tienes hasta el 6 de febrero de 2027.',
  gracia:
    'Terminó el 6 de febrero de 2027. Puedes seguir vendiendo hasta el 11 de febrero de 2027.',
  soloVer:
    'Terminó el 6 de febrero de 2027. Puedes ver todo lo tuyo, pero no vender ni anotar. Tus datos siguen guardados.',
  incluye: 'Qué incluye',
  cinco: 'Hasta 5 celulares a la vez',
  uno: 'Un celular a la vez. Si entras en otro, este se cierra.',
  losDos: 'Ventas, stock, fiados, gastos, resumen y etiquetas',
  hayBasico: 'También hay plan Básico: un celular a la vez.',
  hayNegocio: 'También hay plan Negocio: hasta 5 celulares a la vez.',
  paraSeguir: 'Para seguir o cambiar de plan',
  habla: 'Habla con quien te alquila la app. Cuando lo active, tu celular se entera solo.',
  escribir: 'Escribir por WhatsApp',
  mensaje: 'Hola. Quiero hablar de mi plan de Mi Bodega.',
  paraVer: 'Necesitas internet para ver tu plan.',
  // «Ajustes»
  sinSaberlo: 'Mira hasta cuándo lo tienes',
};

/** Cualquier aviso del plan en «Inicio»: solo puede verse uno. */
export const UN_AVISO =
  /^(Tu (plan|prueba gratis) termin(a|ó)|Listo\. Tu plan es )/;

// ---------------------------------------------------------------- llegar

/** El catálogo se baja cada 30 segundos: con esto ya se supo. */
export const enterarse = () => avanzar(31_000);

/** Con la sesión guardada, la app abre en esa ruta y pasa un momento. */
export async function abrir(
  servidor: Servidor,
  ruta = '/inicio',
  lista = TIENDA_POR_KILO,
  ahora = HOY,
) {
  guardarSesion();
  servidor.productos = lista;
  const app = await arrancar(ahora, ruta);
  await avanzar(500);
  return app;
}

/** Lo mismo, con la bodega ya en «Solo ver». */
export function abrirVencida(servidor: Servidor, ruta?: string, lista = TIENDA_POR_KILO) {
  servidor.vence(VENCIDA);
  return abrir(servidor, ruta, lista);
}

/** Supo que está en «Solo ver», se cerró la app, y se abre sin internet en esa ruta. */
export async function abrirVencidaSinInternet(
  servidor: Servidor,
  ruta?: string,
  { lista = TIENDA_POR_KILO, ahora = HOY }: { lista?: typeof TIENDA_POR_KILO; ahora?: number } = {},
) {
  await abrirVencida(servidor, '/inicio', lista);
  await cerrar();
  servidor.cortado = true;
  const app = await arrancar(ahora, ruta);
  await avanzar(1000);
  return app;
}

// ---------------------------------------------------------------- leer

/** Cuántas veces se lee ese texto en la pantalla de encima. */
export const veces = (texto: string) => leido().split(texto).length - 1;
