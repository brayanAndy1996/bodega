// 03d Escanear vendiendo (spec 006, CA-16, CA-17, CA-18 y CA-20; valores.md, «Escanear»).
import { fireEvent, screen, within } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import {
  avanzar,
  cambiarEstado,
  escribir,
  prepararCelular,
  tocable,
  tocar,
  nombresTocables,
} from '../acceso/tests/apoyo';
import { unProducto } from '../productos/tests/datos';
import { camaraEncendida, TEXTO } from '../productos/tests/pantallas';
import { textos } from '../productos/tests/stock';
import { dibujos, enfocar } from '../tests/expo-camera';
import { AVISO_DE_STOCK, AVISO_DE_VENTA } from '../tests/valores-venta';
import {
  abrirInicio,
  boton,
  botones,
  escanear,
  irAEscanear,
  leido,
  lineas,
  pulsar,
  seLee,
  tarjetaVerde,
  VER_VENTA,
  vender,
  vibraciones,
} from './tests/pantallas';
import { GASEOSA, laVenta, LECHE, PAN, PAPA, TIENDA, VELA } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

/** Un código que la bodega no tiene, y uno que puso otra tienda. */
const NUEVO = '7750182002837';
const AJENO = '2000000000015';

async function escaner(lista = TIENDA) {
  const app = await abrirInicio(servidor, lista);
  await irAEscanear();
  return app;
}

/** Lee el código sin dejar pasar antes ningún tiempo. */
async function leer(codigo: string) {
  await enfocar(codigo);
  await avanzar(300);
}

async function escribirNumero(numero: string) {
  if (!screen.queryByLabelText('Número del código')) await tocar('Escribir el número');
  await escribir('Número del código', numero);
  await pulsar('Buscar');
}

const conVenta = () => botones(VER_VENTA).length;

