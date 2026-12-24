// El papel de una venta: de la venta a sus renglones, y de los renglones a los bytes que entiende la
// tiquetera (spec 028, contrato/papel.md). Aquí no se calcula ningún monto: se escriben los que llegan.
import type { Pago } from '@mi-bodega/cliente';

import { centimos, escribirSoles, type Centimos } from '../calculo';
import { diaDeLima, escribirHora } from '../ventas/textos';

/** Cuántas letras entran en un renglón: papel de 58 o de 80 mm. */
export type Ancho = 32 | 48;
/** Tabla PC850, Windows 1252 o sin tildes. */
export type Letras = 1 | 2 | 3;
export type VentaDePapel = {
  bodega: string;
  hora: number;
  /** Cuándo se anuló. */
  anulada: number | null;
  /** `cuanto`: «3 x», «0.571 kg» o, en «Otro monto», `null`. */
  lineas: { cuanto: string | null; nombre: string; importe: Centimos }[];
  montoExacto: Centimos;
  redondeo: Centimos;
  total: Centimos;
  pago: Pago;
  vuelto: Centimos | null;
};
export type Renglon = { texto: string; negrita?: true; letras?: Letras };

// ---------------------------------------------------------------- qué letras se imprimen

/** Las que no son ASCII, en el orden de papel.md, y su byte con cada juego de letras. */
const CON_TILDE = [...'áéíóúüñÁÉÍÓÚÜÑ¡¿°ºª'];
const TABLAS: Record<Letras, number[]> = {
  1: [
    0xa0, 0x82, 0xa1, 0xa2, 0xa3, 0x81, 0xa4, 0xb5, 0x90, 0xd6, 0xe0, 0xe9, 0x9a, 0xa5, 0xad, 0xa8,
    0xf8, 0xa7, 0xa6,
  ],
  2: [
    0xe1, 0xe9, 0xed, 0xf3, 0xfa, 0xfc, 0xf1, 0xc1, 0xc9, 0xcd, 0xd3, 0xda, 0xdc, 0xd1, 0xa1, 0xbf,
    0xb0, 0xba, 0xaa,
  ],
  3: [...'aeiouunAEIOUUN  ooa'].map((letra) => letra.charCodeAt(0)),
};

const PARECIDAS: Record<string, string> = {
  ...{ '“': '"', '”': '"', '„': '"', '«': '"', '»': '"' },
  ...{ '‘': "'", '’': "'", '´': "'", '`': "'" },
  ...{ '–': '-', '—': '-', '−': '-', '·': '-', '•': '-' },
  ...{ '…': '...', '×': 'x', '½': '1/2', '¼': '1/4', '¾': '3/4' },
  ...{ '€': 'EUR', ß: 'ss', ø: 'o', æ: 'ae', œ: 'oe' },
  ...{ ẞ: 'SS', Ø: 'O', Æ: 'AE', Œ: 'OE' },
};

/** Un número pegado a una fracción: «1½» no puede salir «11/2». */
const PEGADA = /(\d)(?=[¼-¾⅐-⅞])/g;

const esAscii = (letra: string) => letra >= ' ' && letra <= '~';

function limpiarLetra(letra: string): string {
  const parecida = PARECIDAS[letra];
  if (parecida !== undefined) return parecida;
  if (esAscii(letra) || CON_TILDE.includes(letra)) return letra;
  if (/[\p{Cc}\s]/u.test(letra)) return ' ';
  // «⅓» se separa en «1⁄3», con una raya que no es la del teclado.
  return [...letra.normalize('NFKD').replace('⁄', '/')].filter(esAscii).join('');
}

/**
 * Deja solo letras que toda tiquetera imprime, cada una en un byte. Así, ningún nombre que escriba
 * una persona puede darle una orden.
 */
export const limpiar = (texto: string): string =>
  [...texto.normalize('NFC').replace(PEGADA, '$1 ')].map(limpiarLetra).join('').replace(/ +/g, ' ').trim();

// ---------------------------------------------------------------- los renglones

const SANGRIA = '  ';
const VACIO: Renglon = { texto: '' };
const raya = (ancho: Ancho): Renglon => ({ texto: '-'.repeat(ancho) });

/**
 * Parte entre palabras. En el primer renglón entran `primero` letras y en los demás, `resto`. Una
 * palabra más larga empieza en su propio renglón y se corta donde llegue.
 */
function partir(texto: string, primero: number, resto = primero): string[] {
  const renglones: string[] = [];
  const caben = () => (renglones.length === 0 ? primero : resto);
  let actual = '';
  for (let palabra of texto.split(' ')) {
    const junto = actual ? `${actual} ${palabra}` : palabra;
    if (junto.length <= caben()) {
      actual = junto;
      continue;
    }
    if (actual) renglones.push(actual);
    while (palabra.length > caben()) {
      const entra = caben();
      renglones.push(palabra.slice(0, entra));
      palabra = palabra.slice(entra);
    }
    actual = palabra;
  }
  if (actual) renglones.push(actual);
  return renglones;
}

function alCentro(texto: string, ancho: Ancho): Renglon {
  const libre = ancho - texto.length;
  return { texto: ' '.repeat((libre - (libre % 2)) / 2) + texto };
}

/** El nombre de la bodega. Si no tiene ninguna letra que se imprima, no sale. */
const titulo = (bodega: string, ancho: Ancho): Renglon[] =>
  partir(limpiar(bodega), ancho).map((parte) => ({ ...alCentro(parte, ancho), negrita: true }));

