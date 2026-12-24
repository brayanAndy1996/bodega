// 06b Cobrar (spec 006, CA-21, CA-22 y CA-23; valores.md, «Billetes» y «Lo que se cobra»).
import { act, fireEvent, screen } from 'expo-router/testing-library';
import { Dimensions, ScrollView } from 'react-native';

import {
  avanzar,
  escribir,
  escrito,
  nombresTocables,
  prepararCelular,
  tocable,
} from '../acceso/tests/apoyo';
import { unProducto } from '../productos/tests/datos';
import { colorDe, ROJO, teclaAtras } from '../productos/tests/stock';
import { disco, falla } from '../tests/expo-sqlite';
import { AVISO_DE_PAGO, AVISO_DE_VENTA, BILLETES } from '../tests/valores-venta';
import {
  abrirInicio,
  billete,
  boton,
  botones,
  CARAMELO,
  cobrando,
  CON_TARJETA,
  confirmar,
  EFECTIVO,
  elegir,
  escanear,
  irAEscanear,
  JUSTO,
  leido,
  lineas,
  marcada,
  opcion,
  opciones,
  OTRO,
  pulsar,
  seLee,
  venta,
  vender,
  YAPE_PLIN,
} from './tests/pantallas';
import { CO_01, GASEOSA, LECHE, PAN, TIENDA, VELA } from './tests/ventas';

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
afterEach(() => {
  disco.espera = null;
  falla.sinEspacio = false;
});

const CERO = 'En efectivo quedaría en S/ 0.00. Cobra con Yape o Plin, o agrega algo más.';
const CINCO = unProducto(74, { nombre: 'Fósforo suelto', precio: 5 });

async function cobrar(...que: Parameters<typeof vender>) {
  const app = await abrirInicio(servidor, [...TIENDA, CARAMELO, CINCO]);
  await cobrando(...(que.length ? que : CO_01));
  return app;
}

const confirmarVenta = () => boton('Confirmar venta');
const cambioDe = () => venta().ultima?.vuelto;
const pago = () => servidor.ventas()[0]!.datos.pago;

async function otroMonto(texto: string) {
  if (!screen.queryByLabelText('¿Cuánto te da?')) await elegir(OTRO);
  await escribir('¿Cuánto te da?', texto);
  await avanzar(100);
}

describe('CA-21 · cómo abre', () => {
  it('en efectivo y «Justo», con los billetes de la tabla y «Otro»', async () => {
    await cobrar();
    await seLee('Cobrar', 'Total a cobrar S/ 15.00', '¿Cómo paga?', 'Efectivo', 'Calcula el vuelto');
    await seLee('Yape / Plin', 'Pago con el celular', 'Tarjeta', 'Débito o crédito');
    // 010, CA-16: el cuarto medio.
    await seLee('Fiado', 'Se anota en su cuenta');
    await seLee('¿Con cuánto paga?', 'Sin vuelto');
    expect(marcada(await opcion(EFECTIVO))).toBe(true);
    expect(marcada(await opcion(YAPE_PLIN))).toBe(false);
    expect(marcada(await opcion(CON_TARJETA))).toBe(false);
    expect(marcada(await opcion(/^Fiado/))).toBe(false);
    expect(marcada(await opcion(JUSTO))).toBe(true);
    for (const b of ['S/ 20', 'S/ 50', 'S/ 100']) {
      expect(marcada(await opcion(billete(b)))).toBe(false);
    }
    await opcion(OTRO);
    expect(screen.queryByLabelText('¿Cuánto te da?')).toBeNull();
    expect(screen.queryByText(/Redondeo|Suma|A quién le fías/)).toBeNull();
    expect(await confirmarVenta()).toBeEnabled();
    await tocable('Volver');
    expect(nombresTocables()).not.toContain('Inicio');
  });

  const escritoDe = (c: number) =>
    c % 100 ? `S/ ${(c / 100).toFixed(2)}` : `S/ ${c / 100}`;

  it.each(BILLETES)('con un total de %i céntimos ofrece %j', async (total, billetes) => {
    const p = unProducto(75, { nombre: 'Producto de la tabla', precio: total });
    await abrirInicio(servidor, [p]);
    await cobrando([p, 1]);
    const hay = opciones(/^S\/\s[0-9]/).map((e) =>
      String(e.props['aria-label'] ?? e.props.accessibilityLabel ?? '').replace(/\s/g, ' '),
    );
    const esperados = billetes.map(escritoDe);
    for (const b of esperados) await opcion(billete(b));
    expect(opciones(/^S\/\s[0-9]/)).toHaveLength(billetes.length);
    expect(hay).toHaveLength(billetes.length);
  });
});

