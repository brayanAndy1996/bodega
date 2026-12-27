// Qué se avisa (spec 017: CA-7 y CA-17; contrato/valores.md, «Qué se avisa»).
import { diasParaVencer, losAvisos, porVencer, seAcaba } from './avisos';
import { campanaDicha, comoSeAcaba, cuandoVence, numeroDeCampana, queHacer } from './textos';
import {
  ARROZ, ATUN, EL_22, GALLETAS, GASEOSA, HUEVO, JUGO, LECHE, MANTEQUILLA, PAN, PAPA, QUESO, SALSA,
  SE_ACABAN, TABLA, VELA, VENCEN, YOGURT,
} from './tests/apoyo';
import { unProducto } from '../productos/tests/datos';
import { hoyDelCelular } from '../gastos/textos';

const nombres = (lista: { nombre: string }[]) => lista.map((p) => p.nombre);
const limpio = (texto: string) => texto.replace(/\u00a0/g, ' ');

describe('CA-7 · «Qué se avisa», fila por fila', () => {
  it.each([
    // producto, texto de «Se acaba», texto de «Por vencer»
    [ARROZ, 'Agotado', null],
    [ATUN, null, null],
    [GALLETAS, 'Quedan 15', null],
    [GASEOSA, 'Quedan 2', null],
    [HUEVO, null, 'Vence hoy'],
    [JUGO, null, 'Venció ayer'],
    [LECHE, null, null],
    [MANTEQUILLA, 'Queda 1', 'Venció hace 2 días'],
    [PAN, 'Faltan registrar 2', null],
    [PAPA, 'Quedan 2.5 kg', null],
    [QUESO, null, 'En 3 días'],
    [SALSA, null, null],
    [VELA, null, null],
    [YOGURT, null, 'En 15 días'],
  ] as const)('$nombre', (producto, acaba, vence) => {
    expect(seAcaba(producto)).toBe(acaba !== null);
    expect(porVencer(producto, EL_22)).toBe(vence !== null);
    if (acaba) expect(limpio(comoSeAcaba(producto))).toBe(acaba);
    if (vence) expect(cuandoVence(producto.vence!, EL_22)).toBe(vence);
  });

  it('se acaban 6 y por vencer 5, en su orden; la campana dice 10 y sin contar, 2', () => {
    const avisos = losAvisos(TABLA, EL_22);
    expect(nombres(avisos.seAcaban)).toEqual(nombres(SE_ACABAN));
    expect(nombres(avisos.vencen)).toEqual(nombres(VENCEN));
    expect(avisos.cuantos).toBe(10);
    expect(avisos.sinContar).toBe(2);
    expect(campanaDicha(avisos.cuantos)).toBe('Avisos: 10 por revisar');
  });

  it.each([
    ['2027-01-06', 15, true],
    ['2027-01-07', 16, false],
  ] as const)('en el límite: %s está a %i días', (vence, dias, avisa) => {
    expect(diasParaVencer(vence, EL_22)).toBe(dias);
    expect(porVencer({ ...LECHE, vence }, EL_22)).toBe(avisa);
  });

  it.each([
    [14, true],
    [15, true],
    [16, false],
  ] as const)('con mínimo 15 y %i quedan: se acaba = %s', (stock, avisa) => {
    expect(seAcaba({ ...GALLETAS, stock })).toBe(avisa);
  });

  it.each([
    [1, false],
    [0, true],
    [-3, true],
  ] as const)('sin mínimo, con stock %i: se acaba = %s', (stock, avisa) => {
    expect(seAcaba({ ...LECHE, stock })).toBe(avisa);
  });

  it('con fecha y sin nada que quede no avisa; sin contar, sí', () => {
    const vencida = { ...LECHE, vence: '2026-12-01' };
    expect(porVencer({ ...vencida, stock: 0 }, EL_22)).toBe(false);
    expect(porVencer({ ...vencida, stock: 0, contado: false }, EL_22)).toBe(true);
    expect(porVencer({ ...vencida, stock: 1 }, EL_22)).toBe(true);
  });

  it('los de la misma fecha van por nombre, y sin tildes: «Árbol» antes de «Banana»', () => {
    const uno = (n: number, nombre: string, stock: number) =>
      unProducto(n, { nombre, stock, contado: true, vence: '2026-12-24' });
    const lista = [uno(1, 'Banana', 3), uno(2, 'Árbol de fruta', 4), uno(3, 'Avena', 2)];
    expect(nombres(losAvisos(lista, EL_22).vencen)).toEqual([
      'Árbol de fruta', 'Avena', 'Banana',
    ]);
  });

  it('«Ofrécelo primero» mientras sirve y «Sácalo de la venta» si ya venció; mañana, «Vence mañana»', () => {
    expect(queHacer('2026-12-22', EL_22)).toBe('Ofrécelo primero');
    expect(queHacer('2026-12-23', EL_22)).toBe('Ofrécelo primero');
    expect(queHacer('2026-12-21', EL_22)).toBe('Sácalo de la venta');
    expect(cuandoVence('2026-12-23', EL_22)).toBe('Vence mañana');
  });

  it.each([
    [0, 'Avisos', '0'],
    [4, 'Avisos: 4 por revisar', '4'],
    [99, 'Avisos: 99 por revisar', '99'],
    [100, 'Avisos: 100 por revisar', '99+'],
  ] as const)('la campana con %i', (cuantos, dicho, numero) => {
    expect(campanaDicha(cuantos)).toBe(dicho);
    if (cuantos) expect(numeroDeCampana(cuantos)).toBe(numero);
  });
});

