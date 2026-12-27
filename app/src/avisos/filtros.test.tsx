// Los filtros de «Productos» y lo que dice cada fila (spec 017: CA-9; CA-8 para «no pudo cerrar la
// sesión»; contrato/valores.md, «Textos en la app»).
import { screen } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  error,
  escribir,
  fallas,
  letrasChicas,
  MENSAJE,
  prepararCelular,
  tocablesChicos,
} from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { colorDe, ROJO } from '../productos/tests/stock';
import { abrirInicio, leido, pulsar } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import { GASEOSA, LECHE, MANTEQUILLA, TABLA, TXT, YOGURT } from './tests/apoyo';
import { renglones } from './tests/pantallas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const HOY = Date.parse('2026-12-22T15:42:00Z');
let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const BUSCAR = 'Buscar por nombre o código';
async function abrirProductos(lista = TABLA) {
  const app = await abrirInicio(servidor, lista);
  await pulsar('Productos');
  return app;
}
/** Las tarjetas a la vista, sin el precio: «nombre, lo que dice». */
const tarjetas = () =>
  screen
    .queryAllByRole('button', { name: /, S\/\s/ })
    .map((e) => String(e.props.accessibilityLabel).replace(/, S\/\s.*$/, '').replace(/\u00a0/g, ' '));
const filtros = () =>
  screen
    .queryAllByRole('button', { name: /^(Todos|Se acaban|Por vencer)( · \d+)?$/ })
    .map((e) => String(e.props.accessibilityLabel));
const elegido = () =>
  screen
    .queryAllByRole('button', { name: /^(Todos|Se acaban|Por vencer)/, selected: true })
    .map((e) => String(e.props.accessibilityLabel));

describe('CA-9 · «Se acaban» y «Por vencer»', () => {
  it('dicen cuántos, y «Productos» se abre en «Todos»', async () => {
    await abrirProductos();
    expect(filtros()).toEqual(['Todos', 'Se acaban · 6', 'Por vencer · 5']);
    expect(elegido()).toEqual(['Todos']);
  });

  it('«Se acaban» muestra los 6, con «Solo quedan» en rojo en los que les queda algo', async () => {
    await abrirProductos();
    await pulsar('Se acaban · 6');
    expect(elegido()).toEqual(['Se acaban · 6']);
    expect(tarjetas().sort()).toEqual(
      [
        'Arroz Costeño 1 kg, Agotado',
        'Galletas Soda x 6, Solo quedan 15',
        'Gaseosa 500 ml, Solo quedan 2',
        'Mantequilla, Solo queda 1',
        'Pan francés, Faltan registrar 2',
        'Papa amarilla, Solo quedan 2.5 kg',
      ].sort(),
    );
    for (const texto of ['Solo quedan 2', 'Solo queda 1', /^Solo quedan 2\.5\skg$/]) {
      expect(colorDe(texto)).toBe(ROJO);
    }
  });

  it('«Por vencer» va por fecha y dice cuándo, en lugar del stock', async () => {
    await abrirProductos();
    await pulsar('Por vencer · 5');
    expect(tarjetas()).toEqual([
      'Mantequilla, Venció hace 2 días',
      'Jugo de manzana 1 L, Venció ayer',
      'Huevo, Vence hoy',
      'Queso fresco, Vence en 3 días',
      'Yogurt, Vence en 15 días',
    ]);
  });

  it('el de mañana dice «Vence mañana»', async () => {
    await abrirProductos([{ ...LECHE, vence: '2026-12-23' }]);
    await pulsar('Por vencer · 1');
    expect(tarjetas()).toEqual(['Leche Gloria 400 g, Vence mañana']);
  });

  it('se combinan con buscar, y buscar no cambia los números', async () => {
    await abrirProductos();
    await pulsar('Se acaban · 6');
    await escribir(BUSCAR, 'pan');
    await avanzar(300);
    expect(tarjetas()).toEqual(['Pan francés, Faltan registrar 2']);
    expect(filtros()).toEqual(['Todos', 'Se acaban · 6', 'Por vencer · 5']);
    await pulsar('Por vencer · 5');
    await escribir(BUSCAR, 'u');
    await avanzar(300);
    expect(tarjetas()).toEqual([
      'Mantequilla, Venció hace 2 días',
      'Jugo de manzana 1 L, Venció ayer',
      'Huevo, Vence hoy',
      'Queso fresco, Vence en 3 días',
      'Yogurt, Vence en 15 días',
    ]);
    await escribir(BUSCAR, 'gaseosa');
    await avanzar(300);
    expect(tarjetas()).toEqual([]);
    expect(leido()).toContain('No encontramos ese producto.');
    expect(leido()).not.toContain(TXT.nadaVence);
  });

  it('en 0 van sin número, y vacíos dicen lo de «Avisos»', async () => {
    await abrirProductos([LECHE]);
    expect(filtros()).toEqual(['Todos', 'Se acaban', 'Por vencer']);
    await pulsar('Se acaban');
    expect(leido()).toContain(TXT.nadaSeAcaba);
    await pulsar('Por vencer');
    expect(leido()).toContain(TXT.nadaVence);
    await escribir(BUSCAR, 'zzz');
    await avanzar(300);
    expect(leido()).toContain('No encontramos ese producto.');
    expect(leido()).not.toContain(TXT.nadaVence);
  });

  it('sin ningún producto en el celular no salen', async () => {
    await abrirProductos([]);
    expect(filtros()).toEqual([]);
    expect(leido()).toContain(TXT.vacia);
  });

  it('al volver a entrar se abre otra vez en «Todos»', async () => {
    await abrirProductos();
    await pulsar('Por vencer · 5');
    await pulsar('Inicio');
    await pulsar('Productos');
    expect(elegido()).toEqual(['Todos']);
  });

  it('al buscar en «Inicio», la tarjeta también dice «Solo quedan 2»', async () => {
    await abrirInicio(servidor, [GASEOSA, MANTEQUILLA, YOGURT]);
    await escribir(BUSCAR, 'a');
    await avanzar(300);
    expect(leido()).toContain('Solo quedan 2');
    expect(leido()).toContain('Solo queda 1');
    expect(leido()).not.toContain('Solo quedan 4');
    expect(colorDe('Solo quedan 2')).toBe(ROJO);
  });

  it('a 360 los filtros son de 48 y con letra de 14', async () => {
    await abrirProductos();
    expect(tocablesChicos()).toEqual([]);
    expect(letrasChicas()).toEqual([]);
  });
});

describe('CA-8 · «Productos» si no pudo cerrar la sesión', () => {
  it('no muestra productos ni cifras, y sí el aviso', async () => {
    await abrirInicio(servidor, TABLA);
    fallas.borrar.add('sesion');
    servidor.responder('listar_productos', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    await pulsar('Productos');
    await avanzar(1000);
    expect(almacen.has('sesion')).toBe(true);
    expect({
      aviso: renglones().includes(TXT.noPudoCerrar),
      productos: tarjetas(),
      cifras: filtros().filter((f) => /\d/.test(f)),
    }).toEqual({ aviso: true, productos: [], cifras: [] });
  });
});
