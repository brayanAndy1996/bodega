// La hoja «Por kilo o monto» (spec 008, CA-14, CA-15, CA-16, CA-19, CA-22 y CA-27; plan.md,
// «Pantallas»; valores.md, «Por peso: atajos», «Por peso: lo escrito» y «Avisos»).
import { act, fireEvent, screen } from 'expo-router/testing-library';
import { Keyboard } from 'react-native';

import { avanzar, prepararCelular } from '../acceso/tests/apoyo';
import {
  ATAJOS_CHICOS,
  ATAJOS_DE_MONTO,
  ATAJOS_GRANDES,
  AVISO_DE_HOJA,
  DUDOSO,
  MONTOS,
  PREGUNTA_677,
  TOQUES_DE_ATAJO,
} from '../tests/valores-kilo';
import {
  AGREGAR,
  AZAFRAN_P,
  BODEGA_KILO,
  botonAtras,
  casilla,
  cerrarHoja,
  escritoEn,
  estaMarcado,
  guardar,
  hayCasilla,
  hayHoja,
  hayOpcion,
  ladoMarcado,
  MONTO,
  OTRO_MONTO,
  PAPA_P,
  PESO,
  peso,
  porMontoLado,
  porPeso,
  QUESO_P,
  soles,
  teclear,
  tocarFuera,
  veces,
} from './tests/hojas';
import {
  abrirInicio,
  agregar,
  boton,
  botones,
  elegir,
  leido,
  lineas,
  pulsar,
  seLee,
  vender,
  venderDeTodo,
  venta,
  VER_VENTA,
} from './tests/pantallas';
import { irA, LECHE, por, sueltas, TRES_HORAS } from './tests/ventas';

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

const PAPA = agregar('Papa amarilla');
const CABEZA = 'S/ 3.50 el kilo · quedan 2.5 kg';

async function abrirHoja(lista = BODEGA_KILO) {
  const app = await abrirInicio(servidor, lista);
  await pulsar(PAPA);
  await casilla(MONTO);
  return app;
}

async function enPeso() {
  const app = await abrirHoja();
  await porPeso();
  await casilla(PESO);
  return app;
}

describe('plan.md · cómo abre la hoja', () => {
  it('nombre, precio, stock, «X», los dos lados y el botón; abre en «Por monto»', async () => {
    const app = await abrirHoja();
    await seLee('Papa amarilla', CABEZA, MONTO);
    await boton('Cerrar');
    expect(await ladoMarcado()).toBe('monto');
    expect(await boton(AGREGAR)).toBeEnabled();
    expect(app.getPathname()).toBe('/inicio');
    expect(lineas()).toEqual([]);
    expect(botones(VER_VENTA)).toEqual([]);
  });

  it('la casilla está vacía, en gris dice «0.00» y no abre el teclado sola', async () => {
    await abrirHoja();
    const { props } = await casilla(MONTO);
    expect(await escritoEn(MONTO)).toBe('');
    expect(String(props.placeholder).replace(/\s/g, ' ')).toMatch(/^(S\/ )?0\.00$/);
    expect(props.autoFocus).toBeFalsy();
    expect(['decimal-pad', 'numeric']).toContain(props.keyboardType);
    expect(leido()).not.toContain('Pesa ');
  });

  it('en «Por peso»: «¿Cuánto pesa?», la casilla vacía con «0» y «kilos» al lado', async () => {
    await enPeso();
    const { props } = await casilla(PESO);
    expect(await ladoMarcado()).toBe('peso');
    expect(await escritoEn(PESO)).toBe('');
    expect(props.placeholder).toBe('0');
    expect(props.autoFocus).toBeFalsy();
    expect(['decimal-pad', 'numeric']).toContain(props.keyboardType);
    expect(screen.getByText('kilos')).toBeOnTheScreen();
    expect(hayCasilla(MONTO)).toBe(0);
  });

  it.each([
    ['sin contar', { contado: false, stock: 0 }, 'S/ 3.50 el kilo · sin contar'],
    ['en 0', { stock: 0 }, 'S/ 3.50 el kilo · agotado'],
    ['bajo cero', { stock: -500 }, 'S/ 3.50 el kilo · faltan registrar 0.5 kg'],
  ])('el stock que se ve, %s', async (_, cambios, texto) => {
    await abrirHoja([{ ...PAPA_P, ...cambios }]);
    await seLee(texto);
  });
});

