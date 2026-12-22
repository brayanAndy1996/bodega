// La regla de los 3 días y la del reloj (spec 007, CA-9, CA-11, CA-14 y CA-15; plan.md, «Valores
// exactos», «Permiso»). Solo la función: con la app y los archivos, `tres-dias.test.ts`.
import { DIA, HORA, LUNES, MINUTO, SEGUNDO } from '../productos/tests/conexion';

/** Con una función, para que si falta el archivo falle cada prueba y no todas a la vez. */
const permisoDe: typeof import('./permiso').permisoDe = (...datos) =>
  jest.requireActual<typeof import('./permiso')>('./permiso').permisoDe(...datos);

/** Una hora de Lima, sin usar la zona de esta máquina. */
const lima = (texto: string) => Date.parse(`${texto}-05:00`);

const PUEDE = { estado: 'puede', hasta: null };
/** El jueves 24 a las 4:15 p. m.: 72 horas después del lunes 21 a la misma hora. */
const HASTA_EL_JUEVES = { estado: 'puede', hasta: lima('2026-12-24T16:15:00.000') };
const SIN_CONTACTO = { estado: 'sin_contacto' };
const RELOJ = { estado: 'reloj' };

/** Último contacto el lunes, y lo último que se vio del reloj: si no se dice, lo mismo. */
const desdeElLunes = (visto = LUNES) => ({ lista: LUNES, contacto: LUNES, visto });

describe('CA-9 · sin internet desde el lunes 21 a las 4:15 p. m.', () => {
  it.each<[string, string, object]>([
    ['en ese momento', '2026-12-21T16:15:00.000', PUEDE],
    ['un día después', '2026-12-22T16:15:00.000', PUEDE],
    ['a las 47:59:59', '2026-12-23T16:14:59.000', PUEDE],
    ['un instante antes de las 48 horas', '2026-12-23T16:14:59.999', PUEDE],
    ['a las 48:00:00', '2026-12-23T16:15:00.000', HASTA_EL_JUEVES],
    ['a las 48:00:01', '2026-12-23T16:15:01.000', HASTA_EL_JUEVES],
    ['justo antes de la medianoche de Lima', '2026-12-23T23:59:59.999', HASTA_EL_JUEVES],
    ['a la medianoche de Lima', '2026-12-24T00:00:00.000', HASTA_EL_JUEVES],
    ['a las 71:59:59', '2026-12-24T16:14:59.000', HASTA_EL_JUEVES],
    ['un instante antes de las 72 horas', '2026-12-24T16:14:59.999', HASTA_EL_JUEVES],
    ['a las 72:00:00', '2026-12-24T16:15:00.000', SIN_CONTACTO],
    ['a las 72:00:01', '2026-12-24T16:15:01.000', SIN_CONTACTO],
    ['a la medianoche siguiente', '2026-12-25T00:00:00.000', SIN_CONTACTO],
    ['diez días después', '2026-12-31T16:15:00.000', SIN_CONTACTO],
  ])('%s', (_, ahora, esperado) => {
    // La app lo fue viendo: el reloj nunca retrocede.
    expect(permisoDe(desdeElLunes(lima(ahora)), true, lima(ahora))).toEqual(esperado);
    // Y si estuvo cerrada desde entonces, da lo mismo.
    expect(permisoDe(desdeElLunes(), true, lima(ahora))).toEqual(esperado);
  });

  it('cuenta desde el contacto y no desde la lista', () => {
    const ahora = LUNES + 50 * HORA;
    expect(permisoDe({ ...desdeElLunes(), lista: null }, true, ahora)).toEqual(HASTA_EL_JUEVES);
    expect(permisoDe({ ...desdeElLunes(), lista: LUNES - 30 * DIA }, true, ahora)).toEqual(
      HASTA_EL_JUEVES,
    );
  });
});