describe('CA-21 · el vuelto', () => {
  it('un billete da su vuelto, y queda elegido', async () => {
    await cobrar();
    await elegir(billete('S/ 20'));
    await seLee('Vuelto S/ 5.00');
    expect(marcada(await opcion(billete('S/ 20')))).toBe(true);
    expect(marcada(await opcion(JUSTO))).toBe(false);
    await elegir(billete('S/ 100'));
    await seLee('Vuelto S/ 85.00');
    await elegir(JUSTO);
    await seLee('Sin vuelto');
    expect(leido()).not.toMatch(/Vuelto S/);
  });

  it('se envía con lo que pagó', async () => {
    await cobrar();
    await elegir(billete('S/ 50'));
    await confirmar();
    expect(pago()).toEqual({ medio: 'efectivo', paga_con: 5000 });
    expect(cambioDe()).toBe(3500);
  });

  it('«Justo» paga el total', async () => {
    await cobrar();
    await confirmar();
    expect(pago()).toEqual({ medio: 'efectivo', paga_con: 1500 });
    expect(cambioDe()).toBe(0);
  });

  it.each([
    ['20', 'Vuelto S/ 5.00', 2000],
    ['15', 'Sin vuelto', 1500],
    ['15.50', 'Vuelto S/ 0.50', 1550],
    ['99999.99', 'Vuelto S/ 99984.99', 9_999_999],
  ])('«Otro» %s: %s', async (texto, pie, pagaCon) => {
    await cobrar();
    await otroMonto(texto);
    await seLee(pie);
    await confirmar();
    expect(pago()).toEqual({ medio: 'efectivo', paga_con: pagaCon });
  });

  it('si falta dinero dice cuánto, en rojo, y no deja confirmar', async () => {
    const app = await cobrar();
    await otroMonto('12');
    await seLee('Falta S/ 3.00');
    expect(colorDe(/^S\/\s3\.00$/)).toBe(ROJO);
    expect(await confirmarVenta()).toBeDisabled();
    await pulsar('Confirmar venta');
    expect(app.getPathname()).toBe('/cobrar');
    expect(venta().porEnviar).toEqual([]);
    expect(servidor.de('vender')).toEqual([]);
    expect(lineas()).toHaveLength(3);
  });

  it.each([
    ['', AVISO_DE_PAGO.nada],
    ['0', AVISO_DE_PAGO.nada],
    ['10.505', AVISO_DE_PAGO.forma],
    ['diez', AVISO_DE_PAGO.forma],
    ['100000', AVISO_DE_PAGO.alto],
  ])('«Otro» «%s»: «%s», sin poder confirmar', async (texto, aviso) => {
    await cobrar();
    await otroMonto('20');
    await otroMonto(texto);
    await seLee(aviso);
    expect(await confirmarVenta()).toBeDisabled();
    expect(leido()).not.toMatch(/Vuelto S|Sin vuelto|Falta S/);
  });

  it('volver a «Justo» quita la casilla', async () => {
    await cobrar();
    await otroMonto('12');
    expect(await escrito('¿Cuánto te da?')).toBe('12');
    await elegir(JUSTO);
    expect(screen.queryByLabelText('¿Cuánto te da?')).toBeNull();
    await seLee('Sin vuelto');
    expect(await confirmarVenta()).toBeEnabled();
  });
});

