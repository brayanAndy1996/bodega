// Ajustes (003, CA-17; plan.md, «Pantallas», 18). «Salir» se prueba en sesion.test.tsx.
import { screen, waitFor } from 'expo-router/testing-library';

import { color } from '../diseno';
import { colorDe, enRojo } from '../productos/tests/stock';
import { type EnCola, escribirVentasDeLa006, ventaGuardada } from '../ventas/tests/archivos';
import {
  AVISO_YA_ESTABAN,
  hayAvisoYaEstaban,
  rechazada,
  TEXTO_014,
  yaGuardada,
  yaVista,
} from '../ventas/tests/marcadas';
import { boton, cerrar, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { GASEOSA } from '../ventas/tests/ventas';
import {
  abrirApp,
  almacen,
  avanzar,
  avisos,
  DISPOSITIVO,
  expuestoEnAlgunLado,
  irAAjustes,
  MENSAJE,
  nombresTocables,
  prepararCelular,
  TOKEN,
  tocable,
  tocablesChicos,
  tocar,
  uuid,
  irALaLista,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

const NOMBRE = 'Bodega La Esquina inventada';
const TEXTOS = [
  'Ajustes',
  'Tus datos están guardados en internet',
  'Si pierdes o cambias tu celular, entra con tu número y tu PIN.',
  NOMBRE,
  'Nombre de tu bodega',
  // 022, CA-19: la fila del plan. Su detalle, en `plan/mi-plan.test.tsx`.
  'Mi plan',
  // 023, CA-15: la de los vendedores. Su detalle, en `vendedores/lista.test.tsx`.
  'Vendedores',
  // 018, CA-17 y CA-21: los nombres automáticos y el tamaño de las etiquetas, que empieza en A4.
  'Nombres automáticos',
  'Los busca en internet por su código',
  'Tamaño de etiquetas',
  'Hoja A4',
  // 028, CA-9: la fila de la tiquetera.
  'Tiquetera',
  'Conecta una para imprimir tus ventas',
  'Cambiar mi PIN',
  'Te pedirá el PIN de ahora',
  // 013, CA-18: la fila de los celulares.
  'Celulares con tu cuenta',
  'Mira cuáles están abiertos',
  'Salir',
  'Para volver necesitas tu celular y tu PIN',
  'La app se abre sin pedir tu PIN. Ponle clave a la pantalla de tu celular.',
];

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  almacen.set('dispositivo', DISPOSITIVO);
  almacen.set('sesion', JSON.stringify({ token: TOKEN, bodega: { id: uuid(1), nombre: NOMBRE } }));
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const verTextos = () => {
  for (const texto of TEXTOS) {
    expect(screen.queryAllByText(texto).length ? texto : `falta: ${texto}`).toBe(texto);
  }
};

describe('CA-17 · Ajustes', () => {
  it('tiene los textos del diseño, con el nombre de la bodega, sin el token', async () => {
    await irAAjustes();
    verTextos();
    // 018, CA-20: de dónde vienen los nombres, con su licencia. La frase va con dos enlaces dentro.
    expect(leido()).toMatch(
      /Los nombres automáticos vienen de ?Open Food Facts ?, con la licencia ?ODbL ?\./,
    );
    expect(avisos()).toEqual([]);
    expect(screen.queryByText(MENSAJE.pinCambiado)).toBeNull();
    expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  });

  it('solo se tocan «Volver», las filas, menos la de la bodega, y los dos enlaces de la nota: ni una barra inferior', async () => {
    await irAAjustes();
    // 018: «Nombres automáticos», «Tamaño de etiquetas» y los enlaces a la fuente y la licencia. 022: «Mi
    // plan». 023: «Vendedores».
    expect(nombresTocables().sort()).toEqual([
      'Cambiar mi PIN', 'Celulares con tu cuenta', 'Mi plan', 'Nombres automáticos', 'ODbL', 'Open Food Facts',
      'Salir', 'Tamaño de etiquetas', 'Tiquetera', 'Vendedores', 'Volver',
    ]);
  });

  it('sin conexión abre igual y muestra el nombre guardado', async () => {
    servidor.responder('listar_productos', 'sin_conexion');
    await abrirApp();
    await screen.findByText(MENSAJE.sinConexion);
    await tocar('Ajustes');
    await tocable('Cambiar mi PIN');
    verTextos();
    expect(screen.queryByText(MENSAJE.sinConexion)).toBeNull();
  });

  it('también abre mientras la lista todavía está cargando', async () => {
    servidor.responder('listar_productos', 'colgado');
    await abrirApp();
    await tocar('Ajustes');
    await tocable('Cambiar mi PIN');
    verTextos();
  });

  it('«Volver» regresa a la lista', async () => {
    await irAAjustes();
    await tocar('Volver');
    await irALaLista();
    expect(await screen.findByText('Leche inventada')).toBeOnTheScreen();
    expect(screen.getByRole('header', { name: 'Productos' })).toBeOnTheScreen();
    await tocar('Inicio');
    expect(await tocable('Ajustes')).toBeOnTheScreen();
  });
});

describe('014, CA-24 · las que ya estaban en las cuentas', () => {
  const NO_ENTRARON = 'Ventas que no entraron a tus cuentas';
  async function con(...cola: EnCola[]) {
    escribirVentasDeLa006({ cola }, uuid(1));
    const app = await abrirApp();
    await avanzar(1000);
    await tocar('Ajustes');
    await tocable('Cambiar mi PIN');
    return app;
  }

  it('una: lo dice en gris, donde van las que no entraron, y al tocarla se abre', async () => {
    const app = await con(yaGuardada(1));
    // El texto puede ir en dos líneas, como las demás filas.
    await waitFor(() =>
      expect(leido()).toMatch(/1 venta ya estaba en tus cuentas\.? Toca para verla\./),
    );
    expect(leido()).not.toMatch(/no entr|cuaderno|S\/ 3\.00/);
    expect(enRojo()).toEqual([]);
    expect(colorDe(AVISO_YA_ESTABAN)).not.toBe(color.ambar);
    const nombres = nombresTocables();
    const puesto = nombres.findIndex((n) => AVISO_YA_ESTABAN.test(n));
    expect([nombres[puesto - 1], nombres[puesto + 1]]).toEqual(['Tiquetera', 'Cambiar mi PIN']);
    await pulsar(AVISO_YA_ESTABAN);
    expect(app.getPathname()).toBe('/por-enviar');
    await seLee(TEXTO_014.yaEstaba);
  });

  it('tres, en plural', async () => {
    await con(yaGuardada(1), yaGuardada(2), yaGuardada(3));
    await waitFor(() =>
      expect(leido()).toMatch(/3 ventas ya estaban en tus cuentas\.? Toca para verlas\./),
    );
  });

  it('se toca con 48 puntos o más', async () => {
    await con(yaGuardada(1));
    await boton(AVISO_YA_ESTABAN);
    expect(tocablesChicos()).toEqual([]);
  });

  it('con otra no aceptada manda la fila de siempre', async () => {
    await con(yaGuardada(1), rechazada(8));
    await seLee(NO_ENTRARON, '1 venta · S/ 12.00');
    expect(hayAvisoYaEstaban()).toBe(false);
  });

  it('con otra por enviar manda el aviso de siempre; cuando sale, se dice', async () => {
    servidor.cortado = true;
    await con(yaGuardada(1), ventaGuardada(5, 300, [[GASEOSA, 1]]));
    await seLee('Falta enviar 1 venta');
    expect(hayAvisoYaEstaban()).toBe(false);
    servidor.cortado = false;
    servidor.productos = [...servidor.productos, GASEOSA];
    await avanzar(31_000);
    await boton(AVISO_YA_ESTABAN);
    expect(leido()).not.toContain('Falta enviar');
  });

  it('con «Ya la vi» se quita, también al abrir la app otra vez', async () => {
    const app = await con(yaGuardada(1));
    await pulsar(AVISO_YA_ESTABAN);
    await pulsar(TEXTO_014.yaLaVi);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/ajustes');
    for (const vez of ['al volver', 'al reabrir']) {
      if (vez === 'al reabrir') {
        await cerrar();
        await abrirApp();
        await avanzar(1000);
        await tocar('Ajustes');
      }
      await tocable('Cambiar mi PIN');
      expect(hayAvisoYaEstaban()).toBe(false);
      expect(leido()).not.toContain(NO_ENTRARON);
    }
  });

  it('las que ya se habían apartado antes no salen de ningún modo', async () => {
    await con(yaVista(1), yaVista(2));
    expect(hayAvisoYaEstaban()).toBe(false);
    expect(leido()).not.toContain(NO_ENTRARON);
  });
});
