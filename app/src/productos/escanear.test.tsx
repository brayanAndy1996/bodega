// 03b Escanear (spec 004): CA-16, CA-17 y CA-18. Textos: plan.md, «Pantallas»; reglas:
// valores.md, «Al escanear». Desde la 006 escanear vende (`ventas/escanear-vender.test.tsx`): la
// tarjeta es la verde. Desde la 008 lo de por kilo abre la hoja.
import { act, fireEvent, screen } from 'expo-router/testing-library';
import { Linking } from 'react-native';

import {
  avanzar,
  avisos,
  cambiarEstado,
  campo,
  escribir,
  escrito,
  nombresTocables,
  prepararCelular,
  tocable,
  tocar,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { camara, enfocar, permiso } from '../tests/expo-camera';
import { laVenta, sueltas } from '../ventas/tests/ventas';
import { CAFE, DE_LA_TABLA, FRANCES, GLORIA, PINA, unProducto } from './tests/datos';
import {
  abrirEscaner,
  abrirLista,
  camaraEncendida,
  dibujosDe,
  reabrirSinInternet,
  tarjetaVerde,
  verdes,
  TEXTO,
} from './tests/pantallas';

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

const NUEVO = '7750182002837';
const OTRO_NUEVO = '7750182002844';
const AJENO = '2000000000015';
const DANADO = '7751271021970';

const pedidas = () => servidor.de('listar_productos').length;
const crear = () => screen.queryByRole('button', { name: 'Crear producto' });
const hayTarjetaDe = (nombre: string) => verdes(nombre).length;

async function escribirNumero(numero: string) {
  if (!screen.queryByLabelText('Número del código')) await tocar('Escribir el número');
  await escribir('Número del código', numero);
  await tocar('Buscar');
  await avanzar(300);
}

/** Lee el código y deja que conteste el servidor. */
async function leer(codigo: string, tipo = 'ean13', veces = 1) {
  await enfocar(codigo, tipo, veces);
  await avanzar(300);
}

async function verTarjeta(nombre: string, detalle: string) {
  const hallada = await tarjetaVerde(nombre);
  expect(hallada).toHaveTextContent(new RegExp(detalle.replace(/[.$/]/g, '\\$&')));
}

describe('CA-16 · un producto guardado', () => {
  it('muestra una tarjeta con nombre, precio, stock y su dibujo', async () => {
    await abrirEscaner(servidor);
    expect(screen.getByText(TEXTO.apunta)).toBeOnTheScreen();
    await leer(GLORIA.codigo);
    await verTarjeta(GLORIA.nombre, 'S/ 4.50 · sin contar');
    expect(screen.getByText('S/ 4.50 · sin contar')).toBeOnTheScreen();
    expect(dibujosDe(await tarjetaVerde(GLORIA.nombre))).toEqual(['leche']);
    expect(crear()).toBeNull();
  });

  it('008 · uno por kilo abre la hoja: nada entra solo, y al agregar su tarjeta abre el producto', async () => {
    const papa = unProducto(9, { nombre: 'Papa amarilla', se_vende_por: 'kilo', precio: 350 });
    const app = await abrirEscaner(servidor, [papa]);
    await leer(papa.codigo);
    expect(screen.getByText('Papa amarilla')).toBeOnTheScreen();
    expect(screen.getByText('¿Cuántos soles quiere?')).toBeOnTheScreen();
    expect(screen.queryByText(/Todavía no se puede/)).toBeNull();
    expect(verdes('Papa amarilla')).toEqual([]);
    expect(laVenta().verVentas().lineas).toEqual([]);
    await fireEvent.changeText(screen.getByLabelText('¿Cuántos soles quiere?'), '2');
    await tocar('Agregar a la venta');
    await avanzar(300);
    await fireEvent.press(screen.getByRole('button', { name: /^Papa amarilla, 0\.571\skg · S\/\s3\.50 el kilo$/ }));
    await tocable('Editar producto');
    expect(app.getPathname()).toBe(`/producto/${papa.id}`);
  });

  it('tocar la tarjeta abre el producto y apaga la cámara', async () => {
    const app = await abrirEscaner(servidor);
    await leer(GLORIA.codigo);
    await fireEvent.press(await tarjetaVerde(GLORIA.nombre));
    await tocable('Editar producto');
    expect(app.getPathname()).toBe(`/producto/${GLORIA.id}`);
    expect(camaraEncendida()).toBe(false);
    await tocar('Volver');
    await tocable('Escribir el número');
    expect(camaraEncendida()).toBe(true);
  });

  it('la cámara sigue y un código distinto reemplaza la tarjeta', async () => {
    await abrirEscaner(servidor);
    await leer(GLORIA.codigo);
    expect(camaraEncendida()).toBe(true);
    await leer(FRANCES.codigo);
    await tarjetaVerde(FRANCES.nombre);
    expect(hayTarjetaDe(GLORIA.nombre)).toBe(0);
    // 006: el mismo código cuenta otra vez tras 1 segundo sin leerlo.
    await avanzar(1100);
    await leer(GLORIA.codigo);
    await tarjetaVerde(GLORIA.nombre);
    expect(hayTarjetaDe(FRANCES.nombre)).toBe(0);
    await leer(NUEVO);
    await screen.findByText(TEXTO.noExiste);
    expect(hayTarjetaDe(GLORIA.nombre)).toBe(0);
    await leer(PINA.codigo);
    await tarjetaVerde(PINA.nombre);
    expect(screen.queryByText(TEXTO.noExiste)).toBeNull();
    expect(crear()).toBeNull();
  });

  it.each([
    ['seguidas', 1, 50],
    ['de golpe', 50, 1],
  ])('leído 50 veces %s: una tarjeta y ningún pedido', async (_, veces, rondas) => {
    await abrirEscaner(servidor);
    const antes = pedidas();
    for (let i = 0; i < rondas; i += 1) await enfocar(GLORIA.codigo, 'ean13', veces);
    await avanzar(300);
    expect(verdes(GLORIA.nombre)).toHaveLength(1);
    // 006: una sola tarjeta, y en la venta entra una sola.
    expect(sueltas(laVenta().verVentas().lineas).map((l) => l.cantidad)).toEqual([1]);
    expect(pedidas()).toBe(antes);
  });

  it.each([
    ['seguidas', 1, 50],
    ['de golpe', 50, 1],
  ])('uno que no existe leído 50 veces %s: un solo pedido', async (_, veces, rondas) => {
    await abrirEscaner(servidor);
    const antes = pedidas();
    for (let i = 0; i < rondas; i += 1) await enfocar(NUEVO, 'ean13', veces);
    await avanzar(300);
    expect(screen.getAllByText(TEXTO.noExiste)).toHaveLength(1);
    expect(screen.getAllByRole('button', { name: 'Crear producto' })).toHaveLength(1);
    expect(pedidas()).toBe(antes + 1);
  });

  it('leído 50 veces mientras el servidor no contesta: un solo pedido', async () => {
    await abrirEscaner(servidor);
    const antes = pedidas();
    servidor.responder('listar_productos', 'colgado');
    for (let i = 0; i < 50; i += 1) await enfocar(NUEVO);
    await avanzar(1000);
    expect(screen.getByText(TEXTO.buscando)).toBeOnTheScreen();
    expect(pedidas()).toBe(antes + 1);
  });

  it('uno dañado no hace nada, ni quita la tarjeta que había', async () => {
    await abrirEscaner(servidor);
    const antes = pedidas();
    await leer(DANADO, 'ean13', 5);
    expect(hayTarjetaDe(GLORIA.nombre)).toBe(0);
    for (const texto of [TEXTO.noExiste, TEXTO.buscando, TEXTO.numeroMal, DANADO]) {
      expect(screen.queryByText(texto)).toBeNull();
    }
    await leer(GLORIA.codigo);
    await leer(DANADO);
    await tarjetaVerde(GLORIA.nombre);
    expect(pedidas()).toBe(antes);
  });

  it('la cámara busca solo EAN-13, EAN-8 y UPC-A', async () => {
    await abrirEscaner(servidor);
    expect([...(camara.actual?.barcodeScannerSettings?.barcodeTypes ?? [])].sort()).toEqual([
      'ean13',
      'ean8',
      'upc_a',
    ]);
  });

  it.each([
    ['UPC-A de 12 cifras', '036000291452', 'upc_a'],
    ['UPC-A de 13 cifras (navegador)', '0036000291452', 'upc_a'],
    ['UPC-A sin el cero, como EAN-13 (iPhone)', '036000291452', 'ean13'],
  ])('%s encuentra el guardado con 13', async (_, data, tipo) => {
    await abrirEscaner(servidor);
    await leer(data, tipo);
    await tarjetaVerde(PINA.nombre);
    expect(crear()).toBeNull();
  });

  it('EAN-8 encuentra su producto', async () => {
    await abrirEscaner(servidor);
    await leer(CAFE.codigo, 'ean8');
    await tarjetaVerde(CAFE.nombre);
  });
});

describe('CA-16 · escribir el número', () => {
  it.each([
    ['7751271021975', GLORIA],
    [' 775 1271-021975 ', GLORIA],
    ['036000291452', PINA],
    ['96385074', CAFE],
  ])('«%s» hace lo mismo que escanearlo', async (texto, producto) => {
    const app = await abrirEscaner(servidor);
    const antes = pedidas();
    await escribirNumero(texto);
    const hallada = await tarjetaVerde(producto.nombre);
    expect(pedidas()).toBe(antes);
    await fireEvent.press(hallada);
    await tocable('Editar producto');
    expect(app.getPathname()).toBe(`/producto/${producto.id}`);
  });

  it('la casilla pide teclado de números y no está hasta tocar el botón', async () => {
    await abrirEscaner(servidor);
    expect(screen.queryByLabelText('Número del código')).toBeNull();
    await tocar('Escribir el número');
    const casilla = await campo('Número del código');
    expect(['number-pad', 'numeric']).toContain(
      casilla.props.keyboardType ?? casilla.props.inputMode,
    );
  });

  it.each([DANADO, '775127', ''])('«%s» avisa, sin borrar ni pedir nada', async (texto) => {
    await abrirEscaner(servidor);
    const antes = pedidas();
    await escribirNumero(texto);
    expect(screen.getByText(TEXTO.numeroMal)).toBeOnTheScreen();
    expect(avisos()).toContain(TEXTO.numeroMal);
    expect(await escrito('Número del código')).toBe(texto);
    expect(crear()).toBeNull();
    expect(pedidas()).toBe(antes);
    // Al corregirlo, el aviso se va.
    await escribirNumero(GLORIA.codigo);
    await tarjetaVerde(GLORIA.nombre);
    expect(screen.queryByText(TEXTO.numeroMal)).toBeNull();
  });
});

describe('CA-17 · uno que no está guardado', () => {
  it('se pregunta al servidor antes de decir que no existe', async () => {
    await abrirEscaner(servidor);
    const antes = pedidas();
    const soltar = servidor.retener('listar_productos');
    await enfocar(NUEVO);
    await avanzar(500);
    expect(screen.getByText(TEXTO.buscando)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.noExiste)).toBeNull();
    expect(crear()).toBeNull();
    soltar({ status: 200, cuerpo: { productos: [], hay_mas: false } });
    await avanzar(500);
    expect(screen.getByText(TEXTO.noExiste)).toBeOnTheScreen();
    expect(screen.getByText(NUEVO)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.buscando)).toBeNull();
    expect(pedidas()).toBe(antes + 1);
  });

  it('«Crear producto» abre el formulario con ese código, sin ponerlo en la dirección', async () => {
    const app = await abrirEscaner(servidor);
    await leer(NUEVO);
    await tocar('Crear producto');
    expect(await escrito('Código de barras')).toBe(NUEVO);
    expect(app.getPathnameWithParams()).toBe('/producto/nuevo');
    expect(await escrito('Nombre')).toBe('');
    expect(await escrito('Precio de venta')).toBe('');
    expect(screen.queryByText(/lo puso otra tienda/)).toBeNull();
    expect(camaraEncendida()).toBe(false);
  });

  it('escrito a mano también ofrece crearlo, con el código puesto', async () => {
    await abrirEscaner(servidor);
    await escribirNumero('775 0182 002837');
    expect(await screen.findByText(TEXTO.noExiste)).toBeOnTheScreen();
    await tocar('Crear producto');
    expect(String(await escrito('Código de barras'))).toBe(NUEVO);
  });

  it('de otra tienda: lo dice, y el formulario se abre vacío y dice por qué', async () => {
    await abrirEscaner(servidor);
    await leer(AJENO);
    expect(await screen.findByText(TEXTO.otraTienda)).toBeOnTheScreen();
    expect(screen.getByText(TEXTO.otraTiendaDetalle)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.noExiste)).toBeNull();
    await tocar('Crear producto');
    expect(await escrito('Código de barras')).toBe('');
    expect(screen.getByText(/lo puso otra tienda/)).toBeOnTheScreen();
  });

  it.each([NUEVO, FRANCES.codigo])(
    'si otro celular ya creó %s, se muestra ese producto',
    async (codigo) => {
      await abrirEscaner(servidor, [GLORIA]);
      servidor.otroCelular(unProducto(9, { nombre: 'Creado en otro celular', codigo }));
      await leer(codigo);
      await tarjetaVerde('Creado en otro celular');
      expect(crear()).toBeNull();
      expect(screen.queryByText(TEXTO.otraTienda)).toBeNull();
    },
  );

  it('espera al servidor 3 segundos como máximo', async () => {
    await abrirEscaner(servidor);
    servidor.responder('listar_productos', 'colgado');
    await enfocar(NUEVO);
    await avanzar(2700);
    expect(screen.getByText(TEXTO.buscando)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.noGuardado)).toBeNull();
    await avanzar(600);
    expect(screen.queryByText(TEXTO.buscando)).toBeNull();
    expect(screen.getByText(TEXTO.noGuardado)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.noExiste)).toBeNull();
    expect(crear()).toBeNull();
  });

  it('sin internet lo dice; «Probar de nuevo» vuelve a preguntar', async () => {
    await abrirLista(servidor);
    await reabrirSinInternet(servidor);
    await tocar('Escanear');
    await tocable('Escribir el número');
    await leer(NUEVO);
    expect(await screen.findByText(TEXTO.noGuardado)).toBeOnTheScreen();
    expect(screen.getByText(TEXTO.noGuardadoDetalle)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.noExiste)).toBeNull();
    expect(crear()).toBeNull();
    servidor.cortado = false;
    servidor.otroCelular(unProducto(9, { nombre: 'Creado en otro celular', codigo: NUEVO }));
    await tocar('Probar de nuevo');
    await tarjetaVerde('Creado en otro celular');
    expect(screen.queryByText(TEXTO.noGuardado)).toBeNull();
  });

  it('pregunta una vez por código en cada visita', async () => {
    await abrirEscaner(servidor);
    const antes = pedidas();
    await leer(NUEVO);
    await screen.findByText(TEXTO.noExiste);
    await leer(GLORIA.codigo);
    await avanzar(1100);
    await leer(NUEVO);
    expect(screen.getByText(TEXTO.noExiste)).toBeOnTheScreen();
    expect(pedidas()).toBe(antes + 1);
    await leer(OTRO_NUEVO);
    expect(pedidas()).toBe(antes + 2);
    // Otra visita: se vuelve a preguntar.
    await tocar('Volver');
    await tocar('Escanear');
    await tocable('Escribir el número');
    const enLaNueva = pedidas();
    await leer(NUEVO);
    expect(await screen.findByText(TEXTO.noExiste)).toBeOnTheScreen();
    expect(pedidas()).toBe(enLaNueva + 1);
  });

  it('una respuesta atrasada no tapa la tarjeta de otro código', async () => {
    await abrirEscaner(servidor);
    const soltar = servidor.retener('listar_productos');
    await enfocar(NUEVO);
    await avanzar(500);
    await leer(GLORIA.codigo);
    await tarjetaVerde(GLORIA.nombre);
    soltar({ status: 200, cuerpo: { productos: [], hay_mas: false } });
    await avanzar(5000);
    await tarjetaVerde(GLORIA.nombre);
    expect(screen.queryByText(TEXTO.noExiste)).toBeNull();
    expect(screen.queryByText(TEXTO.noGuardado)).toBeNull();
    expect(screen.queryByText(TEXTO.buscando)).toBeNull();
  });

  it('con la lista a medio bajar no dice que no existe', async () => {
    servidor.porPagina = 2;
    servidor.productos = DE_LA_TABLA;
    servidor.responder(
      'listar_productos',
      { status: 200, cuerpo: { productos: [GLORIA, PINA], hay_mas: true } },
      'colgado',
    );
    await abrirLista(servidor);
    await tocar('Escanear');
    await tocable('Escribir el número');
    await enfocar(CAFE.codigo);
    await avanzar(3500);
    expect(screen.getByText(TEXTO.aMedioBajar)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.noExiste)).toBeNull();
    expect(crear()).toBeNull();
    await leer(GLORIA.codigo);
    await tarjetaVerde(GLORIA.nombre);
    expect(screen.queryByText(TEXTO.aMedioBajar)).toBeNull();
  });
});