describe('CA-14 · el reloj hacia atrás, sin internet', () => {
  const VISTO = LUNES + 5 * HORA;

  it.each<[string, number, number, object]>([
    ['1 minuto', VISTO, VISTO - MINUTO, PUEDE],
    ['9:59', VISTO, VISTO - 10 * MINUTO + SEGUNDO, PUEDE],
    ['10:00 exactos', VISTO, VISTO - 10 * MINUTO, PUEDE],
    ['10:00 y un instante', VISTO, VISTO - 10 * MINUTO - 1, RELOJ],
    ['10:01', VISTO, VISTO - 10 * MINUTO - SEGUNDO, RELOJ],
    ['2 días, a antes del último contacto', VISTO, VISTO - 2 * DIA, RELOJ],
    ['5 minutos antes del último contacto', LUNES, LUNES - 5 * MINUTO, PUEDE],
    ['un año', VISTO, VISTO - 365 * DIA, RELOJ],
    // Pasadas las 48 horas, 10 minutos siguen sin hacer nada.
    ['10:00 a las 50 horas', LUNES + 50 * HORA, LUNES + 50 * HORA - 10 * MINUTO, HASTA_EL_JUEVES],
    ['10:01 a las 60 horas', LUNES + 60 * HORA, LUNES + 60 * HORA - 10 * MINUTO - SEGUNDO, RELOJ],
    // Primero se miran los 3 días.
    ['1 hora, con más de 3 días', LUNES + 80 * HORA, LUNES + 79 * HORA, SIN_CONTACTO],
    ['más de 3 días, y vuelve a menos', LUNES + 80 * HORA, LUNES + 71 * HORA, RELOJ],
  ])('%s', (_, visto, ahora, esperado) => {
    expect(permisoDe(desdeElLunes(visto), true, ahora)).toEqual(esperado);
  });

  it('hacia adelante no es problema', () => {
    expect(permisoDe(desdeElLunes(VISTO), true, VISTO + 6 * HORA)).toEqual(PUEDE);
  });

  it('cambiar de zona horaria no cambia nada', () => {
    const zona = jest.spyOn(Date.prototype, 'getTimezoneOffset');
    try {
      for (const minutos of [300, -840, 720, 0]) {
        zona.mockReturnValue(minutos);
        expect(permisoDe(desdeElLunes(VISTO), true, VISTO)).toEqual(PUEDE);
        expect(permisoDe(desdeElLunes(), true, LUNES + 48 * HORA)).toEqual(HASTA_EL_JUEVES);
      }
    } finally {
      zona.mockRestore();
    }
  });
});

describe('CA-11 y CA-14 · con internet nunca se bloquea ni se avisa', () => {
  it.each<[string, number, number]>([
    ['tras 50 horas', LUNES, LUNES + 50 * HORA],
    ['tras 72 horas', LUNES, LUNES + 72 * HORA],
    ['tras 10 días', LUNES, LUNES + 10 * DIA],
    ['con el reloj 2 días atrás', LUNES, LUNES - 2 * DIA],
  ])('%s', (_, visto, ahora) => {
    expect(permisoDe(desdeElLunes(visto), false, ahora)).toEqual(PUEDE);
  });

  it('si todavía no se sabe cuándo fue el último contacto, puede', () => {
    expect(permisoDe(null, true, LUNES)).toEqual(PUEDE);
    expect(permisoDe(null, false, LUNES)).toEqual(PUEDE);
  });
});

it('usa la hora que se le da, no la del celular, y no cambia lo que recibe', () => {
  const conexion = Object.freeze(desdeElLunes());
  jest.useFakeTimers({ now: LUNES + 100 * DIA });
  try {
    expect(permisoDe(conexion, true, LUNES + HORA)).toEqual(PUEDE);
    jest.setSystemTime(LUNES);
    expect(permisoDe(conexion, true, LUNES + 72 * HORA)).toEqual(SIN_CONTACTO);
  } finally {
    jest.useRealTimers();
  }
});