describe('CA-14 · «2 soles de papa»', () => {
  it('son 3 toques desde «Inicio», y antes de agregar se lee «Pesa 0.571 kg»', async () => {
    const app = await abrirInicio(servidor, BODEGA_KILO);
    // 1
    await pulsar(PAPA);
    // 2
    await elegir(soles('S/ 2'));
    await seLee('Pesa 0.571 kg');
    expect(await escritoEn(MONTO)).toMatch(/^2(\.00)?$/);
    expect(lineas()).toEqual([]);
    // 3
    await guardar();
    expect(lineas()).toEqual([['Papa amarilla', { monto: 200 }]]);
    expect(hayHoja()).toBe(0);
    expect(app.getPathname()).toBe('/inicio');
    await boton(/^Ver venta · S\/\s2\.00$/);
    await boton(/^Agregar Papa amarilla, S\/\s3\.50( el kilo)?, van 1$/);
  });

  it('están los cinco atajos; tocar uno lo pone, lo ilumina y no agrega', async () => {
    await abrirHoja();
    for (const [texto] of ATAJOS_DE_MONTO) expect(hayOpcion(soles(texto))).toBe(1);
    for (const [texto, monto] of ATAJOS_DE_MONTO) {
      await elegir(soles(texto));
      expect(await escritoEn(MONTO)).toMatch(new RegExp(`^${monto / 100}(\\.00)?$`));
      const marcados = [];
      for (const [otro] of ATAJOS_DE_MONTO) {
        if (await estaMarcado(soles(otro))) marcados.push(otro);
      }
      expect(marcados).toEqual([texto]);
      expect(hayHoja()).toBe(1);
    }
    expect(lineas()).toEqual([]);
  });

  it.each(MONTOS)('escrito, %i céntimos a %i el kilo: «%s» gramos, «%s»', async (monto, precio, _, pesa) => {
    const producto = precio === 350 ? PAPA_P : AZAFRAN_P;
    await abrirInicio(servidor, BODEGA_KILO);
    await pulsar(agregar(producto.nombre));
    await teclear(MONTO, (monto / 100).toFixed(2));
    await seLee(pesa);
  });

  it('con coma vale igual, y el resultado cambia al escribir', async () => {
    await abrirHoja();
    await teclear(MONTO, '1,50');
    await seLee('Pesa 0.429 kg');
    await teclear(MONTO, '5');
    await seLee('Pesa 1.429 kg');
    await teclear(MONTO, '');
    expect(leido()).not.toContain('Pesa ');
    await teclear(MONTO, '3');
    await guardar();
    expect(lineas()).toEqual([['Papa amarilla', { monto: 300 }]]);
  });
});

describe('CA-15 · los atajos de peso', () => {
  const TODOS = [...ATAJOS_CHICOS, ...ATAJOS_GRANDES];
  const marcados = async () => {
    const lista = [];
    for (const [texto] of TODOS) if (await estaMarcado(peso(texto))) lista.push(texto);
    return lista;
  };
  /** Los atajos que forman cada peso, escritos a mano; y lo que dice la casilla. */
  const FORMAN: Record<number, [casilla: RegExp, atajos: string[]]> = {
    0: [/^0?$/, []],
    250: [/^0\.250?$/, ['¼ kilo']],
    500: [/^0\.5(00)?$/, ['½ kilo']],
    1000: [/^1(\.0*)?$/, ['1 kilo']],
    1250: [/^1\.250?$/, ['¼ kilo', '1 kilo']],
    1500: [/^1\.5(00)?$/, ['½ kilo', '1 kilo']],
    4000: [/^4(\.0*)?$/, []],
    677: [/^0\.677$/, []],
  };
  const COMO_LLEGAR: Record<number, string> = {
    0: '',
    250: '0.25',
    500: '0.5',
    677: '0.677',
    1250: '1.25',
    1500: '1.5',
    4000: '4',
  };

  it('las dos filas de atajos', async () => {
    await enPeso();
    for (const [texto] of TODOS) expect(hayOpcion(peso(texto))).toBe(1);
  });

  it.each(TOQUES_DE_ATAJO)('había %i g y se toca %i: quedan %i', async (habia, atajo, queda) => {
    await enPeso();
    await teclear(PESO, COMO_LLEGAR[habia]!);
    const [texto] = TODOS.find(([, g]) => g === atajo)!;
    await elegir(peso(texto));
    const [casillaDice, iluminados] = FORMAN[queda]!;
    expect(await escritoEn(PESO)).toMatch(casillaDice);
    expect(await marcados()).toEqual(iluminados);
    expect(lineas()).toEqual([]);
  });

  it('lo escrito ilumina los atajos que lo forman, y ningún otro', async () => {
    await enPeso();
    await teclear(PESO, '1.25');
    expect(await marcados()).toEqual(['¼ kilo', '1 kilo']);
    await teclear(PESO, '0.677');
    expect(await marcados()).toEqual([]);
  });

  it('«1 kilo» y «¼ kilo»: «1 kilo y 250 gramos · S/ 4.38»', async () => {
    await enPeso();
    await elegir(peso('1 kilo'));
    await elegir(peso('¼ kilo'));
    await seLee('1 kilo y 250 gramos · S/ 4.38');
    await guardar();
    expect(lineas()).toEqual([['Papa amarilla', { gramos: 1250 }]]);
  });
});

