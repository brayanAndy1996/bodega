// El enlace y abrir WhatsApp (spec 012, CA-3, CA-5 y CA-9; contrato/valores.md, «El enlace»).
// Celulares y nombres inventados.
import { Alert, Linking } from 'react-native';

import { abrirWhatsapp, enlaceDeWhatsapp } from './whatsapp';

const RECORDATORIO =
  'Hola. Le saluda Bodega Rosita.\nLe recordamos que tiene S/\u00a029.50 por pagar.\nSi ya pagó, no tome en cuenta este mensaje. ¡Gracias!';
/** Letra por letra, de valores.md. */
const ENLACE =
  'https://wa.me/51987654321?text=Hola.%20Le%20saluda%20Bodega%20Rosita.%0ALe%20recordamos%20que%20tiene%20S%2F%C2%A029.50%20por%20pagar.%0ASi%20ya%20pag%C3%B3%2C%20no%20tome%20en%20cuenta%20este%20mensaje.%20%C2%A1Gracias!';

const METODOS = ['log', 'info', 'warn', 'error', 'debug', 'trace'] as const;
let abrir: jest.SpyInstance;
let escrito: jest.SpyInstance[];
beforeEach(() => {
  abrir = jest.spyOn(Linking, 'openURL');
  abrir.mockReset().mockResolvedValue(true);
  escrito = [
    ...METODOS.map((m) => jest.spyOn(console, m).mockImplementation(() => {})),
    jest.spyOn(Alert, 'alert'),
  ];
});
afterEach(() => jest.restoreAllMocks());
const loEscrito = () => escrito.flatMap((espia) => espia.mock.calls as unknown[][]);

describe('CA-5 y CA-3 · el enlace', () => {
  it('el recordatorio al 987 654 321, letra por letra', () => {
    expect(enlaceDeWhatsapp('987654321', RECORDATORIO)).toBe(ENLACE);
  });

  it('sin celular no lleva número: WhatsApp pregunta a quién', () => {
    expect(enlaceDeWhatsapp(null, 'Hola')).toBe('https://wa.me/?text=Hola');
  });

  it.each([
    ['&', 'Pan & Vino', 'Pan%20%26%20Vino'],
    ['#', 'Caja #3', 'Caja%20%233'],
    ['%', 'Leche 100%', 'Leche%20100%25'],
    ['? y =', '¿a=b?', '%C2%BFa%3Db%3F'],
    ['+', '1+1', '1%2B1'],
    ['tildes y eñe', 'Ñandú', '%C3%91and%C3%BA'],
    ['un emoji', 'Ya 🙏', 'Ya%20%F0%9F%99%8F'],
    ['saltos', 'uno\ndos\r\ntres', 'uno%0Ados%0D%0Atres'],
  ])('con %s, el texto viaja entero', (_, texto, codificado) => {
    const enlace = enlaceDeWhatsapp('987654321', texto);
    expect(enlace).toBe(`https://wa.me/51987654321?text=${codificado}`);
    expect(decodeURIComponent(enlace.split('?text=')[1]!)).toBe(texto);
  });
});

describe('CA-9 · abrir', () => {
  it('pide abrir justo ese enlace, una vez', async () => {
    await expect(abrirWhatsapp('987654321', RECORDATORIO)).resolves.toBe('abierto');
    expect(abrir.mock.calls).toEqual([[ENLACE]]);
    expect(loEscrito()).toEqual([]);
  });

  it('si Android rechaza con el enlace entero en su error, dice «fallo» y no lo escribe', async () => {
    abrir.mockImplementation((url: string) =>
      Promise.reject(new Error(`Could not open URL '${url}': No Activity found to handle Intent`)),
    );
    await expect(abrirWhatsapp('987654321', RECORDATORIO)).resolves.toBe('fallo');
    expect(loEscrito()).toEqual([]);
  });

  it('si `openURL` lanza en el acto, tampoco sale de ahí', async () => {
    abrir.mockImplementation((url: string) => {
      throw new Error(url);
    });
    await expect(abrirWhatsapp('987654321', RECORDATORIO)).resolves.toBe('fallo');
    expect(loEscrito()).toEqual([]);
  });

  // Los nombres llegan del servidor ya limpios: esto solo comprueba que un texto roto no tumba nada.
  it('con un emoji cortado a la mitad no lanza ni escribe nada', async () => {
    const resultado = await abrirWhatsapp(null, 'Pan \ud83d');
    expect(['abierto', 'fallo']).toContain(resultado);
    expect(abrir).toHaveBeenCalledTimes(resultado === 'abierto' ? 1 : 0);
    expect(loEscrito()).toEqual([]);
  });
});
