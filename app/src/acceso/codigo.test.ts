// CA-18 (spec 021): sacar el código de lo que se pega (contrato/valores.md, «Leer el código»). El mensaje es
// el mismo que las pruebas del panel comprueban que arma: así los dos programas no se separan.
//
// `acceso/codigo.ts` exporta `leerCodigo(texto)`: las 12 cifras juntas, o `null` si no hay un código; y
// `agruparCodigo(antes, texto)`: lo que queda en la casilla al pasar de lo que había a lo que hay.
import { mensajeDelPanel } from './tests/mensaje-del-panel';

const leer = (texto: string) =>
  jest
    .requireActual<{ leerCodigo: (texto: string) => string | null }>('./codigo')
    .leerCodigo(texto);

/** Lo que queda en la casilla. */
const queda = (antes: string, texto: string) =>
  jest
    .requireActual<{ agruparCodigo: (antes: string, texto: string) => string }>('./codigo')
    .agruparCodigo(antes, texto);

const MENSAJE = mensajeDelPanel();

it.each<[string, string, string]>([
  ['el mensaje entero', MENSAJE, '123456789012'],
  ['el mensaje en un solo renglón', MENSAJE.replace(/\n/g, ' '), '123456789012'],
  ['el mensaje con los renglones de Windows', MENSAJE.replace(/\n/g, '\r\n'), '123456789012'],
  ['uno que empieza en cero', mensajeDelPanel('0012 3456 7890', '01/01/2027, 00:05'), '001234567890'],
  [
    'con la hora y el número que agrega WhatsApp al copiar',
    `[10:41 a. m., 29/12/2026] +51 900 000 009: ${MENSAJE}`,
    '123456789012',
  ],
  ['las 12 juntas', '123456789012', '123456789012'],
  ['agrupado', '1234 5678 9012', '123456789012'],
  ['con guiones', '1234-5678-9012', '123456789012'],
  ['con espacios alrededor', '  1234 5678 9012\n', '123456789012'],
  ['de una en una', '1 2 3 4 5 6 7 8 9 0 1 2', '123456789012'],
  ['con espacios que no cortan (U+00A0)', '1234\u00a05678\u00a09012', '123456789012'],
  ['con espacios angostos (U+202F)', '1234\u202f5678\u202f9012', '123456789012'],
  ['con espacios finos (U+2009)', '1234\u20095678\u20099012', '123456789012'],
  ['el mensaje con espacios que no cortan', MENSAJE.replace(/ /g, '\u00a0'), '123456789012'],
  ['pegado a letras', 'código:1234 5678 9012.', '123456789012'],
  ['todo ceros', '0000 0000 0000', '000000000000'],
  ['dos códigos: el primero', '1234 5678 9012\n2222 3333 4444', '123456789012'],
  ['con 13 cifras antes', '1234567890123 y 2222 3333 4444', '222233334444'],
  ['con un celular justo delante', '900 000 001 1234 5678 9012', '123456789012'],
])('CA-18 · %s', (_, texto, codigo) => {
  expect(leer(texto)).toBe(codigo);
});

it.each<[string, string]>([
  ['nada', ''],
  ['solo letras', 'No me llegó nada'],
  ['11 cifras', '1234 5678 901'],
  ['13 cifras seguidas', '1234567890123'],
  ['13 cifras agrupadas', '1234 5678 90123'],
  ['dos espacios en medio', '1234  5678 9012'],
  ['dos espacios distintos en medio', '1234 \u00a05678 9012'],
  ['un salto de renglón en medio', '1234 5678\n9012'],
  ['un salto de Windows en medio', '1234 5678\r\n9012'],
  ['una tabulación en medio', '1234\t5678 9012'],
  ['un guion entre espacios', '1234 - 5678 - 9012'],
  ['puntos', '1234.5678.9012'],
  ['letras en medio', '1234 5678 9O12'],
  ['cifras que no son del 0 al 9', '١٢٣٤ ٥٦٧٨ ٩٠١٢'],
  ['el mensaje sin su código', mensajeDelPanel('(ya no está)')],
])('CA-18 · %s no es un código', (_, texto) => {
  expect(leer(texto)).toBeNull();
});

// ---------------------------------------------------------------- pegar sobre lo que ya había

const VIEJO = '1234 5678 9012';
const NUEVO = '2222 3333 4444';
const SEGUNDO = mensajeDelPanel(NUEVO, '30/12/2026, 08:15');
/** Lo que hay en la casilla al pegar con el cursor en ese sitio. */
const pegar = (antes: string, sitio: number, pegado: string) =>
  antes.slice(0, sitio) + pegado + antes.slice(sitio);
const FIN = VIEJO.length;
const SITIOS = Array.from({ length: FIN + 1 }, (_, sitio) => sitio);