describe('CA-21 · otro medio', () => {
  it('Yape o Plin: sin billetes, dice qué mirar y cobra el exacto', async () => {
    await cobrar([CARAMELO, 1]);
    await elegir(YAPE_PLIN);
    expect(marcada(await opcion(YAPE_PLIN))).toBe(true);
    await seLee('Mira en tu Yape o Plin que llegó el pago.', 'Total a cobrar S/ 2.37');
    expect(screen.queryByText('¿Con cuánto paga?')).toBeNull();
    expect(opciones(JUSTO)).toEqual([]);
    expect(leido()).not.toMatch(/Redondeo|Vuelto|Falta/);
    await confirmar();
    expect(pago()).toEqual({ medio: 'yape_plin' });
    expect(servidor.ventas()).toMatchObject([{ total: 237, redondeo: 0, datos: { total: 237 } }]);
  });

  it('tarjeta: nada más, y cobra el exacto aunque antes faltara dinero', async () => {
    await cobrar();
    await otroMonto('1');
    await elegir(CON_TARJETA);
    expect(screen.queryByText('¿Con cuánto paga?')).toBeNull();
    expect(screen.queryByLabelText('¿Cuánto te da?')).toBeNull();
    expect(screen.queryByText(/Mira en tu Yape/)).toBeNull();
    expect(leido()).not.toMatch(/Vuelto|Falta/);
    await confirmar();
    expect(pago()).toEqual({ medio: 'tarjeta' });
    expect(servidor.ventas()).toMatchObject([{ total: 1500 }]);
  });
});

describe('CA-21 · el redondeo', () => {
  it('en efectivo se ve «Suma», «Redondeo» y el total redondeado', async () => {
    await cobrar([CARAMELO, 1]);
    await seLee('Suma S/ 2.37', 'Redondeo − S/ 0.07', 'Total a cobrar S/ 2.30');
    for (const b of ['S/ 5', 'S/ 10', 'S/ 20']) await opcion(billete(b));
    await elegir(billete('S/ 5'));
    await seLee('Vuelto S/ 2.70');
    await confirmar();
    expect(servidor.ventas()).toMatchObject([{ total: 230, redondeo: 7, datos: { total: 230 } }]);
    expect(pago()).toEqual({ medio: 'efectivo', paga_con: 500 });
  });

  it('CA-22 · un total de S/ 0.05 en efectivo no se confirma y ofrece otro medio', async () => {
    const app = await cobrar([CINCO, 1]);
    await seLee(CERO);
    expect(await confirmarVenta()).toBeDisabled();
    await pulsar('Confirmar venta');
    expect(app.getPathname()).toBe('/cobrar');
    expect(venta().porEnviar).toEqual([]);
    await elegir(YAPE_PLIN);
    expect(screen.queryByText(CERO)).toBeNull();
    await seLee('Total a cobrar S/ 0.05');
    await confirmar();
    expect(servidor.ventas()).toMatchObject([{ total: 5 }]);
  });
});