describe('CA-16 · lo escrito por peso', () => {
  it.each([
    ['0.677', 677, '677 gramos · S/ 2.37'],
    ['0,677', 677, '677 gramos · S/ 2.37'],
    ['1.25', 1250, '1 kilo y 250 gramos · S/ 4.38'],
    ['1,250', 1250, '1 kilo y 250 gramos · S/ 4.38'],
    ['2', 2000, '2 kilos · S/ 7.00'],
    ['9', 9000, '9 kilos · S/ 31.50'],
    ['1000', 1000, '1 kilo · S/ 3.50'],
    ['1250', 1250, '1 kilo y 250 gramos · S/ 4.38'],
    ['999999', 999_999, '999 kilos y 999 gramos · S/ 3500.00'],
    ['10.', 10_000, '10 kilos · S/ 35.00'],
  ])('«%s» son %i g: «%s», sin preguntar', async (escrito, gramos, resultado) => {
    await enPeso();
    await teclear(PESO, escrito);
    await seLee(resultado);
    expect(leido()).not.toContain('gramos o');
    await guardar();
    expect(lineas()).toEqual([['Papa amarilla', { gramos }]]);
  });

  it.each(DUDOSO)('«%s» se pregunta: dos botones, ninguno elegido', async (escrito, gramos, kilos) => {
    await enPeso();
    await teclear(PESO, escrito);
    await seLee(`¿${escrito} gramos o ${escrito} kilos?`);
    for (const unidad of ['gramos', 'kilos']) {
      const nombre = new RegExp(`^${escrito} ${unidad} · S\\/\\s`);
      expect(hayOpcion(nombre)).toBe(1);
      expect(await estaMarcado(nombre)).toBe(false);
    }
    // Hasta elegir no se agrega.
    expect(lineas()).toEqual([]);
    await guardar();
    await seLee(AVISO_DE_HOJA.faltaElegir);
    expect(lineas()).toEqual([]);
    expect(await escritoEn(PESO)).toBe(escrito);
    await elegir(new RegExp(`^${escrito} gramos ·`));
    await guardar();
    expect(lineas()).toEqual([['Papa amarilla', { gramos }]]);
    await pulsar(PAPA);
    await porPeso();
    await teclear(PESO, escrito);
    await elegir(new RegExp(`^${escrito} kilos ·`));
    await guardar();
    expect(lineas().at(-1)).toEqual(['Papa amarilla', { gramos: kilos }]);
  });

  it('«677»: cada opción con su precio; la elegida se ilumina y sale su resultado', async () => {
    await enPeso();
    await teclear(PESO, '677');
    await seLee(PREGUNTA_677.pregunta, PREGUNTA_677.gramos, PREGUNTA_677.kilos);
    expect(veces(PREGUNTA_677.gramos)).toBe(1);
    await elegir(soles(PREGUNTA_677.gramos));
    expect(await estaMarcado(soles(PREGUNTA_677.gramos))).toBe(true);
    expect(await estaMarcado(soles(PREGUNTA_677.kilos))).toBe(false);
    // El botón y el resultado.
    expect(veces(PREGUNTA_677.gramos)).toBe(2);
    await elegir(soles(PREGUNTA_677.kilos));
    expect(await estaMarcado(soles(PREGUNTA_677.kilos))).toBe(true);
    expect(await estaMarcado(soles(PREGUNTA_677.gramos))).toBe(false);
  });

  it('al pedir que elija se cierra el teclado: el aviso no tapa los dos botones; escribir lo quita', async () => {
    const cerrarTeclado = jest.spyOn(Keyboard, 'dismiss');
    await enPeso();
    await teclear(PESO, '677');
    cerrarTeclado.mockClear();
    await guardar();
    await seLee(AVISO_DE_HOJA.faltaElegir);
    expect(cerrarTeclado).toHaveBeenCalledTimes(1);
    await teclear(PESO, '67');
    expect(leido()).not.toContain(AVISO_DE_HOJA.faltaElegir);
    await elegir(/^67 gramos ·/);
    expect(cerrarTeclado).toHaveBeenCalledTimes(2);
  });

  it('cambiar la casilla borra lo elegido', async () => {
    await enPeso();
    await teclear(PESO, '677');
    await elegir(soles(PREGUNTA_677.kilos));
    await teclear(PESO, '678');
    await teclear(PESO, '677');
    expect(await estaMarcado(soles(PREGUNTA_677.kilos))).toBe(false);
    await guardar();
    await seLee(AVISO_DE_HOJA.faltaElegir);
    expect(lineas()).toEqual([]);
  });
});