describe('CA-18 · con un código en la casilla, vale el que se pega', () => {
  it.each(SITIOS)('el mensaje entero, con el cursor en %i', (sitio) => {
    expect(queda(VIEJO, pegar(VIEJO, sitio, SEGUNDO))).toBe(NUEVO);
    expect(queda(VIEJO, pegar(VIEJO, sitio, SEGUNDO.replace(/\n/g, ' ')))).toBe(NUEVO);
  });

  it.each(['222233334444', NUEVO, '2222-3333-4444', ` ${NUEVO} `, `${NUEVO}\n`])(
    'los números solos, «%s», al final y al principio',
    (numeros) => {
      expect(queda(VIEJO, pegar(VIEJO, FIN, numeros))).toBe(NUEVO);
      expect(queda(VIEJO, pegar(VIEJO, 0, numeros))).toBe(NUEVO);
    },
  );

  it.each([
    ['cambia solo la última cifra', '1234 5678 9013'],
    ['cambia solo la primera', '2234 5678 9012'],
    ['empieza como termina el otro', '9012 3333 4444'],
    ['termina como empieza el otro', '2222 3333 1234'],
    ['es el otro corrido', '9012 1234 5678'],
  ])('aunque se parezcan: %s', (_, nuevo) => {
    for (const pegado of [nuevo, nuevo.replace(/ /g, '')]) {
      expect(queda(VIEJO, pegar(VIEJO, FIN, pegado))).toBe(nuevo);
      expect(queda(VIEJO, pegar(VIEJO, 0, pegado))).toBe(nuevo);
      // Seleccionado todo, y pegado encima.
      expect(queda(VIEJO, pegado)).toBe(nuevo);
    }
    for (const sitio of SITIOS) {
      expect(queda(VIEJO, pegar(VIEJO, sitio, mensajeDelPanel(nuevo)))).toBe(nuevo);
    }
  });

  it('con pocas cifras distintas, que se confunden más: 4 000 pares al azar', () => {
    let semilla = 21;
    const cifra = (cuantas: number) => {
      semilla = (semilla * 48271) % 2147483647;
      return String(semilla % cuantas);
    };
    const mal: string[][] = [];
    for (let vez = 0; vez < 4000; vez += 1) {
      const uno = (cuantas: number) =>
        [4, 4, 4].map((n) => Array.from({ length: n }, () => cifra(cuantas)).join('')).join(' ');
      const [antes, nuevo] = [uno(2 + (vez % 3)), uno(2 + (vez % 3))];
      const pegados = [nuevo, nuevo.replace(/ /g, '')].flatMap((p) => [p + antes, antes + p, p]);
      const mensajes = SITIOS.map((sitio) => pegar(antes, sitio, mensajeDelPanel(nuevo)));
      for (const texto of [...pegados, ...mensajes]) {
        if (queda(antes, texto) !== nuevo) mal.push([antes, texto, queda(antes, texto)]);
      }
    }
    expect(mal.slice(0, 5)).toEqual([]);
  });

  it.each([VIEJO, '123456789012', MENSAJE])('pegar el mismo otra vez lo deja igual: «%s»', (mismo) => {
    for (const sitio of [0, FIN]) expect(queda(VIEJO, pegar(VIEJO, sitio, mismo))).toBe(VIEJO);
    expect(queda(VIEJO, mismo)).toBe(VIEJO);
  });

  it('sobre un trozo seleccionado, o sobre uno a medio escribir', () => {
    for (const pegado of [NUEVO, SEGUNDO]) {
      expect(queda(VIEJO, `1234 ${pegado}`)).toBe(NUEVO);
      expect(queda('1234 5678 901', `1234 5678 901${pegado}`)).toBe(NUEVO);
      expect(queda('hola', `hola${pegado}`)).toBe(NUEVO);
    }
  });

  it('un mensaje sin código no cambia el de antes por otro: queda ese, o todo a la vista', () => {
    const sinCodigo = mensajeDelPanel('(ya no está)');
    expect(queda(VIEJO, pegar(VIEJO, FIN, sinCodigo))).toBe(VIEJO);
    expect(queda(VIEJO, pegar(VIEJO, 0, sinCodigo))).toBe(VIEJO);
    for (const sitio of SITIOS.slice(1, -1)) {
      const texto = pegar(VIEJO, sitio, sinCodigo);
      expect(queda(VIEJO, texto)).toBe(texto);
    }
    // Encima de todo: queda lo pegado, y el botón dirá cuántos números son.
    expect(queda(VIEJO, sinCodigo)).toBe(sinCodigo);
  });

  it.each(['2222333344445', '1999988887777', '2222333344442', '1999988887772', '2222 3333 44442'])(
    '13 cifras, «%s», no son un código: quedan como están',
    (trece) => {
      // Encima de todo, detrás y delante.
      for (const texto of [trece, VIEJO + trece, trece + VIEJO]) {
        expect(queda(VIEJO, texto)).toBe(texto);
      }
    },
  );
});

describe('CA-18 · corregir a mano', () => {
  it('borrar una cifra y escribir otra, en cualquier sitio', () => {
    for (const sitio of SITIOS.filter((i) => /[0-9]/.test(VIEJO[i] ?? ''))) {
      const sinElla = VIEJO.slice(0, sitio) + VIEJO.slice(sitio + 1);
      expect(queda(VIEJO, sinElla)).toBe(sinElla);
      const corregido = pegar(sinElla, sitio, '7');
      expect(queda(sinElla, corregido)).toBe(corregido);
    }
  });

  it('una cifra de más queda a la vista, y al borrarla vuelve el código', () => {
    const deMas = `${VIEJO}3`;
    expect(queda(VIEJO, deMas)).toBe(deMas);
    expect(queda(deMas, VIEJO)).toBe(VIEJO);
  });

  it('borrar todo de a una y escribir otro', () => {
    let hay = VIEJO;
    while (hay) hay = queda(hay, hay.slice(0, -1));
    for (const cifra of '222233334444') hay = queda(hay, hay + cifra);
    expect(hay).toBe(NUEVO);
    expect(queda(VIEJO, '')).toBe('');
  });
});
