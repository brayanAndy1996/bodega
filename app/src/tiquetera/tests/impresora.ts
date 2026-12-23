// Una tiquetera simulada (spec 028; contrato/papel.md, «Órdenes y bytes»). No es una prueba. Lee los
// bytes que le llegan y dibuja lo que saldría en el papel. Falla ante cualquier orden, ancho, letra o
// byte que papel.md no diga: por eso sirve también para los ataques.
export type Impreso = {
  /** Lo que se lee en cada renglón, sin los espacios del final. */
  texto: string;
  negrita: boolean;
}[];

/** papel.md, «Órdenes y bytes»: la tabla copiada a mano, en el orden de sus columnas. */
export const LETRAS_CON_TILDE = [...'áéíóúüñÁÉÍÓÚÜÑ¡¿°ºª'];
const enBytes = (hex: string) => hex.split(' ').map((par) => parseInt(par, 16));
export const TABLA = {
  1: enBytes('A0 82 A1 A2 A3 81 A4 B5 90 D6 E0 E9 9A A5 AD A8 F8 A7 A6'),
  2: enBytes('E1 E9 ED F3 FA FC F1 C1 C9 CD D3 DA DC D1 A1 BF B0 BA AA'),
  3: [...'aeiouunAEIOUUN  ooa'].map((letra) => letra.charCodeAt(0)),
};
/** El número con que se pide cada tabla de la impresora. */
const TABLA_PEDIDA: Partial<Record<number, 1 | 2>> = { 0x02: 1, 0x10: 2 };

const INICIO = [0x1b, 0x40, 0x1c, 0x2e];
const NEGRITA = [0x1b, 0x45, 0x01];
const SIN_NEGRITA = [0x1b, 0x45, 0x00];
const PEDIR_TABLA = [0x1b, 0x74];
const AVANZAR = [0x1b, 0x64, 0x04];
const CORTAR = [0x1d, 0x56, 0x42, 0x00];
const FIN_DE_RENGLON = 0x0a;

const hex = (bytes: Iterable<number>) =>
  [...bytes].map((byte) => byte.toString(16).toUpperCase().padStart(2, '0')).join(' ');

/** Lo que sale por esa tiquetera, o un error que dice qué byte no debió llegar. */
export function imprimirEn(ancho: 32 | 48, bytes: Uint8Array): Impreso {
  let aqui = 0;
  let tabla: 1 | 2 | null = null;
  const impreso: Impreso = [];

  const fallar = (que: string): never => {
    throw new Error(`${que}: ${hex(bytes.subarray(aqui, aqui + 4))}, en el byte ${aqui}`);
  };
  const viene = (orden: number[]) => orden.every((byte, i) => bytes[aqui + i] === byte);
  const tomar = (orden: number[]) => {
    if (!viene(orden)) return false;
    aqui += orden.length;
    return true;
  };

  function leerLetra(byte: number): string {
    if (byte < 0x20 || byte === 0x7f) return fallar('Orden o byte que papel.md no dice');
    if (byte < 0x7f) return String.fromCharCode(byte);
    if (tabla === null) return fallar('Letra con tilde sin haber pedido su tabla');
    return LETRAS_CON_TILDE[TABLA[tabla].indexOf(byte)] ?? fallar('Letra que no está en su tabla');
  }

  if (!tomar(INICIO)) fallar('No empieza de cero');
  while (!viene(AVANZAR)) {
    if (tomar(PEDIR_TABLA)) {
      const pedida = TABLA_PEDIDA[bytes[aqui] ?? -1] ?? fallar('Tabla que papel.md no dice');
      if (pedida === tabla) fallar('Pide la tabla que ya tenía');
      tabla = pedida;
      aqui += 1;
    }
    const negrita = tomar(NEGRITA);
    let texto = '';
    while (aqui < bytes.length && bytes[aqui] !== FIN_DE_RENGLON && !viene(SIN_NEGRITA)) {
      texto += leerLetra(bytes[aqui]!);
      if (texto.length > ancho) fallar(`Renglón de más de ${ancho} letras`);
      aqui += 1;
    }
    if (viene(SIN_NEGRITA) && !negrita) fallar('Quita una negrita que no puso');
    if (negrita && !tomar(SIN_NEGRITA)) fallar('No quita la negrita');
    if (!tomar([FIN_DE_RENGLON])) fallar('Renglón sin terminar');
    impreso.push({ texto: texto.trimEnd(), negrita });
  }
  tomar(AVANZAR);
  if (ancho === 48 && !tomar(CORTAR)) fallar('No corta el papel de 80 mm');
  if (aqui < bytes.length) fallar('Sobra algo después del papel');
  return impreso;
}

/** Como en papel.md: el `|` marca el ancho, y «negrita» o «letras 2» van después. */
export const dibujar = (
  renglones: readonly { texto: string; negrita?: boolean; letras?: number }[],
  ancho: 32 | 48,
): string =>
  renglones
    .map(
      ({ texto, negrita, letras }) =>
        `${texto.trimEnd().padEnd(ancho)}|${negrita ? ' negrita' : ''}${letras ? ` letras ${letras}` : ''}`,
    )
    .join('\n');