describe('plan.md · cambiar de lado', () => {
  it('conserva lo escrito en cada uno, y agrega lo del lado a la vista', async () => {
    await abrirHoja();
    await teclear(MONTO, '2.50');
    await porPeso();
    expect(await escritoEn(PESO)).toBe('');
    await teclear(PESO, '0.5');
    await porMontoLado();
    expect(await escritoEn(MONTO)).toBe('2.50');
    await seLee('Pesa 0.714 kg');
    await porPeso();
    expect(await escritoEn(PESO)).toBe('0.5');
    await guardar();
    expect(lineas()).toEqual([['Papa amarilla', { gramos: 500 }]]);
  });

  it('la siguiente vez abre otra vez en «Por monto» y vacía', async () => {
    await enPeso();
    await elegir(peso('½ kilo'));
    await guardar();
    await pulsar(PAPA);
    expect(await ladoMarcado()).toBe('monto');
    expect(await escritoEn(MONTO)).toBe('');
    await porPeso();
    expect(await escritoEn(PESO)).toBe('');
  });
});

describe('CA-19 · lo que no entra sale con su aviso', () => {
  async function conLeche() {
    await abrirInicio(servidor, BODEGA_KILO);
    await vender([LECHE, 1]);
    await pulsar(PAPA);
  }

  async function noEntra(lado: string, escrito: string, aviso: string) {
    expect(leido()).not.toContain(aviso);
    await guardar();
    await seLee(aviso);
    // Sobre el botón.
    expect(leido().indexOf(aviso)).toBeLessThan(leido().lastIndexOf(AGREGAR));
    expect(await escritoEn(lado)).toBe(escrito);
    expect(await boton(AGREGAR)).toBeEnabled();
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
  }

  it.each([
    ['', AVISO_DE_HOJA.montoNada],
    ['0', AVISO_DE_HOJA.montoNada],
    ['2.505', AVISO_DE_HOJA.montoForma],
    ['1.2.3', AVISO_DE_HOJA.montoForma],
    ['100000', AVISO_DE_HOJA.montoAlto],
    ['3500', AVISO_DE_HOJA.muchosKilos],
  ])('por monto, «%s»: «%s»', async (escrito, aviso) => {
    await conLeche();
    await teclear(MONTO, escrito);
    await noEntra(MONTO, escrito, aviso);
  });

  it.each([
    ['', AVISO_DE_HOJA.pesoNada],
    ['0', AVISO_DE_HOJA.pesoNada],
    ['1.2.3', AVISO_DE_HOJA.pesoForma],
    ['medio', AVISO_DE_HOJA.pesoForma],
    ['1000000', AVISO_DE_HOJA.pesoAlto],
    ['1000.', AVISO_DE_HOJA.pesoAlto],
    ['0.001', AVISO_DE_HOJA.enCero],
  ])('por peso, «%s»: «%s»', async (escrito, aviso) => {
    await conLeche();
    await porPeso();
    await teclear(PESO, escrito);
    await noEntra(PESO, escrito, aviso);
  });

  it('1 g se lee «1 gramo · S/ 0.00» antes de tocar', async () => {
    await enPeso();
    await teclear(PESO, '0.001');
    await seLee('1 gramo · S/ 0.00');
  });

  it('S/ 0.05 de papa se agrega, y en efectivo «Cobrar» ofrece otro medio', async () => {
    await abrirHoja();
    await teclear(MONTO, '0.05');
    await guardar();
    expect(lineas()).toEqual([['Papa amarilla', { monto: 5 }]]);
    await pulsar(VER_VENTA);
    await pulsar('Cobrar');
    await seLee('En efectivo quedaría en S/ 0.00. Cobra con Yape o Plin, o agrega algo más.');
  });

  it('con 200 líneas: «Esta venta ya está llena…»', async () => {
    await abrirInicio(servidor, BODEGA_KILO);
    await venderDeTodo(...Array.from({ length: 200 }, (_, i): [string, number] => [`o${i}`, 100]));
    await pulsar(PAPA);
    await elegir(soles('S/ 2'));
    await guardar();
    await seLee(AVISO_DE_HOJA.topeLineas);
    expect(lineas()).toHaveLength(200);
    expect(await escritoEn(MONTO)).toMatch(/^2(\.00)?$/);
  });

  it('si el total pasa del tope, el aviso de la 006', async () => {
    await abrirInicio(servidor, BODEGA_KILO);
    await venderDeTodo(
      ...Array.from({ length: 10 }, (_, i): [string, number] => [`o${i}`, 9_999_999]),
    );
    await pulsar(PAPA);
    await elegir(soles('S/ 1'));
    await guardar();
    await seLee(AVISO_DE_HOJA.topeTotal);
    expect(lineas()).toHaveLength(10);
  });
});