describe('CA-16 · la ayuda sobre la cámara', () => {
  it('a los 8 segundos sin leer nada cambia', async () => {
    await abrirEscaner(servidor);
    await avanzar(7000);
    expect(screen.getByText(TEXTO.apunta)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.noLee)).toBeNull();
    await avanzar(1500);
    expect(screen.getByText(TEXTO.noLee)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.apunta)).toBeNull();
  });

  it('las lecturas dañadas no cuentan como leer', async () => {
    await abrirEscaner(servidor);
    for (let i = 0; i < 9; i += 1) {
      await enfocar(DANADO);
      await avanzar(1000);
    }
    expect(screen.getByText(TEXTO.noLee)).toBeOnTheScreen();
  });

  it('si acaba de leer, no cambia', async () => {
    await abrirEscaner(servidor);
    await avanzar(5000);
    // 006: con algo en la venta la ayuda ya no está; uno que no existe deja la venta vacía.
    await leer(NUEVO);
    await avanzar(3700);
    expect(screen.getByText(TEXTO.apunta)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.noLee)).toBeNull();
  });

  it('en otra visita empieza de nuevo', async () => {
    await abrirEscaner(servidor);
    await avanzar(9000);
    await tocar('Volver');
    await tocar('Escanear');
    await tocable('Escribir el número');
    expect(screen.getByText(TEXTO.apunta)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.noLee)).toBeNull();
  });
});