describe('CA-16 · un producto entra', () => {
  it('suma 1: tarjeta verde, «Van 1», la lista de la venta, el botón y una vibración', async () => {
    const vibro = vibraciones();
    await escaner();
    expect(conVenta()).toBe(0);
    expect(screen.queryByText('En esta venta')).toBeNull();
    await escanear(LECHE);
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
    await boton(tarjetaVerde(LECHE.nombre));
    await seLee('S/ 4.50 · quedan 24', 'Van 1', 'En esta venta', '1 producto', '1 × S/ 4.50');
    await boton('Quitar uno');
    await boton(/^Ver venta · S\/\s4\.50$/);
    expect(vibro()).toEqual(['entró']);
  });

  it('«Van 2», «3 productos», y lo último que entró queda arriba', async () => {
    await escaner();
    await escanear(LECHE);
    await escanear(GASEOSA);
    await escanear(GASEOSA);
    await escanear(PAN);
    expect(lineas()).toEqual([
      [LECHE.nombre, 1],
      [GASEOSA.nombre, 2],
      [PAN.nombre, 1],
    ]);
    await seLee('Van 1', '3 productos', '2 × S/ 3.00', 'S/ 6.00');
    const todo = leido();
    const cuentas = ['1 × S/ 0.30', '2 × S/ 3.00', '1 × S/ 4.50'].map((c) => todo.indexOf(c));
    expect(cuentas).toEqual([...cuentas].sort((a, b) => a - b));
    expect(cuentas[0]).toBeGreaterThan(-1);
  });

  it('por cada entrada vibra una vez, y lo sin contar dice «sin contar»', async () => {
    const vibro = vibraciones();
    await escaner();
    await escanear(VELA);
    await seLee('S/ 1.00 · sin contar', 'Van 1');
    await escanear(VELA);
    await seLee('Van 2');
    expect(vibro()).toEqual(['entró', 'entró']);
  });

  it('la misma etiqueta quieta 10 segundos suma 1', async () => {
    const vibro = vibraciones();
    await escaner();
    for (let i = 0; i < 100; i += 1) {
      await enfocar(LECHE.codigo, 'ean13', 3);
      await avanzar(100);
    }
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
    expect(vibro()).toEqual(['entró']);
  });

  it('dos etiquetas juntas, mil lecturas: suman 1 cada una', async () => {
    await escaner();
    for (let i = 0; i < 500; i += 1) {
      await enfocar(LECHE.codigo);
      await enfocar(GASEOSA.codigo);
      if (i % 5 === 0) await avanzar(100);
    }
    expect(lineas()).toEqual([
      [LECHE.nombre, 1],
      [GASEOSA.nombre, 1],
    ]);
  });

  it('retirada 1 segundo y vuelta a mostrar, suma otro; con menos, no', async () => {
    await escaner();
    await enfocar(LECHE.codigo);
    await avanzar(900);
    await enfocar(LECHE.codigo);
    // La cuenta vuelve a empezar en la última lectura.
    await avanzar(900);
    await enfocar(LECHE.codigo);
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
    await avanzar(1000);
    await enfocar(LECHE.codigo);
    expect(lineas()).toEqual([[LECHE.nombre, 2]]);
  });

  it('leer otro en medio no hace contar de nuevo al primero', async () => {
    await escaner();
    await enfocar(LECHE.codigo);
    await avanzar(300);
    await enfocar(GASEOSA.codigo);
    await avanzar(300);
    await enfocar(LECHE.codigo);
    expect(lineas()).toEqual([
      [LECHE.nombre, 1],
      [GASEOSA.nombre, 1],
    ]);
  });

  it('«Escribir el número» suma 1 con cada «Buscar»', async () => {
    await escaner();
    await escribirNumero(LECHE.codigo);
    await escribirNumero(LECHE.codigo);
    expect(lineas()).toEqual([[LECHE.nombre, 2]]);
  });

  it('«Quitar uno» resta, y en 1 quita la línea', async () => {
    await escaner();
    await escanear(LECHE);
    await escanear(GASEOSA);
    await escanear(GASEOSA);
    await pulsar('Quitar uno');
    expect(lineas()).toEqual([
      [LECHE.nombre, 1],
      [GASEOSA.nombre, 1],
    ]);
    await seLee('Van 1');
    await pulsar('Quitar uno');
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
    await boton(/^Ver venta · S\/\s4\.50$/);
  });

  it('«Quitar uno» del único deja la venta vacía, sin botón', async () => {
    await escaner();
    await escanear(LECHE);
    await pulsar('Quitar uno');
    expect(lineas()).toEqual([]);
    expect(conVenta()).toBe(0);
    await tocable('Escribir el número');
  });

  it('las líneas abren la venta actual', async () => {
    const app = await escaner();
    await escanear(LECHE);
    await fireEvent.press(screen.getByText('1 × S/ 4.50'));
    await avanzar(300);
    expect(app.getPathname()).toBe('/venta');
  });

  it('el mismo recorrido llega desde «Ver venta»', async () => {
    const app = await escaner();
    await escanear(LECHE);
    await pulsar(VER_VENTA);
    expect(app.getPathname()).toBe('/venta');
    expect(camaraEncendida()).toBe(false);
  });

  it('CA-17 · tocar la tarjeta verde abre su detalle, y volver sigue escaneando', async () => {
    const app = await escaner();
    await escanear(LECHE);
    await pulsar(tarjetaVerde(LECHE.nombre));
    expect(app.getPathname()).toBe(`/producto/${LECHE.id}`);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/escanear');
    expect(camaraEncendida()).toBe(true);
    await escanear(LECHE);
    expect(lineas()).toEqual([[LECHE.nombre, 2]]);
  });
});