describe('plan.md · cerrar sin agregar', () => {
  const FORMAS = [
    ['la «X»', () => cerrarHoja()],
    ['tocar fuera', () => tocarFuera()],
  ] as const;

  it.each(FORMAS)('%s: no agrega ni pregunta, y al volver está vacía', async (_, cerrar) => {
    const app = await abrirHoja();
    await elegir(soles('S/ 2'));
    await cerrar();
    expect(hayHoja()).toBe(0);
    expect(app.getPathname()).toBe('/inicio');
    expect(lineas()).toEqual([]);
    expect(leido()).not.toContain('¿');
    await pulsar(PAPA);
    expect(await escritoEn(MONTO)).toBe('');
  });

  it('CA-28 · el botón de atrás cierra la hoja, no la pantalla', async () => {
    const atras = botonAtras();
    const app = await abrirHoja();
    await elegir(soles('S/ 2'));
    await atras();
    expect(hayHoja()).toBe(0);
    expect(app.getPathname()).toBe('/inicio');
    expect(lineas()).toEqual([]);
    await boton(PAPA);
  });
});

describe('CA-18 · dos toques en «Agregar a la venta»', () => {
  it.each([
    ['por monto', async () => void (await elegir(soles('S/ 2'))), PAPA],
    [
      'por peso',
      async () => {
        await porPeso();
        await elegir(peso('½ kilo'));
      },
      PAPA,
    ],
    ['«Otro monto»', async () => void (await elegir(soles('S/ 2'))), OTRO_MONTO],
  ])('%s: una sola línea', async (_, llenar, casillaDeInicio) => {
    await abrirInicio(servidor, BODEGA_KILO);
    await pulsar(casillaDeInicio);
    await llenar();
    // Los dos antes de que la pantalla vuelva a pintarse, como con el dedo rápido: `fireEvent` no
    // sirve, porque tras el primero el botón ya no está y el segundo se pierde.
    const { onClick } = (await boton(AGREGAR)).props as { onClick: (evento: object) => void };
    await act(() => {
      onClick({});
      onClick({});
    });
    await avanzar(500);
    expect(lineas()).toHaveLength(1);
  });
});

