// La tiquetera simulada no deja pasar nada que papel.md no diga (spec 028, T1). Aquí los bytes van
// escritos a mano: si ella se equivocara, las demás pruebas no servirían.
import { dibujar, imprimirEn } from './tests/impresora';

const INICIO = '1B 40 1C 2E';
const FIN = '1B 64 04';
const CORTAR = '1D 56 42 00';
const bytes = (...partes: string[]) =>
  Uint8Array.from(
    partes.filter(Boolean).join(' ').split(' ').map((par) => parseInt(par, 16)),
  );
/** `Hola`. */
const HOLA = '48 6F 6C 61';

describe('la tiquetera simulada', () => {
  it('dibuja un papel de 58 mm, con su negrita y sus letras', () => {
    // «Hola» en negrita con PC850; «ñ¡» con PC850 y otra vez con Windows 1252; uno vacío.
    const papel = bytes(
      ...[INICIO, '1B 74 02', '1B 45 01', HOLA, '1B 45 00 0A', 'A4 AD 0A'],
      ...['1B 74 10', 'F1 A1 0A', '0A', FIN],
    );
    expect(imprimirEn(32, papel)).toEqual([
      { texto: 'Hola', negrita: true },
      { texto: 'ñ¡', negrita: false },
      { texto: 'ñ¡', negrita: false },
      { texto: '', negrita: false },
    ]);
  });

  it('el de 80 mm termina con el corte', () => {
    expect(imprimirEn(48, bytes(INICIO, HOLA, '0A', FIN, CORTAR))).toEqual([
      { texto: 'Hola', negrita: false },
    ]);
  });

  it('entran 32 letras y no 33; en 80 mm, 48 y no 49', () => {
    const con = (n: number) => bytes(INICIO, Array(n).fill('41').join(' '), '0A', FIN);
    const ancho = (n: number) => bytes(INICIO, Array(n).fill('41').join(' '), '0A', FIN, CORTAR);
    expect(imprimirEn(32, con(32))[0]!.texto).toHaveLength(32);
    expect(() => imprimirEn(32, con(33))).toThrow('Renglón de más de 32 letras');
    expect(imprimirEn(48, ancho(48))[0]!.texto).toHaveLength(48);
    expect(() => imprimirEn(48, ancho(49))).toThrow('Renglón de más de 48 letras');
  });

  it.each([
    ['abrir el cajón', bytes(INICIO, HOLA, '1B 70 00', '0A', FIN), '1B 70 00'],
    ['un byte 7F', bytes(INICIO, HOLA, '7F 0A', FIN), '7F'],
    ['empezar de cero a la mitad', bytes(INICIO, HOLA, '0A', INICIO, FIN), '1B 40'],
    ['cortar a la mitad', bytes(INICIO, HOLA, CORTAR, '0A', FIN), '1D 56'],
    ['cortar en 58 mm', bytes(INICIO, HOLA, '0A', FIN, CORTAR), 'Sobra algo'],
    ['no cortar en 80 mm', bytes(INICIO, HOLA, '0A', FIN), 'No corta'],
    ['un byte 0D', bytes(INICIO, HOLA, '0D 0A', FIN), '0D 0A'],
    ['un byte 00', bytes(INICIO, '00 0A', FIN), '00 0A'],
    ['otra tabla', bytes(INICIO, '1B 74 00', HOLA, '0A', FIN), 'Tabla que papel.md no dice'],
    ['la misma tabla dos veces', bytes(INICIO, '1B 74 02 0A 1B 74 02 0A', FIN), 'ya tenía'],
    ['una tilde sin su tabla', bytes(INICIO, 'A0 0A', FIN), 'sin haber pedido su tabla'],
    ['una letra de otra tabla', bytes(INICIO, '1B 74 02 F1 0A', FIN), 'no está en su tabla'],
    ['no empezar de cero', bytes(HOLA, '0A', FIN), 'No empieza de cero'],
    ['no salir del modo chino', bytes('1B 40', HOLA, '0A', FIN), 'No empieza de cero'],
    ['negrita sin quitar', bytes(INICIO, '1B 45 01', HOLA, '0A', FIN), 'No quita la negrita'],
    ['quitar otra negrita', bytes(INICIO, HOLA, '1B 45 00 0A', FIN), 'que no puso'],
    ['un renglón sin terminar', bytes(INICIO, HOLA), 'Renglón sin terminar'],
    ['no avanzar el papel', bytes(INICIO, HOLA, '0A'), 'Renglón sin terminar'],
    ['avanzar otra cantidad', bytes(INICIO, HOLA, '0A', '1B 64 05'), '1B 64 05'],
    ['algo después del final', bytes(INICIO, HOLA, '0A', FIN, HOLA), 'Sobra algo'],
  ])('rechaza %s', (_, papel, motivo) => {
    expect(() => imprimirEn(motivo === 'No corta' ? 48 : 32, papel)).toThrow(
      motivo,
    );
  });

  it('escribe el papel como papel.md', () => {
    const renglones = [{ texto: 'Hola', negrita: true }, { texto: '' }, { texto: 'uno', letras: 2 }];
    expect(dibujar(renglones, 32)).toBe(
      [
        'Hola                            | negrita',
        '                                |',
        'uno                             | letras 2',
      ].join('\n'),
    );
  });
});