describe('CA-18 · la luz y la cámara', () => {
  it('el rayo prende y apaga la luz', async () => {
    await abrirEscaner(servidor);
    expect(camara.actual?.enableTorch ?? false).toBe(false);
    await tocar('Prender la luz');
    expect(camara.actual?.enableTorch).toBe(true);
    expect(screen.queryByRole('button', { name: 'Prender la luz' })).toBeNull();
    await tocar('Apagar la luz');
    expect(camara.actual?.enableTorch ?? false).toBe(false);
    await tocable('Prender la luz');
  });

  it('al salir de la pantalla se apaga la luz', async () => {
    await abrirEscaner(servidor);
    await leer(GLORIA.codigo);
    await tocar('Prender la luz');
    await fireEvent.press(await tarjetaVerde(GLORIA.nombre));
    await tocable('Editar producto');
    expect(camaraEncendida()).toBe(false);
    await tocar('Volver');
    await tocable('Prender la luz');
    expect(camara.actual?.enableTorch ?? false).toBe(false);
  });

  it('con la app en segundo plano la cámara se apaga, y vuelve con ella', async () => {
    await abrirEscaner(servidor);
    await cambiarEstado('background');
    expect(camaraEncendida()).toBe(false);
    await cambiarEstado('active');
    await avanzar(300);
    expect(camaraEncendida()).toBe(true);
    expect(permiso.pedidos).toBe(0);
  });

  it('fuera de la pantalla no se enciende, ni al volver a la app', async () => {
    await abrirEscaner(servidor);
    await tocar('Volver');
    await tocable('Producto nuevo');
    expect(camaraEncendida()).toBe(false);
    await volverDelFondo(5);
    expect(camaraEncendida()).toBe(false);
  });
});

