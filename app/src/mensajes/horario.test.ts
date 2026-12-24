// Horario restringido (spec 012, CA-8 y RF-113; contrato/valores.md, «Horario restringido»). Las
// horas se escriben en Lima (UTC − 5).
import { horarioRestringido } from './horario';

const lima = (dia: string, hora = '10:00') => horarioRestringido(Date.parse(`${dia}T${hora}:00-05:00`));

afterEach(() => jest.restoreAllMocks());

describe('CA-8 · los 15 casos de valores.md', () => {
  it.each([
    ['martes', '2026-12-22', '10:00', null],
    ['martes', '2026-12-22', '19:59', null],
    ['martes', '2026-12-22', '20:00', 'noche'],
    ['miércoles', '2026-12-23', '06:59', 'madrugada'],
    ['miércoles', '2026-12-23', '07:00', null],
    ['viernes', '2026-12-25', '10:00', 'feriado'],
    ['sábado', '2026-12-26', '10:00', 'sabado'],
    ['domingo', '2026-12-27', '10:00', 'domingo'],
    ['lunes', '2026-12-28', '07:00', null],
    ['viernes', '2027-01-01', '05:00', 'feriado'],
    ['jueves', '2027-03-25', '10:00', 'feriado'],
    ['viernes', '2027-03-26', '21:00', 'feriado'],
    ['lunes', '2027-03-29', '10:00', null],
    ['sábado', '2027-05-01', '10:00', 'feriado'],
  ])('%s %s a las %s: %s', (_, dia, hora, resultado) => {
    expect(lima(dia, hora)).toBe(resultado);
  });

  it('martes 22 a las 20:00 con el celular en otra zona horaria: «noche»', () => {
    // Un celular puesto en Tokio (UTC + 9): todo lo «local» responde como allá.
    const enTokio = (fecha: Date) => new Date(fecha.getTime() + 9 * 3_600_000);
    const locales = {
      getHours: (f: Date) => enTokio(f).getUTCHours(),
      getDay: (f: Date) => enTokio(f).getUTCDay(),
      getDate: (f: Date) => enTokio(f).getUTCDate(),
      getMonth: (f: Date) => enTokio(f).getUTCMonth(),
      getFullYear: (f: Date) => enTokio(f).getUTCFullYear(),
      getTimezoneOffset: () => -540,
    };
    for (const [metodo, como] of Object.entries(locales)) {
      jest
        .spyOn(Date.prototype, metodo as keyof typeof locales)
        .mockImplementation(function (this: Date) {
          return como(this);
        });
    }
    expect(lima('2026-12-22', '20:00')).toBe('noche');
    expect(lima('2026-12-22', '10:00')).toBeNull();
  });
});

describe('CA-8 · la medianoche de Lima', () => {
  it.each([
    ['2026-12-24T23:59:59-05:00', 'noche'],
    ['2026-12-25T00:00:00-05:00', 'feriado'],
    ['2026-12-25T23:59:59-05:00', 'feriado'],
    ['2026-12-26T00:00:00-05:00', 'sabado'],
    ['2026-12-26T23:59:59-05:00', 'sabado'],
    ['2026-12-27T00:00:00-05:00', 'domingo'],
    ['2026-12-28T00:00:00-05:00', 'madrugada'],
    ['2026-12-31T23:59:59-05:00', 'noche'],
    ['2027-01-01T00:00:00-05:00', 'feriado'],
    // Ya es 25 en Londres y todavía 24 en Lima.
    ['2026-12-25T04:59:00Z', 'noche'],
    ['2026-12-23T06:59:59.999-05:00', 'madrugada'],
    ['2026-12-23T19:59:59.999-05:00', null],
  ])('%s: %s', (instante, resultado) => {
    expect(horarioRestringido(Date.parse(instante))).toBe(resultado);
  });
});

describe('CA-8 · los 16 feriados de cada año', () => {
  const FIJOS = [
    '01-01', '05-01', '06-07', '06-29', '07-23', '07-28', '07-29', '08-06', '08-30', '10-08',
    '11-01', '12-08', '12-09', '12-25',
  ];

  it.each([2026, 2027, 2028, 2029, 2030])('los 14 fijos de %i', (anio) => {
    expect(FIJOS.filter((dia) => lima(`${anio}-${dia}`) !== 'feriado')).toEqual([]);
  });

  it.each([
    ['2026-04-02', '2026-04-03'],
    ['2027-03-25', '2027-03-26'],
    ['2028-04-13', '2028-04-14'],
    ['2029-03-29', '2029-03-30'],
    ['2030-04-18', '2030-04-19'],
  ])('Jueves y Viernes Santo: %s y %s', (jueves, viernes) => {
    expect([lima(jueves), lima(viernes, '23:00')]).toEqual(['feriado', 'feriado']);
    // El miércoles anterior es un día cualquiera.
    const miercoles = new Date(Date.parse(`${jueves}T12:00:00Z`) - 86_400_000);
    expect(lima(miercoles.toISOString().slice(0, 10))).toBeNull();
  });

  it.each(['2026-01-02', '2026-12-24', '2026-12-31', '2027-07-27', '2027-08-31', '2027-04-02'])(
    'un día que no está en la lista (%s) es libre: no cuentan los no laborables del Estado',
    (dia) => {
      expect(lima(dia)).toBeNull();
    },
  );
});