describe('CA-7 y CA-10 · «hoy» es el día de Lima, esté como esté el reloj del celular', () => {
  afterEach(() => {
    jest.useRealTimers();
    jest.restoreAllMocks();
  });

  it.each([
    ['2026-12-23T04:59:59Z', '2026-12-22'],
    ['2026-12-23T05:00:00Z', '2026-12-23'],
  ])('a las %s es %s', (instante, dia) => {
    jest.useFakeTimers();
    jest.setSystemTime(Date.parse(instante));
    expect(hoyDelCelular()).toBe(dia);
  });

  // Jest no deja cambiar la zona desde dentro: se cambia lo que el celular diría de la hora local.
  it.each([14, -9])('con el celular en UTC%i, «hoy» y los días son los mismos', (horas) => {
    jest.useFakeTimers();
    jest.setSystemTime(Date.parse('2026-12-23T03:00:00Z'));
    const local = (d: Date) => new Date(d.getTime() + horas * 3_600_000);
    jest.spyOn(Date.prototype, 'getDate').mockImplementation(function (this: Date) {
      return local(this).getUTCDate();
    });
    jest.spyOn(Date.prototype, 'getMonth').mockImplementation(function (this: Date) {
      return local(this).getUTCMonth();
    });
    jest.spyOn(Date.prototype, 'getFullYear').mockImplementation(function (this: Date) {
      return local(this).getUTCFullYear();
    });
    jest.spyOn(Date.prototype, 'getTimezoneOffset').mockReturnValue(-60 * horas);
    expect(hoyDelCelular()).toBe('2026-12-22');
    expect(diasParaVencer('2026-12-24', hoyDelCelular())).toBe(2);
    expect(losAvisos(TABLA, hoyDelCelular()).cuantos).toBe(10);
  });
});

describe('CA-17 · con 3 000 productos', () => {
  it('calcular los avisos toma 50 ms o menos (la mediana de 9)', () => {
    const PALABRAS = ['Arroz', 'Leche', 'Fideo', 'Atún', 'Jabón', 'Galleta', 'Ñoquis', 'Yogurt'];
    const lista = Array.from({ length: 3000 }, (_, i) =>
      unProducto(i + 1, {
        nombre: `${PALABRAS[(i * 7) % 8]} inventado ${(i * 1009) % 3000}`,
        contado: i % 10 !== 0,
        stock: (i % 13) - 3,
        minimo: i % 3 === 0 ? 4 : undefined,
        vence: i % 2 === 0 ? `2027-01-${String((i % 28) + 1).padStart(2, '0')}` : undefined,
      }),
    );
    const tiempos = Array.from({ length: 9 }, () => {
      // Copias: un celular que recibe la lista no trae nada calculado de antes.
      const copia = lista.map((p) => ({ ...p }));
      const antes = performance.now();
      const avisos = losAvisos(copia, EL_22);
      const tomo = performance.now() - antes;
      expect(avisos.cuantos).toBeGreaterThan(1000);
      return tomo;
    }).sort((a, b) => a - b);
    process.stdout.write(`CA-17: mediana ${tiempos[4]!.toFixed(1)} ms, peor ${tiempos[8]!.toFixed(1)} ms\n`);
    expect(tiempos[4]).toBeLessThanOrEqual(50);
  });
});