describe('CA-23 · de Escanear a «Venta registrada»', () => {
  it('con 3 productos escaneados hay 3 toques, y uno más vuelve a la cámara', async () => {
    const app = await abrirInicio(servidor);
    await irAEscanear();
    for (const p of [LECHE, GASEOSA, PAN]) await escanear(p);

    await pulsar(/^Ver venta(?!s)/); // 1
    expect(app.getPathname()).toBe('/venta');
    await pulsar('Cobrar'); // 2
    expect(app.getPathname()).toBe('/cobrar');
    await pulsar('Confirmar venta'); // 3
    expect(app.getPathname()).toBe('/venta-lista');
    await seLee('Venta registrada');
    await pulsar('Nueva venta'); // y uno más
    expect(app.getPathname()).toBe('/escanear');
    await tocable('Escribir el número');
    expect(botones(/^Ver venta(?!s)/)).toEqual([]);
    // 450 + 300 + 30.
    expect(servidor.ventas()).toMatchObject([{ total: 780, marcas: [] }]);
  });

  it('dos toques seguidos en «Confirmar venta» guardan una', async () => {
    const app = await cobrar();
    // El disco tarda: el segundo toque llega antes de que la primera esté guardada.
    let soltar = () => {};
    disco.espera = new Promise<void>((listo) => (soltar = listo));
    await pulsar('Confirmar venta');
    for (const el of botones('Confirmar venta')) await fireEvent.press(el);
    await avanzar(300);
    disco.espera = null;
    await act(() => soltar());
    await avanzar(1000);
    expect(app.getPathname()).toBe('/venta-lista');
    expect(screen.queryByText(AVISO_DE_VENTA.noPudoGuardar)).toBeNull();
    expect(servidor.ventas()).toHaveLength(1);
    expect(new Set(servidor.enviadas()).size).toBe(1);
    expect(venta().porEnviar).toEqual([]);
  });

  it('mientras guarda no se puede volver', async () => {
    const atras = teclaAtras();
    const app = await cobrar();
    let soltar = () => {};
    disco.espera = new Promise<void>((listo) => (soltar = listo));
    await pulsar('Confirmar venta');
    expect(app.getPathname()).toBe('/cobrar');
    await atras();
    for (const volver of botones('Volver')) await fireEvent.press(volver);
    await avanzar(300);
    expect(app.getPathname()).toBe('/cobrar');
    disco.espera = null;
    await act(() => soltar());
    await avanzar(1000);
    expect(app.getPathname()).toBe('/venta-lista');
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('dos toques seguidos en «Confirmar venta» cobran una vez, y detrás queda «Inicio»', async () => {
    const atras = teclaAtras();
    const app = await cobrar();
    const confirma = await confirmarVenta();
    // El segundo llega antes de que el botón se apague.
    await act(() => {
      const { onClick: tocar } = confirma.props as { onClick: (evento: object) => void };
      const evento = { persist: () => {}, stopPropagation: () => {}, nativeEvent: {} };
      tocar(evento);
      tocar(evento);
    });
    await seLee('Venta registrada');
    await avanzar(1000);
    expect(app.getPathname()).toBe('/venta-lista');
    expect(servidor.de('vender')).toHaveLength(1);
    await atras();
    await avanzar(300);
    expect(app.getPathname()).toBe('/inicio');
  });

  it('si el celular no puede guardar, lo dice, la venta sigue y el segundo toque la guarda', async () => {
    const app = await cobrar();
    falla.sinEspacio = true;
    await pulsar('Confirmar venta');
    await seLee(AVISO_DE_VENTA.noPudoGuardar);
    expect(app.getPathname()).toBe('/cobrar');
    expect(screen.queryByText('Venta registrada')).toBeNull();
    expect(lineas()).toHaveLength(3);
    expect(servidor.de('vender')).toEqual([]);
    falla.sinEspacio = false;
    await confirmar();
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('«Volver» regresa a la venta sin cobrar nada', async () => {
    const app = await cobrar([VELA, 2]);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/venta');
    expect(lineas()).toEqual([[VELA.nombre, 2]]);
    expect(servidor.de('vender')).toEqual([]);
  });
});

describe('en un celular bajo', () => {
  const antes = Dimensions.get('window');
  beforeEach(() => Dimensions.set({ window: { ...antes, width: 360, height: 640 } }));
  afterEach(() => Dimensions.set({ window: antes }));

  it('los medios de pago van en una fila, sin su detalle, y se siguen eligiendo', async () => {
    await cobrar([CARAMELO, 1]);
    await seLee('Redondeo', 'Efectivo', 'Yape / Plin', 'Tarjeta', 'Fiado', '¿Con cuánto paga?');
    expect(leido()).not.toMatch(/Calcula el vuelto|Pago con el celular|Débito o crédito|Se anota/);
    await elegir(YAPE_PLIN);
    expect(marcada(await opcion(YAPE_PLIN))).toBe(true);
    await seLee('Total a cobrar S/ 2.37', 'Mira en tu Yape o Plin que llegó el pago.');
    await confirmar();
    expect(pago()).toEqual({ medio: 'yape_plin' });
  });

  it('al salir el teclado de «Otro», la casilla queda a la vista', async () => {
    const bajar = jest.spyOn(ScrollView.prototype, 'scrollToEnd').mockImplementation(() => {});
    await cobrar();
    // El teclado le quita alto a lo que se desplaza.
    const saleElTeclado = async () => {
      const [desplazable] = screen.root!.queryAll(({ type }) => type === 'RCTScrollView').slice(-1);
      await fireEvent(desplazable!, 'layout', { nativeEvent: { layout: { height: 300 } } });
    };
    await saleElTeclado();
    expect(bajar).not.toHaveBeenCalled();
    await elegir(OTRO);
    await saleElTeclado();
    expect(bajar).toHaveBeenCalledTimes(1);
  });
});