describe('CA-17 · lo que no entra', () => {
  async function conLeche() {
    const vibro = vibraciones();
    const app = await escaner();
    await escanear(LECHE);
    vibro();
    return { app, vibro };
  }

  const sigueLaVenta = async () => {
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
    await seLee('En esta venta', '1 × S/ 4.50');
    await boton(/^Ver venta · S\/\s4\.50$/);
  };

  it('no existe: el recuadro de 03b, la venta debajo y dos vibraciones', async () => {
    const { vibro } = await conLeche();
    for (let i = 0; i < 20; i += 1) await enfocar(NUEVO);
    await avanzar(500);
    await seLee(TEXTO.noExiste, NUEVO);
    await tocable('Crear producto');
    expect(botones(tarjetaVerde(LECHE.nombre))).toEqual([]);
    expect(vibro()).toEqual(['no entró']);
    await sigueLaVenta();
  });

  it('de otra tienda', async () => {
    const { vibro } = await conLeche();
    await leer(AJENO);
    await seLee(TEXTO.otraTienda, TEXTO.otraTiendaDetalle);
    expect(vibro()).toEqual(['no entró']);
    await sigueLaVenta();
  });

  it('buscando y sin internet: la venta sigue debajo y se puede seguir vendiendo', async () => {
    await conLeche();
    servidor.responder('listar_productos', 'colgado');
    await enfocar(NUEVO);
    await avanzar(1000);
    await seLee(TEXTO.buscando, '1 × S/ 4.50');
    await avanzar(2500);
    await seLee(TEXTO.noGuardado, TEXTO.noGuardadoDetalle);
    await sigueLaVenta();
    await escanear(LECHE);
    expect(lineas()).toEqual([[LECHE.nombre, 2]]);
  });

  it('«Crear producto» vuelve luego a Escanear, y hay que escanearlo', async () => {
    const { app } = await conLeche();
    await leer(NUEVO);
    await pulsar('Crear producto');
    await escribir('Nombre', 'Producto recién creado');
    await escribir('Precio de venta', '2');
    await pulsar('Guardar producto');
    await avanzar(1000);
    expect(app.getPathname()).toBe('/escanear');
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
    await escanear({ codigo: NUEVO });
    expect(lineas()).toEqual([
      [LECHE.nombre, 1],
      ['Producto recién creado', 1],
    ]);
  });

  // 008: por kilo ya no hay recuadro: se abre la hoja y nada entra hasta agregar.
  it('por kilo: se abre la hoja con su nombre, vibra como al entrar y la venta igual', async () => {
    const { app, vibro } = await conLeche();
    await escanear(PAPA);
    await seLee(PAPA.nombre, '¿Cuántos soles quiere?', 'Agregar a la venta');
    expect(leido()).not.toContain('Todavía no se puede');
    expect(botones('Ver producto')).toEqual([]);
    expect(vibro()).toEqual(['entró']);
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
    await pulsar('Cerrar');
    await sigueLaVenta();
    expect(app.getPathname()).toBe('/escanear');
  });

  it('por kilo con la venta vacía no la empieza', async () => {
    await escaner();
    await escanear(PAPA);
    await seLee('¿Cuántos soles quiere?');
    expect(lineas()).toEqual([]);
    expect(conVenta()).toBe(0);
  });

  const CREADO = unProducto(70, { nombre: 'Creado en otro celular', codigo: NUEVO, precio: 200 });

  it('uno que aparece en el servidor entra 1, aunque ya se haya leído otro', async () => {
    await escaner();
    servidor.otroCelular(CREADO);
    const soltar = servidor.retener('listar_productos');
    await enfocar(NUEVO);
    await avanzar(500);
    await leer(LECHE.codigo);
    soltar('normal');
    await avanzar(1000);
    expect(lineas().sort()).toEqual([
      [CREADO.nombre, 1],
      [LECHE.nombre, 1],
    ]);
  });

  it('si la persona ya salió de la pantalla, no entra', async () => {
    await escaner();
    servidor.otroCelular(CREADO);
    const soltar = servidor.retener('listar_productos');
    await enfocar(NUEVO);
    await avanzar(500);
    await pulsar('Volver');
    soltar('normal');
    await avanzar(1000);
    expect(lineas()).toEqual([]);
  });
});

describe('CA-18 · los topes al escanear', () => {
  it('pasar de 9999 no agrega y lo dice', async () => {
    const vibro = vibraciones();
    await escaner();
    await escanear(LECHE);
    expect(laVenta().cambiarCantidad(LECHE.id, 9_999)).toBe('listo');
    await avanzar(100);
    vibro();
    await escanear(LECHE);
    await seLee(AVISO_DE_VENTA.topeCantidad);
    expect(lineas()).toEqual([[LECHE.nombre, 9_999]]);
    expect(vibro()).toEqual(['no entró']);
  });
});

