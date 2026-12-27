// «Avisos», la campana y la lista de compras, con la app entera (spec 017: CA-7, CA-8, CA-10, CA-11,
// CA-12, CA-15 y CA-16). Textos y cifras de contrato/valores.md, escritos a mano.
import type { Producto } from '@mi-bodega/cliente';
import { act, fireEvent, screen } from 'expo-router/testing-library';
import { router } from 'expo-router';
import { Linking } from 'react-native';

import {
  almacen,
  avanzar,
  BODEGA,
  cambiarEstado,
  error,
  fallas,
  letrasChicas,
  MENSAJE,
  nombresTocables,
  prepararCelular,
  tocable,
  tocablesChicos,
} from '../acceso/tests/apoyo';
import { cerrarApp, escribirCatalogoAnterior } from '../productos/tests/catalogo';
import { unProducto } from '../productos/tests/datos';
import { dibujosALaVista } from '../productos/tests/pantallas';
import { medidasDeSiempre, medirDe } from '../clientes/tests/pantallas';
import { abrirInicio, arrancar, cerrar, pulsar } from '../ventas/tests/pantallas';
import { confirmada, efectivo, irA, laVenta, llenar } from '../ventas/tests/ventas';
import { GASEOSA, LECHE, TABLA, TXT } from './tests/apoyo';
import { abrirAvisos, CAMPANA, enLaCampana, laCampana, renglones } from './tests/pantallas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let abrir: jest.SpyInstance;
const nombreDeAntes = BODEGA.nombre;
beforeEach(() => {
  BODEGA.nombre = 'Bodega Rosita';
  servidor = prepararCelular();
  abrir = jest.spyOn(Linking, 'openURL');
  abrir.mockReset().mockResolvedValue(true);
});
afterEach(async () => {
  await cerrarApp();
  BODEGA.nombre = nombreDeAntes;
  medidasDeSiempre();
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const LO_DE_LA_TABLA = [
  'Avisos',
  'Se están acabando',
  'Arroz Costeño 1 kg', 'Stock: 0', 'Agotado',
  'Pan francés', 'Stock: −2', 'Faltan registrar 2',
  'Galletas Soda x 6', 'Stock: 15', 'Quedan 15',
  'Gaseosa 500 ml', 'Stock: 2', 'Quedan 2',
  'Mantequilla', 'Stock: 1', 'Queda 1',
  'Papa amarilla', 'Stock: 2.5 kg', 'Quedan 2.5 kg',
  TXT.enviar,
  TXT.dosSinContar,
  'Vencimientos',
  'Mantequilla', 'Sácalo de la venta', 'Venció hace 2 días',
  'Jugo de manzana 1 L', 'Sácalo de la venta', 'Venció ayer',
  'Huevo', 'Ofrécelo primero', 'Vence hoy',
  'Queso fresco', 'Ofrécelo primero', 'En 3 días',
  'Yogurt', 'Ofrécelo primero', 'En 15 días',
  TXT.consejo,
];
const COMPRAS = [
  'Arroz Costeño 1 kg', 'Pan francés', 'Galletas Soda x 6', 'Gaseosa 500 ml', 'Mantequilla',
  'Papa amarilla',
];
const mensajeEnviado = () => {
  const [url] = abrir.mock.calls.at(-1) as [string];
  expect(url.startsWith('https://wa.me/?text=')).toBe(true);
  return decodeURIComponent(url.slice('https://wa.me/?text='.length));
};
const MENSAJE_DE_LA_TABLA = [
  'Bodega Rosita',
  'Lista de compras · 22 de diciembre de 2026',
  '',
  ...COMPRAS.map((n) => `- ${n}`),
].join('\n');

describe('CA-7 · la campana en «Inicio»', () => {
  it('dice 10 al lector y dibuja 10', async () => {
    await abrirInicio(servidor, TABLA);
    expect(laCampana()).toHaveProp('accessibilityLabel', 'Avisos: 10 por revisar');
    expect(enLaCampana('10')).not.toBeNull();
  });

  it('sin avisos dice «Avisos» y no dibuja número', async () => {
    await abrirInicio(servidor, [LECHE]);
    expect(laCampana()).toHaveProp('accessibilityLabel', 'Avisos');
    expect(enLaCampana('0')).toBeNull();
  });

  it('con 120 agotados dibuja «99+»', async () => {
    const lista = Array.from({ length: 120 }, (_, i) => unProducto(i + 1, { contado: true }));
    await abrirInicio(servidor, lista);
    expect(laCampana()).toHaveProp('accessibilityLabel', 'Avisos: 120 por revisar');
    expect(enLaCampana('99+')).not.toBeNull();
  });

  it('no se apaga al mirarla', async () => {
    await abrirAvisos(servidor);
    await pulsar('Volver');
    expect(laCampana()).toHaveProp('accessibilityLabel', 'Avisos: 10 por revisar');
  });
});

describe('CA-8 · «Avisos»', () => {
  it('las dos listas en su orden, con sus textos, lo sin contar y el consejo', async () => {
    const app = await abrirAvisos(servidor);
    expect(app.getPathname()).toBe('/avisos');
    expect(renglones()).toEqual(LO_DE_LA_TABLA);
    expect(screen.queryByText(TXT.necesita)).toBeNull();
  });

  it.each([
    [/^Gaseosa 500 ml, Stock: 2, Quedan 2$/, GASEOSA.id],
    [/^Jugo de manzana 1 L,/, TABLA.find((p) => p.nombre === 'Jugo de manzana 1 L')!.id],
  ])('tocar %s abre su producto, y «Volver» regresa a «Avisos»', async (nombre, id) => {
    const app = await abrirAvisos(servidor);
    await pulsar(nombre);
    expect(app.getPathname()).toBe(`/producto/${id}`);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/avisos');
  });

  it('sin nada que avisar lo dice, sin botón de enviar ni línea de sin contar', async () => {
    await abrirAvisos(servidor, [LECHE]);
    expect(renglones()).toEqual([
      'Avisos', 'Se están acabando', TXT.nadaSeAcaba, 'Vencimientos', TXT.nadaVence, TXT.consejo,
    ]);
    expect(nombresTocables()).not.toContain(TXT.enviar);
  });

  it('con uno sin contar, en singular', async () => {
    await abrirAvisos(servidor, [LECHE, unProducto(3)]);
    expect(renglones()).toContain(TXT.unoSinContar);
  });

  it('sin ningún producto dice lo de «Productos», y nada más', async () => {
    await abrirAvisos(servidor, []);
    expect(renglones()).toEqual(['Avisos', TXT.vacia, TXT.vaciaDetalle, 'Agregar producto']);
  });

  it('sin ningún producto, «Agregar producto» abre «Producto nuevo»', async () => {
    const app = await abrirAvisos(servidor, []);
    await pulsar('Agregar producto');
    expect(app.getPathname()).toBe('/producto/nuevo');
  });

  it('si no pudo cerrar la sesión, lo dice, sin productos ni cifras', async () => {
    await abrirInicio(servidor, TABLA);
    fallas.borrar.add('sesion');
    servidor.responder('listar_productos', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    await pulsar(CAMPANA);
    await avanzar(1000);
    expect(almacen.has('sesion')).toBe(true);
    expect(renglones()).toEqual(['Avisos', TXT.noPudoCerrar, 'Probar de nuevo']);
  });
});

describe('la barra desde «Avisos»', () => {
  it('marca «Inicio», y tocarlo vuelve sin abrir otro', async () => {
    const app = await abrirAvisos(servidor);
    expect(screen.getByRole('button', { name: 'Inicio' })).toHaveProp('accessibilityState', {
      selected: true,
    });
    await pulsar('Inicio');
    expect(app.getPathname()).toBe('/inicio');
    expect(router.canGoBack()).toBe(false);
  });

  it.each([
    ['Productos', '/productos'],
    ['Fiados', '/fiados'],
    ['Resumen', '/resumen'],
  ])('«%s» no deja «Avisos» debajo', async (boton, ruta) => {
    const app = await abrirAvisos(servidor);
    await pulsar(boton);
    expect(app.getPathname()).toBe(ruta);
    await act(() => router.back());
    await avanzar(300);
    expect(app.getPathname()).toBe('/inicio');
    expect(router.canGoBack()).toBe(false);
  });
});

describe('CA-10 · al instante, y al cambiar el día', () => {
  const OCHO: Producto = { ...GASEOSA, stock: 8 };

  it('vender 3 sin internet la pone en «Avisos» antes de enviarse', async () => {
    await abrirInicio(servidor, [OCHO]);
    expect(laCampana()).toHaveProp('accessibilityLabel', 'Avisos');
    servidor.cortado = true;
    await llenar(laVenta(), [OCHO, 3]);
    await confirmada(laVenta(), efectivo(1000));
    await avanzar(100);
    expect(laVenta().verVentas().porEnviar).toHaveLength(1);
    expect(laCampana()).toHaveProp('accessibilityLabel', 'Avisos: 1 por revisar');
    await pulsar(CAMPANA);
    expect(renglones().slice(2, 5)).toEqual(['Gaseosa 500 ml', 'Stock: 5', 'Quedan 5']);
    expect((servidor.productos as Producto[])[0]!.stock).toBe(8);
  });

  // 11:59 p. m. del 22 en Lima; la fecha está a 16 días y, pasada la medianoche, a 15.
  const CASI_LAS_DOCE = Date.parse('2026-12-23T04:59:00Z');
  const A_16 = { ...LECHE, vence: '2027-01-07' };

  it('con la app abierta, a la medianoche se rehacen en un minuto o menos', async () => {
    await abrirAvisos(servidor, [A_16], CASI_LAS_DOCE);
    expect(renglones()).toContain(TXT.nadaVence);
    await avanzar(61_000);
    expect(renglones()).toContain('En 15 días');
    await pulsar('Volver');
    expect(laCampana()).toHaveProp('accessibilityLabel', 'Avisos: 1 por revisar');
  });

  it('al volver a la app al día siguiente, sin esperar el minuto', async () => {
    await abrirAvisos(servidor, [A_16]);
    expect(renglones()).toContain(TXT.nadaVence);
    await cambiarEstado('background');
    irA(Date.parse('2026-12-23T15:42:00Z'));
    await cambiarEstado('active');
    await avanzar(100);
    expect(renglones()).toContain('En 15 días');
  });
});

describe('CA-11 y CA-12 · enviar la lista', () => {
  it('abre WhatsApp sin celular, con solo los nombres, letra por letra', async () => {
    await abrirAvisos(servidor);
    await pulsar(TXT.enviar);
    expect(abrir).toHaveBeenCalledTimes(1);
    expect(mensajeEnviado()).toBe(MENSAJE_DE_LA_TABLA);
  });

  it('dos toques seguidos abren una sola vez', async () => {
    await abrirAvisos(servidor);
    const boton = await tocable(TXT.enviar);
    await fireEvent.press(boton);
    await fireEvent.press(boton);
    await avanzar(100);
    expect(abrir).toHaveBeenCalledTimes(1);
  });

  it('si WhatsApp no se abre, lo dice como en la 012', async () => {
    abrir.mockRejectedValue(new Error('No hay quien lo abra'));
    await abrirAvisos(servidor);
    await pulsar(TXT.enviar);
    expect(renglones()).toEqual(
      expect.arrayContaining([
        'No se pudo abrir WhatsApp.',
        'Revisa que esté instalado en este celular.',
      ]),
    );
  });

  it('con 120 que se acaban van 100 y «y 20 más»', async () => {
    const nombre = (i: number) => `Cosa ${String(i).padStart(3, '0')}`;
    const lista = Array.from({ length: 120 }, (_, i) =>
      unProducto(i + 1, { nombre: nombre(i + 1), contado: true }),
    );
    await abrirAvisos(servidor, lista);
    // La lista pinta por tramos: se baja hasta el botón.
    let desplazable = screen.getByText('Se están acabando');
    while (desplazable.type !== 'RCTScrollView') desplazable = desplazable.parent!;
    await fireEvent(desplazable, 'layout', {
      nativeEvent: { layout: { x: 0, y: 0, width: 390, height: 800 } },
    });
    await fireEvent(desplazable, 'contentSizeChange', 390, 20_000);
    for (let y = 600; y < 60_000 && !screen.queryByRole('button', { name: TXT.enviar }); y += 600) {
      await fireEvent.scroll(desplazable, {
        nativeEvent: {
          contentOffset: { x: 0, y },
          contentSize: { width: 390, height: 20_000 },
          layoutMeasurement: { width: 390, height: 800 },
        },
      });
      await avanzar(200);
    }
    await pulsar(TXT.enviar);
    expect(mensajeEnviado().split('\n').slice(3)).toEqual([
      ...Array.from({ length: 100 }, (_, i) => `- ${nombre(i + 1)}`),
      'y 20 más',
    ]);
  });

  it('sin internet se ve todo, y el botón dice que lo necesita y no abre nada', async () => {
    await abrirInicio(servidor, TABLA);
    await cerrar();
    servidor.cortado = true;
    await arrancar();
    await pulsar(CAMPANA);
    const conNota = [...LO_DE_LA_TABLA];
    conNota.splice(conNota.indexOf(TXT.enviar) + 1, 0, TXT.necesita);
    expect(renglones()).toEqual(conNota);
    await fireEvent.press(screen.getByRole('button', { name: TXT.enviar }));
    await avanzar(300);
    expect(abrir).not.toHaveBeenCalled();
  });
});

describe('CA-15 · un catálogo guardado por la app anterior', () => {
  it('sirve sin internet, sin avisos de fecha ni mínimo, y sin bajarse otra vez', async () => {
    // Sin `minimo` ni `vence` en ninguna fila.
    const viejos = [
      unProducto(1, { nombre: 'Arroz inventado', stock: 0, contado: true }),
      unProducto(2, { nombre: 'Gaseosa inventada', stock: 2, contado: true }),
      unProducto(3, { nombre: 'Yogurt inventado', stock: 4, contado: true }),
    ];
    expect(JSON.stringify(viejos)).not.toMatch(/minimo|vence/);
    escribirCatalogoAnterior(viejos);
    almacen.set('sesion', JSON.stringify({ token: '0f'.repeat(32), bodega: BODEGA }));
    servidor.cortado = true;
    await arrancar();
    expect(laCampana()).toHaveProp('accessibilityLabel', 'Avisos: 1 por revisar');
    await pulsar(CAMPANA);
    expect(renglones()).toEqual([
      'Avisos', 'Se están acabando', 'Arroz inventado', 'Stock: 0', 'Agotado',
      TXT.enviar, TXT.necesita, 'Vencimientos', TXT.nadaVence, TXT.consejo,
    ]);
    expect(servidor.desdes().every((desde) => desde === 3)).toBe(true);
  });
});

describe('CA-16 · «Inicio», el nombre de la bodega, la campana y «Ajustes»', () => {
  it.each([
    [360, 'N'.repeat(40), 2],
    [360, 'N'.repeat(14), 2],
    [360, 'N'.repeat(13), 1],
    [390, 'N'.repeat(14), 1],
    [390, 'N'.repeat(16), 1],
    [390, 'N'.repeat(17), 2],
  ])('a %i de ancho, %s va en %i renglón(es)', async (ancho, nombre, renglonesDelNombre) => {
    BODEGA.nombre = nombre;
    medirDe(ancho, 640);
    await abrirInicio(servidor, TABLA);
    const titulo = screen.getByRole('header', { name: nombre });
    expect(titulo).toHaveProp('numberOfLines', renglonesDelNombre);
    expect(titulo).toHaveStyle({ fontSize: renglonesDelNombre === 2 ? 16 : 20 });
    expect(dibujosALaVista().includes('tienda')).toBe(renglonesDelNombre === 1);
    for (const boton of [laCampana(), screen.getByRole('button', { name: 'Ajustes' })]) {
      expect(boton).toHaveStyle({ width: 48, height: 48 });
    }
    expect(tocablesChicos()).toEqual([]);
    expect(letrasChicas()).toEqual([]);
  });

  it('«Avisos» a 360 × 640: tocables de 48 y letra de 14', async () => {
    medirDe(360, 640);
    await abrirAvisos(servidor);
    expect(tocablesChicos()).toEqual([]);
    expect(letrasChicas()).toEqual([]);
  });
});
