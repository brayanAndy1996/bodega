// Lo que el servidor simulado de `apoyo.ts` sabe de celulares (spec 013, contrato/valores.md: «Entrar»,
// «Ver los celulares», «Cerrar un celular» y «Por qué se cerró»), los celulares inventados de sus
// pruebas y lo que `plan.md` promete en «Contratos». No es una prueba y no importa nada de la app.
//
// Los celulares se ponen como los clientes: `servidor.celulares = TRES`. El que tiene `este` es el de
// la app que se prueba; sin él, entrar es entrar en uno nuevo. Con `servidor.tope` de 5, el sexto
// recibe el 409. `servidor.entraUnVendedor`: la lista del 409 va vacía. `servidor.cerrarEste(mensaje)`:
// otro celular cierra este, y desde ahí su token da 401 con ese mensaje.
import type { CelularAbierto, CelularesAbiertos, Resultado, SesionAbierta } from '@mi-bodega/cliente';
import type { useRouter } from 'expo-router';

import type { Respuesta } from './apoyo';

/** valores.md, «Errores nuevos» y «Por qué se cerró». */
export const MENSAJE_CELULAR = {
  topeDeCelulares:
    'Tu bodega ya usa todos los celulares que permite su plan. Para entrar en este, hay que cerrar uno.',
  celularNoExiste: 'Ese celular ya no está en tu lista.',
  otroCelular: 'Entraron con tu cuenta desde otro celular. Tu plan permite usar uno a la vez.',
  cerradoPorElDueno: 'El dueño cerró la sesión de este celular.',
};

/** Uno que la app no puede haber escrito sola: solo lo sabe el servidor simulado. */
export const SOLO_DEL_SERVIDOR = 'Motivo inventado 7043: este celular se cerró a pedido.';

// ---------------------------------------------------------------- celulares inventados

/** Las 10:45 a. m. del 23 de diciembre de 2026 en Lima: cuando se ven los ejemplos de valores.md. */
export const EL_23 = Date.parse('2026-12-23T15:45:00Z');

const enLima = (texto: string) => Date.parse(`${texto}:00-05:00`);
export const idDeCelular = (n: number) => `00000000-0000-4000-8c00-${String(n).padStart(12, '0')}`;
const unCelular = (
  n: number,
  modelo: string | null,
  entro: string,
  usado: string,
): CelularAbierto => ({
  id: idDeCelular(n),
  modelo,
  entro: enLima(entro),
  usado: enLima(usado),
  este: false,
});

/** «Se usó hoy, 10:42 a. m.» · «Entró el 24 de noviembre». */
export const SAMSUNG = unCelular(1, 'Samsung SM-A145M', '2026-11-24T08:00', '2026-12-23T10:42');
/** «Se usó ayer, 6:15 p. m.» · «Entró el 2 de diciembre». */
export const REDMI = unCelular(2, 'Redmi 23053RN02A', '2026-12-02T11:20', '2026-12-22T18:15');
/** «Se usó ayer, 1:30 p. m.» · «Entró ayer». */
export const MOTO = unCelular(3, 'Motorola moto g54', '2026-12-22T07:10', '2026-12-22T13:30');
/** «Se usó ayer, 9:05 a. m.» · «Entró el 15 de diciembre». */
export const OPPO = unCelular(4, 'OPPO A17', '2026-12-15T19:00', '2026-12-22T09:05');
/** «Celular sin nombre» · «Se usó el 20 de diciembre, 4:40 p. m.» · «Entró el 8 de noviembre». */
export const SIN_NOMBRE = unCelular(5, null, '2026-11-08T09:30', '2026-12-20T16:40');
/** «Se usó hoy, 10:44 a. m.» · «Entró hoy». */
export const INFINIX = unCelular(6, 'Infinix', '2026-12-23T10:43', '2026-12-23T10:44');

export const este = (celular: CelularAbierto): CelularAbierto => ({ ...celular, este: true });
export const ESTE = este(SAMSUNG);
export const TRES = [ESTE, REDMI, MOTO];
/** Este y otros cuatro: 5 de 5. */
export const LLENA = [ESTE, REDMI, MOTO, OPPO, SIN_NOMBRE];
/** Cinco abiertos y ninguno es este. */
export const CINCO_AJENOS = [SAMSUNG, REDMI, MOTO, OPPO, SIN_NOMBRE];

// ---------------------------------------------------------------- lo que promete `plan.md`

// Escrito aquí, y no tomado de cada archivo: es el contrato, y así falla cada prueba y no todas a la
// vez mientras falte algo.

type Router = ReturnType<typeof useRouter>;