/** «22/12/2026   10:42 a. m.», en Lima. */
function cuando(instante: number, ancho: Ancho): Renglon {
  const dia = new Date(diaDeLima(instante) * 24 * 60 * 60 * 1000).toISOString().slice(0, 10);
  const fecha = dia.split('-').reverse().join('/');
  return alCentro(`${fecha}   ${limpiar(escribirHora(instante))}`, ancho);
}

const conSoles = (monto: Centimos) => limpiar(escribirSoles(monto));
const sinSoles = (monto: Centimos) => conSoles(monto).replace('S/ ', '');

/** El texto a la izquierda y el monto a la derecha del primer renglón; su columna queda libre. */
function conMonto(texto: string, monto: string, ancho: Ancho): Renglon[] {
  const libre = ancho - monto.length - 1;
  const [primero = '', ...demas] = partir(texto, libre, libre - SANGRIA.length);
  return [
    { texto: `${primero.padEnd(libre)} ${monto}` },
    ...demas.map((parte) => ({ texto: SANGRIA + parte })),
  ];
}

function comoPago({ pago, vuelto, anulada }: VentaDePapel, ancho: Ancho): Renglon[] {
  switch (pago.medio) {
    case 'efectivo':
      return [
        ...conMonto('Pagó en efectivo', sinSoles(centimos(pago.paga_con)), ancho),
        ...(vuelto === null ? [] : conMonto('Vuelto', sinSoles(vuelto), ancho)),
      ];
    case 'yape_plin':
      return [{ texto: 'Pagó con Yape o Plin' }];
    case 'tarjeta':
      return [{ texto: 'Pagó con tarjeta' }];
    case 'fiado':
      // Ni a quién ni cuánto debe: el papel puede quedar en el mostrador (spec 010).
      // Puede imprimirse cuando ya pagó: no dice que falte (spec 011).
      return [{ texto: anulada === null ? 'Fiado. Anotado en su cuenta.' : 'Fiado.' }];
  }
}

export function renglonesDe(venta: VentaDePapel, ancho: Ancho): Renglon[] {
  const { anulada, redondeo } = venta;
  return [
    ...titulo(venta.bodega, ancho),
    cuando(venta.hora, ancho),
    ...(anulada === null
      ? []
      : [
          VACIO,
          { ...alCentro('VENTA ANULADA', ancho), negrita: true as const },
          cuando(anulada, ancho),
        ]),
    raya(ancho),
    ...venta.lineas.flatMap(({ cuanto, nombre, importe }) => {
      const suNombre = limpiar(nombre) || 'Producto';
      return conMonto(cuanto ? `${cuanto} ${suNombre}` : suNombre, sinSoles(importe), ancho);
    }),
    raya(ancho),
    ...(redondeo === 0
      ? []
      : [
          ...conMonto('Suma', sinSoles(venta.montoExacto), ancho),
          ...conMonto('Redondeo', `-${sinSoles(redondeo)}`, ancho),
        ]),
    ...conMonto('TOTAL', conSoles(venta.total), ancho).map((renglon) => ({
      ...renglon,
      negrita: true as const,
    })),
    ...comoPago(venta, ancho),
    raya(ancho),
    ...(anulada === null ? [alCentro('¡Gracias por su compra!', ancho), VACIO] : []),
    alCentro('No es boleta ni factura.', ancho),
  ];
}

/** Un renglón con cada juego de letras: se elige mirando cuál se lee mejor. */
export const renglonesDePrueba = (bodega: string, ancho: Ancho): Renglon[] => [
  ...titulo(bodega, ancho),
  alCentro('Esto es una prueba.', ancho),
  raya(ancho),
  ...([1, 2, 3] as const).map((letras) => ({
    texto: `${letras}  ¿Compró maíz, piña y café?`,
    letras,
  })),
  raya(ancho),
];

// ---------------------------------------------------------------- los bytes

const EMPEZAR_DE_CERO = [0x1b, 0x40];
/** En muchas, el modo chino se come las tildes. */
const SALIR_DEL_MODO_CHINO = [0x1c, 0x2e];
const PEDIR_TABLA = { 1: [0x1b, 0x74, 0x02], 2: [0x1b, 0x74, 0x10] };
const NEGRITA = [0x1b, 0x45, 0x01];
const SIN_NEGRITA = [0x1b, 0x45, 0x00];
const FIN_DE_RENGLON = 0x0a;
const AVANZAR = [0x1b, 0x64, 0x04];
const CORTAR = [0x1d, 0x56, 0x42, 0x00];

function byteDe(letra: string, letras: Letras): number {
  if (esAscii(letra)) return letra.charCodeAt(0);
  const byte = TABLAS[letras][CON_TILDE.indexOf(letra)];
  if (byte === undefined) throw new RangeError('El papel tiene una letra que no se puede imprimir');
  return byte;
}

/** `letras`: las de los renglones que no dicen las suyas. */
export function aBytes(
  renglones: Renglon[],
  { ancho, letras }: { ancho: Ancho; letras: Letras },
): Uint8Array {
  const bytes = [...EMPEZAR_DE_CERO, ...SALIR_DEL_MODO_CHINO];
  let tabla: Letras | null = null;
  for (const renglon of renglones) {
    const suyas = renglon.letras ?? letras;
    if (suyas !== 3 && suyas !== tabla) {
      bytes.push(...PEDIR_TABLA[suyas]);
      tabla = suyas;
    }
    if (renglon.negrita) bytes.push(...NEGRITA);
    for (const letra of renglon.texto) bytes.push(byteDe(letra, suyas));
    if (renglon.negrita) bytes.push(...SIN_NEGRITA);
    bytes.push(FIN_DE_RENGLON);
  }
  bytes.push(...AVANZAR);
  if (ancho === 48) bytes.push(...CORTAR);
  return Uint8Array.from(bytes);
}
