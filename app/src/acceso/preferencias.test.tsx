// Lo que el celular prefiere (spec 018): CA-17, CA-20 en «Ajustes» y CA-21. La clave y su forma, de
// contrato/valores.md, «En el celular».
import { fireEvent, screen } from 'expo-router/testing-library';
import { Dimensions, Linking } from 'react-native';

import { conControl, unProducto } from '../productos/tests/datos';
import { contrasteBajo, reabrirSinInternet, salirDeCasilla } from '../productos/tests/pantallas';
import {
  abrirApp,
  almacen,
  almacenado,
  avanzar,
  avisos,
  escribir,
  fallas,
  guardarSesion,
  irAAjustes,
  letrasChicas,
  llenarIngreso,
  prepararCelular,
  tocable,
  tocablesChicos,
  tocar,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

const PAN = unProducto(1, { nombre: 'Pan francés', codigo: conControl('200000000001') });
const NO_SE_GUARDO = 'Tu celular no pudo guardarlo. Toca otra vez.';
const A = '7750182002837';

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  guardarSesion();
  servidor.productos = [PAN];
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const llave = () => screen.getByRole('switch', { name: 'Nombres automáticos' });
const encendida = () =>
  (llave().props.accessibilityState as { checked: boolean }).checked;
const filaDeTamano = () => screen.getByRole('button', { name: 'Tamaño de etiquetas' });
const marcado = () =>
  screen
    .getAllByRole('radio')
    .filter((r) => (r.props.accessibilityState as { checked: boolean }).checked)
    .map((r) => r.props.accessibilityLabel as string);
const guardado = () => almacen.get('preferencias');
const veces = () => almacenado.filter((t) => t.startsWith('preferencias=')).length;

async function tocarLlave() {
  await fireEvent.press(llave());
  await avanzar(300);
}
async function elegirTamano(nombre: string) {
  await fireEvent.press(screen.getByRole('radio', { name: nombre }));
  await avanzar(300);
}
async function aEtiquetas() {
  await fireEvent.press(filaDeTamano());
  await avanzar(300);
}

describe('CA-17 y CA-21 · «Ajustes»', () => {
  it('al principio: nombres encendidos y Hoja A4, sin haber guardado nada', async () => {
    await irAAjustes();
    expect(encendida()).toBe(true);
    expect(filaDeTamano().props.accessibilityHint).toBe('Hoja A4');
    expect(screen.getByText('Los busca en internet por su código')).toBeOnTheScreen();
    expect(guardado()).toBeUndefined();
  });

  it('apagar y encender se guarda, y apagado no se piden nombres', async () => {
    await irAAjustes();
    await tocarLlave();
    expect(encendida()).toBe(false);
    expect(guardado()).toBe('{"nombres":false,"tamano":"a4"}');
    await tocar('Volver');
    await tocar('Productos');
    await tocar('Producto nuevo');
    await escribir('Código de barras', A);
    await salirDeCasilla('Código de barras');
    await avanzar(6000);
    expect(servidor.de('buscar_nombre')).toEqual([]);
    await tocar('Volver');
    await tocar('Inicio');
    await tocar('Ajustes');
    await avanzar(300);
    expect(encendida()).toBe(false);
    await tocarLlave();
    expect(encendida()).toBe(true);
    expect(guardado()).toBe('{"nombres":true,"tamano":"a4"}');
  });

  it('«Tamaño de etiquetas» abre «Etiquetas»; lo elegido queda y se ve al volver', async () => {
    const app = await abrirApp();
    await tocar('Ajustes');
    await tocable('Cambiar mi PIN');
    await aEtiquetas();
    expect(app.getPathname()).toBe('/etiquetas');
    expect(marcado()).toEqual(['Hoja A4']);
    await elegirTamano('Carta');
    expect(guardado()).toBe('{"nombres":true,"tamano":"carta"}');
    await tocar('Volver');
    await avanzar(300);
    expect(filaDeTamano().props.accessibilityHint).toBe('Carta');
    await aEtiquetas();
    expect(marcado()).toEqual(['Carta']);
  });

  it('cambiar el tamaño no enciende los nombres apagados', async () => {
    almacen.set('preferencias', '{"nombres":false}');
    await irAAjustes();
    await aEtiquetas();
    await elegirTamano('Etiquetera');
    expect(guardado()).toBe('{"nombres":false,"tamano":"etiquetera"}');
  });

  it('siguen tras «Salir» y volver a entrar', async () => {
    const app = await abrirApp();
    await tocar('Ajustes');
    await tocable('Cambiar mi PIN');
    await tocarLlave();
    await aEtiquetas();
    await elegirTamano('Carta');
    await tocar('Volver');
    await avanzar(300);
    await tocar('Salir');
    await avanzar(500);
    expect(app.getPathname()).toBe('/');
    expect(almacen.has('sesion')).toBe(false);
    expect(guardado()).toBe('{"nombres":false,"tamano":"carta"}');
    await tocar('Ya tengo cuenta');
    await llenarIngreso();
    await tocar('Ingresar');
    await avanzar(500);
    await tocar('Ajustes');
    await tocable('Cambiar mi PIN');
    expect(encendida()).toBe(false);
    expect(filaDeTamano().props.accessibilityHint).toBe('Carta');
  });

  it.each([
    'no es json',
    'null',
    '7',
    '"carta"',
    '[]',
    '{}',
    '{"nombres":"no","tamano":"oficio"}',
    '{"nombres":0,"tamano":"A4"}',
  ])('con «%s» guardado vale lo del principio', async (texto) => {
    almacen.set('preferencias', texto);
    await irAAjustes();
    expect(encendida()).toBe(true);
    expect(filaDeTamano().props.accessibilityHint).toBe('Hoja A4');
    await tocarLlave();
    expect(guardado()).toBe('{"nombres":false,"tamano":"a4"}');
  });

  it('si no se pueden leer, vale lo del principio y no se escribe encima', async () => {
    almacen.set('preferencias', '{"nombres":false,"tamano":"carta"}');
    fallas.leer.add('preferencias');
    await irAAjustes();
    expect(encendida()).toBe(true);
    expect(filaDeTamano().props.accessibilityHint).toBe('Hoja A4');
    await tocarLlave();
    expect(avisos()).toEqual([NO_SE_GUARDO]);
    expect(guardado()).toBe('{"nombres":false,"tamano":"carta"}');
    expect(veces()).toBe(0);
  });

  it('si no se puede guardar lo dice, la llave no cambia, y al poder se quita', async () => {
    fallas.guardar.add('preferencias');
    await irAAjustes();
    await tocarLlave();
    expect(avisos()).toEqual([NO_SE_GUARDO]);
    expect(encendida()).toBe(true);
    fallas.guardar.clear();
    await tocarLlave();
    expect(avisos()).toEqual([]);
    expect(encendida()).toBe(false);
  });

  it('en «Etiquetas», si no se puede guardar lo dice y vale por esta vez', async () => {
    fallas.guardar.add('preferencias');
    await irAAjustes();
    await aEtiquetas();
    await elegirTamano('Carta');
    expect(avisos()).toEqual([NO_SE_GUARDO]);
    expect(marcado()).toEqual(['Carta']);
    expect(guardado()).toBeUndefined();
  });

  it('dos cambios seguidos en un celular lento quedan los dos', async () => {
    await irAAjustes();
    await aEtiquetas();
    const { demora } = jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo');
    demora.ms = 500;
    await fireEvent.press(screen.getByRole('radio', { name: 'Etiquetera' }));
    await fireEvent.press(screen.getByRole('radio', { name: 'Carta' }));
    await avanzar(5000);
    expect(marcado()).toEqual(['Carta']);
    expect(guardado()).toBe('{"nombres":true,"tamano":"carta"}');
  });
});

describe('CA-20 · «Ajustes» dice siempre de dónde vienen', () => {
  const enlaces = async () => {
    const abrir = jest.spyOn(Linking, 'openURL').mockResolvedValue(undefined);
    abrir.mockClear();
    await fireEvent.press(screen.getByRole('link', { name: 'Open Food Facts' }));
    await fireEvent.press(screen.getByRole('link', { name: 'ODbL' }));
    expect(abrir.mock.calls).toEqual([
      ['https://world.openfoodfacts.org'],
      ['https://opendatacommons.org/licenses/odbl/1-0/'],
    ]);
  };

  it('con los nombres encendidos, con sus dos enlaces', async () => {
    await irAAjustes();
    expect(screen.getByText('Los nombres automáticos vienen de')).toBeOnTheScreen();
    await enlaces();
  });

  it('apagados y sin internet, también', async () => {
    almacen.set('preferencias', '{"nombres":false,"tamano":"a4"}');
    await abrirApp();
    await avanzar(500);
    await reabrirSinInternet(servidor);
    await tocar('Inicio');
    await tocar('Ajustes');
    await tocable('Cambiar mi PIN');
    expect(screen.getByText('Los nombres automáticos vienen de')).toBeOnTheScreen();
    await enlaces();
  });

  it('si el celular no puede abrir un enlace, no pasa nada', async () => {
    const abrir = jest.spyOn(Linking, 'openURL').mockRejectedValue(new Error('sin navegador'));
    await irAAjustes();
    await fireEvent.press(screen.getByRole('link', { name: 'ODbL' }));
    await avanzar(300);
    expect(abrir).toHaveBeenCalled();
    expect(avisos()).toEqual([]);
  });

  it.each([
    [390, 844],
    [360, 640],
  ])('en %i × %i: 48, letra 14 y contraste', async (width, height) => {
    const antes = Dimensions.get('window');
    Dimensions.set({ window: { ...antes, width, height } });
    await irAAjustes();
    expect(tocablesChicos()).toEqual([]);
    expect(letrasChicas()).toEqual([]);
    expect(contrasteBajo()).toEqual([]);
    Dimensions.set({ window: antes });
  });
});