describe('CA-18 · permiso y fallas de la cámara', () => {
  const abrirAjustesDelCelular = () =>
    jest.spyOn(Linking, 'openSettings').mockImplementation(() => Promise.resolve());

  const sinCamara = () => {
    expect(camaraEncendida()).toBe(false);
    expect(screen.queryByRole('button', { name: 'Prender la luz' })).toBeNull();
    expect(screen.queryByText(TEXTO.apunta)).toBeNull();
  };

  async function sePuedeEscribir() {
    await escribirNumero(GLORIA.codigo);
    await tarjetaVerde(GLORIA.nombre);
  }

  it('con el permiso dado no pregunta', async () => {
    await abrirEscaner(servidor);
    expect(camaraEncendida()).toBe(true);
    expect(permiso.pedidos).toBe(0);
    expect(screen.queryByText(TEXTO.permiso)).toBeNull();
    expect(screen.queryByText(TEXTO.permisoSiempre)).toBeNull();
  });

  it('sin preguntar todavía, pregunta al entrar y abre la cámara', async () => {
    permiso.actual = 'sin_preguntar';
    await abrirEscaner(servidor);
    await avanzar(500);
    expect(permiso.pedidos).toBe(1);
    expect(camaraEncendida()).toBe(true);
  });

  it('si al preguntar dice que no, lo explica y no insiste sola', async () => {
    permiso.actual = 'sin_preguntar';
    permiso.respuesta = 'negado';
    await abrirEscaner(servidor);
    expect(await screen.findByText(TEXTO.permiso)).toBeOnTheScreen();
    await tocable('Permitir cámara');
    await volverDelFondo(5);
    await avanzar(10_000);
    expect(permiso.pedidos).toBe(1);
    sinCamara();
    await sePuedeEscribir();
  });

  it('negado: no pregunta al entrar; «Permitir cámara» pregunta y la abre', async () => {
    permiso.actual = 'negado';
    await abrirEscaner(servidor);
    expect(screen.getByText(TEXTO.permiso)).toBeOnTheScreen();
    sinCamara();
    await avanzar(500);
    expect(permiso.pedidos).toBe(0);
    await tocar('Permitir cámara');
    await avanzar(300);
    expect(permiso.pedidos).toBe(1);
    expect(camaraEncendida()).toBe(true);
    expect(screen.queryByText(TEXTO.permiso)).toBeNull();
  });

  it('negado para siempre: «Abrir ajustes» abre los del celular', async () => {
    const abrir = abrirAjustesDelCelular();
    permiso.actual = 'negado_siempre';
    await abrirEscaner(servidor);
    expect(screen.getByText(TEXTO.permisoSiempre)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.permiso)).toBeNull();
    expect(screen.queryByRole('button', { name: 'Permitir cámara' })).toBeNull();
    sinCamara();
    expect(abrir).not.toHaveBeenCalled();
    await tocar('Abrir ajustes');
    expect(abrir).toHaveBeenCalledTimes(1);
    await sePuedeEscribir();
    expect(permiso.pedidos).toBe(0);
  });

  it.each(['negado_siempre', 'negado'] as const)(
    '%s: al volver de los ajustes con el permiso dado, la cámara abre sola',
    async (estado) => {
      abrirAjustesDelCelular();
      permiso.actual = estado;
      await abrirEscaner(servidor);
      await cambiarEstado('background');
      permiso.actual = 'dado';
      await cambiarEstado('active');
      await avanzar(500);
      expect(camaraEncendida()).toBe(true);
      expect(screen.queryByText(TEXTO.permiso)).toBeNull();
      expect(screen.queryByText(TEXTO.permisoSiempre)).toBeNull();
      expect(permiso.pedidos).toBe(0);
    },
  );

  async function fallaLaCamara() {
    await abrirEscaner(servidor);
    await act(() => camara.actual?.onMountError?.({ message: 'CameraDevice error 0x4' }));
    await screen.findByText(TEXTO.camaraFalla);
  }

  it('si la cámara no abre, lo dice sin el error técnico y deja escribir el código', async () => {
    await fallaLaCamara();
    await tocable('Probar de nuevo');
    expect(screen.queryByText(/CameraDevice|0x4/)).toBeNull();
    await sePuedeEscribir();
  });

  it('«Probar de nuevo» vuelve a abrir la cámara', async () => {
    await fallaLaCamara();
    await tocar('Probar de nuevo');
    await avanzar(300);
    expect(camaraEncendida()).toBe(true);
    expect(screen.queryByText(TEXTO.camaraFalla)).toBeNull();
    await leer(GLORIA.codigo);
    await tarjetaVerde(GLORIA.nombre);
  });
});

it('CA-20 · «Escanear» no lleva la barra de abajo', async () => {
  await abrirEscaner(servidor);
  for (const nombre of ['Inicio', 'Productos', 'Ajustes', 'Escanear']) {
    expect(nombresTocables()).not.toContain(nombre);
  }
});