describe('plan.md · una clave por cada vez que se abre', () => {
  it('abrir, cerrar y abrir otro producto no comparte clave: cada uno su línea', async () => {
    await abrirHoja();
    await cerrarHoja();
    for (const nombre of [QUESO_P.nombre, 'Papa amarilla', 'Papa amarilla']) {
      await pulsar(agregar(nombre));
      await elegir(soles('S/ 1'));
      await guardar();
    }
    expect(lineas().map(([nombre]) => nombre)).toEqual([
      'Queso fresco',
      'Papa amarilla',
      'Papa amarilla',
    ]);
    expect(new Set(sueltas(venta().lineas).map((l) => l.clave)).size).toBe(3);
  });
});

describe('plan.md · buscando', () => {
  it('la tarjeta abre la hoja; al agregar, la búsqueda queda como estaba', async () => {
    await abrirInicio(servidor, BODEGA_KILO);
    await fireEvent.changeText(screen.getByPlaceholderText('Buscar por nombre o código'), 'queso');
    await avanzar(300);
    await pulsar(agregar(QUESO_P.nombre));
    await seLee('S/ 22.00 el kilo · quedan 3 kg');
    await elegir(soles('S/ 5'));
    await seLee('Pesa 0.227 kg');
    await guardar();
    expect(hayHoja()).toBe(0);
    expect(lineas()).toEqual([['Queso fresco', { monto: 500 }]]);
    expect(screen.getByPlaceholderText('Buscar por nombre o código').props.value).toBe('queso');
    expect(screen.queryByText('Sin código de barras')).toBeNull();
    await boton(agregar(QUESO_P.nombre));
    expect(leido()).not.toContain('Todavía no se puede');
  });
});

describe('dos toques seguidos en el botón de la hoja', () => {
  it('el segundo no toca lo que quedó detrás; medio segundo después, sí', async () => {
    const app = await abrirHoja();
    await elegir(soles('S/ 2'));
    const [agregarla] = botones('Agregar a la venta');
    await fireEvent.press(agregarla!);
    await avanzar(100);
    expect(hayHoja()).toBe(0);
    // Donde estaba el botón ahora está la barra.
    await fireEvent.press(await boton('Escanear'));
    await avanzar(300);
    expect(app.getPathname()).toBe('/inicio');
    expect(lineas()).toHaveLength(1);
    await pulsar('Escanear');
    expect(app.getPathname()).toBe('/escanear');
  });
});

describe('CA-22 · el producto pasa a unidad con la hoja abierta', () => {
  it('no se agrega y se dice', async () => {
    await abrirHoja();
    await elegir(soles('S/ 2'));
    servidor.otroCelular({ id: PAPA_P.id, se_vende_por: 'unidad' });
    await avanzar(31_000);
    expect(hayHoja()).toBe(1);
    // Se dice al llegar, sin esperar el toque, y ya no habla de kilos.
    await seLee(AVISO_DE_HOJA.pasoAUnidad);
    expect(leido()).not.toMatch(/el kilo ·|Pesa/);
    await guardar();
    await seLee(AVISO_DE_HOJA.pasoAUnidad);
    expect(lineas()).toEqual([]);
    expect(botones(VER_VENTA)).toEqual([]);
  });
});

describe('CA-27 · una venta a medias de hace 3 horas', () => {
  const PREGUNTA = 'Quedó una venta a medias';

  async function conVentaDeHaceRato() {
    await abrirInicio(servidor, BODEGA_KILO);
    await venderDeTodo(['antes', PAPA_P, por(100)]);
    irA(Date.now() + TRES_HORAS + 1000);
  }

  it.each([
    ['la papa', PAPA],
    ['«Otro monto»', OTRO_MONTO],
  ])('tocar %s muestra la pregunta y no la hoja', async (_, tocado) => {
    await conVentaDeHaceRato();
    await pulsar(tocado);
    await seLee(PREGUNTA);
    expect(hayHoja()).toBe(0);
    expect(lineas()).toEqual([['Papa amarilla', { monto: 100 }]]);
  });

  it('si se cumplen con la hoja abierta, no se agrega y sale la pregunta', async () => {
    await abrirInicio(servidor, BODEGA_KILO);
    await venderDeTodo(['antes', PAPA_P, por(100)]);
    await pulsar(PAPA);
    await elegir(soles('S/ 2'));
    irA(Date.now() + TRES_HORAS + 1000);
    await guardar();
    await seLee(PREGUNTA);
    expect(hayHoja()).toBe(0);
    expect(lineas()).toEqual([['Papa amarilla', { monto: 100 }]]);
  });
});