describe('CA-20 · el aviso de stock bajo la tarjeta', () => {
  it.each(AVISO_DE_STOCK)(
    'stock $stock (contado: $contado), se llevan $lleva: $aviso',
    async ({ stock, contado, lleva, aviso }) => {
      const p = unProducto(71, { nombre: 'Producto de la tabla', precio: 100, stock, contado });
      await escaner([p]);
      if (lleva > 1) await vender([p, lleva - 1]);
      await escanear(p);
      await seLee(`Van ${lleva}`);
      if (aviso) await seLee(aviso);
      else expect(leido()).not.toMatch(/Puedes venderlo igual/);
      // No pide ningún toque: se sigue escaneando.
      await escanear(p);
      expect(lineas()).toEqual([[p.nombre, lleva + 1]]);
    },
  );
});

describe('03d · la cámara con algo en la venta', () => {
  const altoDe = (e: TestInstance | null): number | undefined => {
    for (let n = e; n; n = n.parent) {
      const { height } = (StyleSheet.flatten(n.props.style as never) ?? {}) as {
        height?: number;
      };
      if (typeof height === 'number') return height;
    }
    return undefined;
  };

  it('mide 250 y lleva dentro «Escribir el número»', async () => {
    await escaner();
    await escanear(LECHE);
    const camara = screen.getByTestId('camara');
    expect(altoDe(camara)).toBe(250);
    let marco: TestInstance = camara;
    for (let n: TestInstance | null = camara; n; n = n.parent) {
      const estilo = (StyleSheet.flatten(n.props.style as never) ?? {}) as { height?: number };
      if (estilo.height === 250) {
        marco = n;
        break;
      }
    }
    expect(within(marco).getByRole('button', { name: 'Escribir el número' })).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.apunta)).toBeNull();
    await tocable('Prender la luz');
  });

  it('al escanear, la cámara no se vuelve a dibujar', async () => {
    await escaner();
    await escanear(LECHE);
    await avanzar(1000);
    const antes = dibujos.camara;
    await escanear(GASEOSA);
    await escanear(GASEOSA);
    await escanear(LECHE);
    for (let i = 0; i < 20; i += 1) await enfocar(LECHE.codigo);
    await pulsar('Quitar uno');
    expect(lineas()).toEqual([
      [LECHE.nombre, 1],
      [GASEOSA.nombre, 2],
    ]);
    expect(dibujos.camara - antes).toBe(0);
  });

  it('en segundo plano se apaga y vuelve, con la venta igual', async () => {
    await escaner();
    await escanear(LECHE);
    await cambiarEstado('background');
    expect(camaraEncendida()).toBe(false);
    await cambiarEstado('active');
    await avanzar(500);
    expect(camaraEncendida()).toBe(true);
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
  });

  it('no lleva la barra de abajo', async () => {
    await escaner();
    await escanear(LECHE);
    for (const nombre of ['Inicio', 'Productos', 'Ajustes', 'Escanear']) {
      expect(nombresTocables()).not.toContain(nombre);
    }
    expect(textos().join(' ')).not.toMatch(/Última venta/);
  });
});

describe('03d · abierta desde el formulario, no vende', () => {
  it('el código vuelve al formulario y la venta no se toca', async () => {
    const vibro = vibraciones();
    const app = await abrirNuevoDesdeInicio();
    await vender([GASEOSA, 1]);
    await pulsar('Escanear código');
    await tocable('Escribir el número');
    expect(conVenta()).toBe(0);
    expect(screen.queryByText('En esta venta')).toBeNull();
    await leer(LECHE.codigo);
    expect(app.getPathname()).toBe('/producto/nuevo');
    expect(lineas()).toEqual([[GASEOSA.nombre, 1]]);
    expect(vibro()).not.toContain('entró');
  });

  async function abrirNuevoDesdeInicio() {
    const app = await abrirInicio(servidor);
    await pulsar('Productos');
    await pulsar('Producto nuevo');
    return app;
  }
});
