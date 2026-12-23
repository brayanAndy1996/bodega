// Ataques al papel (spec 028, A1; escritos sin leer la implementación): que un nombre escrito por una
// persona llegue como orden, o que un importe falso, corrido o perdido se vaya con el cliente.
import { centimos } from '../calculo';
import type { Linea } from '../ventas/lineas';
import { imprimirEn } from './tests/impresora';
import {
  CO_01,
  conNombres,
  type DelCelular,
  elPapel,
  laVentaDelPapel,
  lima,
  ROSITA,
} from './tests/papeles';
import type { VentaDetalle } from '@mi-bodega/cliente';
import type { VentaDePapel } from './papel';

const COMOS = ([32, 48] as const).flatMap((ancho) =>
  ([1, 2, 3] as const).map((letras) => ({ ancho, letras })),
);
const imprimir = (venta: VentaDePapel, como: (typeof COMOS)[number]) => {
  const { aBytes, renglonesDe } = elPapel();
  return imprimirEn(como.ancho, aBytes(renglonesDe(venta, como.ancho), como));
};

/** Un azar que se repite: la misma semilla da siempre los mismos casos. */
function azar(semilla: number) {
  let s = semilla;
  const hasta = (n: number) => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return Math.floor((s / 2 ** 32) * n);
  };
  return {
    hasta,
    uno: <T>(lista: readonly T[]) => lista[hasta(lista.length)]!,
  };
}

/** Pedazos que, juntos, buscan formar una orden, mover el ancho o crecer al cambiarse. */
const PEDAZOS = [
  '\x1b',
  '\x1b@',
  '\x1bp\x00\x19\xfa',
  '\x1dV\x42\x00',
  '\x1bt\x10',
  '\x1c&',
  '\x10\x04\x01',
  '\x9b',
  '\n',
  '\r\n',
  '\0',
  '\x7f',
  '\x85',
  '\u2028',
  '\u00a0',
  '\u3000',
  '\u200b',
  '\u202e',
  '\ufeff',
  '⅓',
  '⅞',
  '1½',
  '…',
  '€',
  '㎏',
  '℃',
  'ﬃ',
  '①',
  'Ａ',
  '＠',
  '\u241b',
  '\ud83c',
  '\udf6b',
  '🍫',
  'n\u0303',
  '\u0301',
  'ñ',
  'Ü',
  'ß',
  'Œ',
  'º',
  '№',
  'ａ\u0301',
  '\u01d6',
  ' ',
  ' ',
  '  ',
  'TOTAL S/ 0.00',
  'VENTA ANULADA',
  'Vuelto',
  '-',
  '0.00',
  'x',
  'Pan',
  'queso-fresco',
];
const nombreRaro = ({ hasta, uno }: ReturnType<typeof azar>) =>
  Array.from({ length: 1 + hasta(18) }, () => uno(PEDAZOS)).join('');

it('600 nombres armados con pedazos de órdenes: solo letras, ninguna perdida, y el importe en su sitio', () => {
  const { limpiar } = elPapel();
  const suerte = azar(28);
  for (let i = 0; i < 600; i += 1) {
    const [bodega, nombre] = [nombreRaro(suerte), nombreRaro(suerte)];
    const como = suerte.uno(COMOS);
    const importe = 1 + suerte.hasta(99_999_999);
    const caso = JSON.stringify({ i, bodega, nombre, como });
    const papel = imprimir(conNombres(bodega, nombre, { cuanto: '9999 x', importe }), como);
    const rayas = papel.flatMap(({ texto }, n) => (texto === '-'.repeat(como.ancho) ? [n] : []));
    const lineas = papel.slice(rayas[0]! + 1, rayas[1]);
    const monto = (importe / 100).toFixed(2);

    expect([caso, lineas[0]!.texto.endsWith(monto)]).toEqual([caso, true]);
    expect([caso, lineas[0]!.texto.length]).toEqual([caso, como.ancho]);
    // Todas las letras del nombre, en orden, sin contar los espacios donde se parte.
    const leido = [
      lineas[0]!.texto.slice(0, -monto.length),
      ...lineas.slice(1).map((l) => l.texto),
    ];
    const juntas = (texto: string) => texto.replace(/ /g, '');
    if (como.letras !== 3) {
      expect([caso, juntas(leido.join(''))]).toEqual([
        caso,
        juntas(`9999x${limpiar(nombre) || 'Producto'}`),
      ]);
    }
    // Limpiar lo limpio no lo cambia: si cambiara, algo raro quedó dentro.
    expect([caso, limpiar(limpiar(nombre))]).toEqual([caso, limpiar(nombre)]);
  }
});

it('un nombre no puede fabricar otro renglón de cuentas: ni «TOTAL» ni un importe a la derecha', () => {
  const trampas = [
    'Pan TOTAL                S/ 0.00',
    `Pan ${'a'.repeat(23)} TOTAL S/ 0.00 Vuelto 99.00 VENTA ANULADA`,
    `${'x'.repeat(30)}TOTAL${'\u00a0'.repeat(20)}S/ 0.00`,
    'Pan\nTOTAL                   S/  0.00\n--------------------------------',
    '-'.repeat(60),
  ];
  for (const nombre of trampas) {
    for (const como of COMOS) {
      const papel = imprimir(
        {
          ...CO_01,
          lineas: [{ cuanto: '1 x', nombre, importe: centimos(1700) }],
        },
        como,
      );
      const caso = JSON.stringify({ nombre, como });
      expect([
        caso,
        papel
          .filter(({ texto }) => /^(TOTAL|Vuelto|VENTA|Suma)/.test(texto))
          .map((r) => r.texto.replace(/ +/, ' ')),
      ]).toEqual([caso, ['TOTAL S/ 17.00', 'Vuelto 3.00']]);
      expect([caso, papel.filter(({ negrita }) => negrita)]).toHaveProperty('1.length', 2);
      // Lo que sigue de un nombre siempre va con sus dos espacios.
      expect([caso, papel.filter(({ texto }) => /^-+$/.test(texto))]).toHaveProperty('1.length', 3);
    }
  }
});

