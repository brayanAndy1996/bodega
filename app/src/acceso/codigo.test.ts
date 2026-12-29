// CA-18 (spec 021): sacar el código de lo que se pega (contrato/valores.md, «Leer el código»). El mensaje es
// el mismo que las pruebas del panel comprueban que arma: así los dos programas no se separan.
//
// `acceso/codigo.ts` exporta `leerCodigo(texto)`: las 12 cifras juntas, o `null` si no hay un código.
import { mensajeDelPanel } from './tests/mensaje-del-panel';

const leer = (texto: string) =>
  jest
    .requireActual<{ leerCodigo: (texto: string) => string | null }>('./codigo')
    .leerCodigo(texto);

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
  ['un guion entre espacios', '1234 - 5678 - 9012'],
  ['puntos', '1234.5678.9012'],
  ['letras en medio', '1234 5678 9O12'],
  ['cifras que no son del 0 al 9', '١٢٣٤ ٥٦٧٨ ٩٠١٢'],
  ['el mensaje sin su código', mensajeDelPanel('(ya no está)')],
])('CA-18 · %s no es un código', (_, texto) => {
  expect(leer(texto)).toBeNull();
});
