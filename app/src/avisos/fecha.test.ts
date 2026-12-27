// La fecha escrita en tres casillas (spec 017: CA-13; contrato/valores.md, «Fecha escrita») y lo que
// se lee de una fecha (CA-8 y «Textos en la app»).
import { casillasDe, leerFecha } from './fecha';
import { alRecibir, loEntendido, sinContarDicho, venceEnDetalle } from './textos';
import { EL_22, TXT } from './tests/apoyo';

const FALTA_EL_MES = 'Escribe el mes y el año. Si no dice el día, déjalo vacío.';
const ANIO_ASI = 'Escribe el año así: 2027';
const NO_EXISTE = 'Ese día no existe. Revísalo.';
const MES = 'El mes va del 1 al 12.';
const REVISA_ANIO = 'Revisa el año.';

describe('CA-13 · lo que queda', () => {
  it.each([
    ['24', '12', '26', '2026-12-24'],
    ['5', '01', '2027', '2027-01-05'],
    ['', '3', '27', '2027-03-31'],
    ['', '2', '2028', '2028-02-29'],
    ['', '2', '2027', '2027-02-28'],
    ['29', '2', '2028', '2028-02-29'],
    ['', '4', '27', '2027-04-30'],
    ['1', '1', '2020', '2020-01-01'],
    ['31', '12', '2099', '2099-12-31'],
  ])('«%s» «%s» «%s» es %s', (dia, mes, anio, fecha) => {
    expect(leerFecha(dia, mes, anio)).toEqual({ fecha });
  });

  it('las tres vacías: sin fecha', () => {
    expect(leerFecha('', '', '')).toEqual({ fecha: null });
  });
});

describe('CA-13 · los avisos', () => {
  it.each([
    ['24', '', '26', FALTA_EL_MES],
    ['24', '12', '', ANIO_ASI],
    ['24', '12', '7', ANIO_ASI],
    ['24', '12', '20', ANIO_ASI],
    ['24', '12', '202', ANIO_ASI],
    ['29', '2', '2027', NO_EXISTE],
    ['31', '4', '27', NO_EXISTE],
    ['0', '12', '26', NO_EXISTE],
    ['24', '13', '26', MES],
    ['24', '0', '26', MES],
    ['1', '1', '2019', REVISA_ANIO],
    ['1', '1', '2100', REVISA_ANIO],
  ])('«%s» «%s» «%s»: %s', (dia, mes, anio, aviso) => {
    expect(leerFecha(dia, mes, anio)).toEqual({ aviso });
  });

  // «Se mira en este orden: falta el mes, año, mes, día».
  it.each([
    ['falta el mes antes que el año', '40', '', '20', FALTA_EL_MES],
    ['el año a medias antes que el mes', '40', '13', '2', ANIO_ASI],
    ['el año fuera antes que el mes', '40', '13', '2019', REVISA_ANIO],
    ['el mes antes que el día', '40', '13', '27', MES],
  ])('%s', (_, dia, mes, anio, aviso) => {
    expect(leerFecha(dia, mes, anio)).toEqual({ aviso });
  });
});

describe('CA-13 · debajo, en palabras', () => {
  it.each([
    ['2026-12-24', 'Vence el 24 de diciembre de 2026, en 2 días.'],
    ['2027-03-31', 'Vence el 31 de marzo de 2027, en 99 días.'],
    ['2026-12-23', 'Vence el 23 de diciembre de 2026, mañana.'],
    ['2026-12-22', 'Vence hoy, 22 de diciembre de 2026.'],
    ['2026-12-21', 'Venció ayer, 21 de diciembre de 2026.'],
    ['2026-12-20', 'Venció el 20 de diciembre de 2026, hace 2 días.'],
  ])('%s', (fecha, texto) => {
    expect(loEntendido(fecha, EL_22)).toBe(texto);
  });

  it('las casillas de una fecha guardada, y vacías sin ella', () => {
    expect(casillasDe('2027-01-05')).toEqual({ dia: '05', mes: '01', anio: '2027' });
    expect(casillasDe(undefined)).toEqual({ dia: '', mes: '', anio: '' });
    expect(casillasDe(null)).toEqual({ dia: '', mes: '', anio: '' });
  });

  it('uno y dos sin contar', () => {
    expect(sinContarDicho(1)).toBe(TXT.unoSinContar);
    expect(sinContarDicho(2)).toBe(TXT.dosSinContar);
  });

  it('en «Detalle», en rojo solo si ya venció', () => {
    expect(venceEnDetalle('2026-12-24', EL_22)).toEqual({
      texto: 'Vence el 24 de diciembre de 2026', vencido: false,
    });
    expect(venceEnDetalle('2026-12-22', EL_22).vencido).toBe(false);
    expect(venceEnDetalle('2026-12-21', EL_22)).toEqual({
      texto: 'Venció el 21 de diciembre de 2026', vencido: true,
    });
  });

  const YA_TIENE =
    'Lo que ya tienes vence el 24 de diciembre de 2026. Te avisará por lo que venza primero.';
  const SE_ACABO =
    'Lo que vencía el 24 de diciembre de 2026 ya se acabó. Escribe la fecha de lo nuevo.';
  it.each([
    [46, true, YA_TIENE],
    [0, true, SE_ACABO],
    [-2, true, SE_ACABO],
    [0, false, YA_TIENE],
    [-3, false, YA_TIENE],
  ])('al recibir, con stock %i y contado = %s', (stock, contado, texto) => {
    expect(alRecibir({ vence: '2026-12-24', stock, contado })).toBe(texto);
  });

  it('al recibir sin fecha anterior no dice nada', () => {
    expect(alRecibir({ stock: 4, contado: true })).toBeNull();
  });
});