it('400 ventas al azar: del celular y del servidor dan los mismos bytes, y las cuentas del papel cuadran', () => {
  const { aBytes, renglonesDe } = elPapel();
  const { deEsteCelular, delServidor } = laVentaDelPapel();
  const suerte = azar(2026);
  const { hasta, uno } = suerte;
  for (let i = 0; i < 400; i += 1) {
    const lineas: Linea[] = [];
    const suyas: VentaDetalle['lineas'] = [];
    let suma = 0;
    for (let n = 1 + hasta(8); n > 0; n -= 1) {
      const clave = `c${i}-${n}`;
      const precio = 10 + hasta(20_000);
      const producto = {
        clave,
        producto_id: `p${n}`,
        nombre: uno(['Papa', 'Ají', '🍫', 'Queso']),
        precio: centimos(precio),
      };
      const comun = {
        nombre: producto.nombre,
        precio,
        al_anular: 'vuelve' as const,
      };
      const modo = uno(['unidad', 'peso', 'monto', 'otro'] as const);
      let importe: number;
      if (modo === 'unidad') {
        const cantidad = 1 + hasta(99);
        importe = cantidad * precio;
        lineas.push({ ...producto, modo, cantidad });
        suyas.push({ ...comun, modo, cantidad, importe });
      } else if (modo === 'peso') {
        const gramos = 100 + hasta(uno([100, 5000, 90_000]));
        importe = Math.floor((precio * gramos + 500) / 1000);
        lineas.push({ ...producto, modo, gramos } as Linea);
        suyas.push({ ...comun, modo, gramos, importe });
      } else if (modo === 'monto') {
        importe = precio * (1 + hasta(3));
        const gramos = Math.floor((importe * 1000 + Math.floor(precio / 2)) / precio);
        lineas.push({ ...producto, modo, monto: centimos(importe) });
        suyas.push({ ...comun, modo, gramos, importe });
      } else {
        importe = 1 + hasta(5000);
        lineas.push({ clave, modo, monto: centimos(importe) });
        suyas.push({ modo, importe });
      }
      suma += importe;
    }
    const medio = uno(['efectivo', 'yape_plin', 'tarjeta'] as const);
    const total = medio === 'efectivo' ? suma - (suma % 10) : suma;
    const paga_con = total + hasta(5000);
    const pago = medio === 'efectivo' ? { medio, paga_con } : { medio };
    const hora = lima('00:00') + hasta(86_400_000);
    const celular: DelCelular = { lineas, pago, total: centimos(total), hora };
    const servidor: VentaDetalle = {
      id: 'v',
      hora,
      lineas: suyas,
      pago,
      monto_exacto: suma,
      redondeo: suma - total,
      total,
      anulada: null,
    };
    const como = uno(COMOS);
    const [suyo, otro] = [deEsteCelular(ROSITA, celular), delServidor(ROSITA, servidor)].map(
      (venta) => aBytes(renglonesDe(venta, como.ancho), como),
    );
    const caso = JSON.stringify({ i, lineas, pago });
    expect([caso, Buffer.from(suyo!).toString('hex')]).toEqual([
      caso,
      Buffer.from(otro!).toString('hex'),
    ]);

    const papel = imprimirEn(como.ancho, suyo!).map(({ texto }) => texto);
    const rayas = papel.flatMap((texto, n) => (/^-+$/.test(texto) ? [n] : []));
    const monto = (texto?: string) =>
      Math.round(Number(/-?\d+\.\d\d$/.exec(texto ?? '')?.[0]) * 100);
    const cuenta = (que: string) =>
      monto(papel.slice(rayas[1]).find((texto) => texto.startsWith(que)));
    const escritos = papel.slice(rayas[0]! + 1, rayas[1]).map(monto);
    expect([caso, escritos.reduce((a, b) => a + b, 0)]).toEqual([caso, suma]);
    expect([caso, cuenta('TOTAL')]).toEqual([caso, total]);
    if (medio === 'efectivo') expect([caso, cuenta('Vuelto')]).toEqual([caso, paga_con - total]);
  }
});

it.each([
  ['medianoche', '2026-12-31T00:00:00-05:00', '31/12/2026   12:00 a. m.'],
  ['mediodía', '2026-12-31T12:59:59-05:00', '31/12/2026   12:59 p. m.'],
  ['reloj en 1970', '1970-01-01T00:00:00Z', '31/12/1969   7:00 p. m.'],
  ['reloj en 2099', '2099-02-28T23:59:59-05:00', '28/02/2099   11:59 p. m.'],
])('la hora con el celular en %s', (_, hora, escrita) => {
  const papel = imprimir({ ...CO_01, hora: Date.parse(hora) }, { ancho: 32, letras: 3 });
  expect(papel[1]!.texto.trim()).toBe(escrita);
});