/** Lo nuevo de `cliente/src/acceso.ts`. */
export const rutasDeCelulares = () =>
  jest.requireActual<{
    verCelulares: (url: string, token: string) => Promise<Resultado<CelularesAbiertos>>;
    cerrarCelular: (
      url: string,
      token: string,
      id: string,
    ) => Promise<Resultado<CelularesAbiertos>>;
  }>('@mi-bodega/cliente');

/** `acceso/modelo.ts`. */
export const elModelo = () =>
  jest.requireActual<{ modeloDelCelular: () => string | undefined }>('../modelo');

/** `acceso/celulares.ts`. */
export const losTextos = () =>
  jest.requireActual<{
    nombreDe: (celular: CelularAbierto) => string;
    cuandoSeUso: (celular: CelularAbierto) => string;
    cuandoEntro: (celular: CelularAbierto) => string;
  }>('../celulares');

export type AlCerrar =
  | { estado: 'cerrado' }
  | { estado: 'no_existe' | 'fallo'; mensaje: string }
  | { estado: 'cerrada' };
export type LosCelulares = {
  lista: CelularesAbiertos | null;
  fallo: string | null;
  reintentar: () => void;
  cerrar: (id: string) => Promise<AlCerrar>;
};
/** `acceso/useCelulares.ts`. */
export const usarCelulares = () =>
  jest.requireActual<{ useCelulares: (sesion: SesionAbierta | null) => LosCelulares }>(
    '../useCelulares',
  ).useCelulares;

/** Lo que cambia en `acceso/navegacion.ts`. */
export const laNavegacion = () =>
  jest.requireActual<{
    cerradaPorElServidor: (
      router: Router,
      token: string,
      mensaje: string,
    ) => Promise<'borrada' | 'ninguna' | 'otra' | 'fallo'>;
    irPorCierre: (router: Router, mensaje: string) => void;
    irSinVuelta: (router: Router, destino: string) => void;
  }>('../navegacion');

/** `productos/recados.ts`, con el recado nuevo. */
export const losRecados = () =>
  jest.requireActual<{
    useRecado: (clave: 'cierre') => string | undefined;
    olvidarRecados: () => void;
  }>('../../productos/recados');

// ---------------------------------------------------------------- el servidor

type Almacen = {
  lista: () => CelularAbierto[];
  poner: (celulares: CelularAbierto[]) => void;
  tope: () => number;
  entraUnVendedor: () => boolean;
  /** El identificador de la sesión nueva. */
  nuevoId: () => string;
};

/** Este primero; después, del último usado al más antiguo; empatados, el que entró después. */
const enSuOrden = (celulares: CelularAbierto[]) =>
  [...celulares].sort(
    (a, b) =>
      Number(b.este) - Number(a.este) ||
      b.usado - a.usado ||
      b.entro - a.entro ||
      (a.id < b.id ? -1 : 1),
  );

export function libroDeCelulares({ lista, poner, tope, entraUnVendedor, nuevoId }: Almacen) {
  /** Todos los que alguna vez estuvieron: repetir el cierre de uno contesta lo mismo. */
  const conocidos = new Set<string>();
  const anotar = () => lista().forEach(({ id }) => conocidos.add(id));
  const abiertos = (): Respuesta => ({
    status: 200,
    cuerpo: { celulares: enSuOrden(lista()), tope: tope() } satisfies CelularesAbiertos,
  });
  const quitar = (id: string) => poner(lista().filter((c) => c.id !== id));

  return {
    ver: abiertos,
    cerrar(id: string): Respuesta {
      anotar();
      if (!conocidos.has(id)) {
        return {
          status: 404,
          cuerpo: { codigo: 'celular_no_existe', mensaje: MENSAJE_CELULAR.celularNoExiste },
        };
      }
      quitar(id);
      return abiertos();
    },
    /** `null`: entra. Con el tope lleno y sin uno que cerrar, el 409, y nada cambia. */
    entrar({ modelo, cerrar }: Record<string, string | null | undefined>): Respuesta | null {
      anotar();
      const antes = lista();
      const otros = antes.filter((c) => !c.este);
      const quedan =
        tope() === 1
          ? []
          : otros.filter((c) => entraUnVendedor() || c.id !== cerrar);
      if (tope() > 1 && quedan.length + 1 > tope() && quedan.length + 1 > antes.length) {
        return {
          status: 409,
          cuerpo: {
            codigo: 'tope_de_celulares',
            mensaje: MENSAJE_CELULAR.topeDeCelulares,
            celulares: entraUnVendedor() ? [] : enSuOrden(quedan),
          },
        };
      }
      const ahora = Date.now();
      poner([
        ...quedan,
        { id: nuevoId(), modelo: modelo ?? null, entro: ahora, usado: ahora, este: true },
      ]);
      return null;
    },
  };
}
