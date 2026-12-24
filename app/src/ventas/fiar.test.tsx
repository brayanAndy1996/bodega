// 07b «Cobrar» con «Fiado» (spec 010: CA-16, CA-17, CA-18, CA-21, CA-28 y CA-29; plan.md,
// «Pantallas»; contrato/valores.md, «Orden y búsqueda» y «Textos»; docs/diseno 07b). La hoja de
// buscar está en `hoja-clientes.test.tsx`; ir a «Cliente nuevo» y volver, en
// `clientes/desde-cobrar.test.tsx`.
import { act, screen } from 'expo-router/testing-library';

import { avanzar, guardarSesion, prepararCelular, tocable } from '../acceso/tests/apoyo';
import { ANGEL, CARMEN, CLIENTES, JULIO, LUCIA, unCliente } from '../clientes/tests/clientes';
import {
  BUSCAR_CLIENTE,
  CLIENTE_NUEVO,
  cobrandoCo01,
  elegidos,
  escondidos,
  FIADO,
  fiandoCo01,
  filas,
  hay,
  medidasDeSiempre,
  medioElegido,
  medirDe,
  persona,
  quienes,
  sinInternetDesdeAyer,
  TEXTO_010 as T,
  vuelveLaSenal,
} from '../clientes/tests/pantallas';
import { cerrarApp } from '../productos/tests/catalogo';
import { teclaAtras } from '../productos/tests/stock';
import { disco, falla } from '../tests/expo-sqlite';
import { dice, noDice } from './tests/anular';
import {
  abrirInicio,
  arrancar,
  boton,
  CARAMELO,
  cerrar,
  cobrando,
  CON_TARJETA,
  confirmar,
  EFECTIVO,
  elegir,
  HOY,
  irACobrar,
  leido,
  lineas,
  opcion,
  pulsar,
  seLee,
  venta,
  venderDeTodo,
  YAPE_PLIN,
} from './tests/pantallas';
import { CO_01_COMPLETO, irA, TIENDA_POR_KILO } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
});
afterEach(async () => {
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});
afterEach(() => {
  disco.espera = null;
  falla.sinEspacio = false;
});

const FIAR_A_CARMEN = 'Fiar S/ 17.00 a Sra. Carmen';
const seLeFio = () => servidor.cuentas().map((m) => [m.cliente_id, m.cambio]);

describe('CA-16 · fiar en tres toques', () => {
  it('«Fiado», la persona y «Fiar S/ 17.00 a Sra. Carmen»', async () => {
    const app = await cobrandoCo01(servidor);
    await elegir(FIADO); // 1
    await elegir(persona('Sra. Carmen')); // 2
    await pulsar(FIAR_A_CARMEN); // 3
    expect(app.getPathname()).toBe('/venta-lista');
    await seLee('Venta registrada');
    expect(servidor.ventas()).toMatchObject([
      { total: 1700, redondeo: 0, datos: { pago: { medio: 'fiado', cliente_id: CARMEN.id } } },
    ]);
    expect(seLeFio()).toEqual([[CARMEN.id, 1700]]);
    expect(servidor.cliente(CARMEN.id).deuda).toBe(2950);
  });

  it('el cuarto medio dice qué hace, y no pide con cuánto paga', async () => {
    await cobrandoCo01(servidor);
    dice('Fiado', 'Se anota en su cuenta');
    expect(medioElegido()).toEqual(['Efectivo']);
    noDice('¿A quién le fías?');
    await elegir(FIADO);
    expect(medioElegido()).toEqual([expect.stringMatching(FIADO)]);
    dice('¿A quién le fías?', 'Total a cobrar S/ 17.00');
    noDice('¿Con cuánto paga?', 'Sin vuelto', 'Redondeo', 'Mira en tu Yape');
    expect(hay('Confirmar venta')).toBe(0);
  });

  it('CA-1 · un fiado no se redondea: 2.37 son 2.37', async () => {
    servidor.clientes = CLIENTES;
    await abrirInicio(servidor, [...TIENDA_POR_KILO, CARAMELO]);
    await cobrando([CARAMELO, 1]);
    await seLee('Total a cobrar S/ 2.30');
    await elegir(FIADO);
    await seLee('Total a cobrar S/ 2.37');
    noDice('Redondeo', 'Suma');
    await elegir(persona('Lucía Peña'));
    // 8.20 + 2.37.
    await seLee('Con esta deberá S/ 10.57');
    await pulsar('Fiar S/ 2.37 a Lucía Peña');
    expect(seLeFio()).toEqual([[LUCIA.id, 237]]);
  });

  it.each([
    [844, 3],
    [640, 2],
  ])('con %i de alto se ven %i personas y «Buscar otro cliente»', async (alto, cuantas) => {
    medirDe(alto === 640 ? 360 : 390, alto);
    await fiandoCo01(servidor);
    // De ayer, de hace 2 días y de hace 5; Ángel, a quien nunca se le fió, queda para buscarlo.
    expect(quienes()).toEqual(['Sra. Carmen', 'Lucía Peña', 'Don Julio del 302'].slice(0, cuantas));
    expect(hay(T.buscarOtro)).toBe(1);
  });

  it('si ya se ven todos, no hay a quién más buscar', async () => {
    await fiandoCo01(servidor, [CARMEN, JULIO]);
    expect(quienes()).toEqual(['Sra. Carmen', 'Don Julio del 302']);
    expect(hay(T.buscarOtro)).toBe(0);
  });

  it.each<[string, () => Promise<unknown>]>([
    ['con internet', () => cobrandoCo01(servidor)],
    [
      'y sin internet',
      async () => {
        await sinInternetDesdeAyer(servidor);
        await venderDeTodo(...CO_01_COMPLETO);
        await irACobrar();
      },
    ],
  ])('en 360 × 640 %s, todo lo que hace falta se ve sin desplazar', async (_, abrir) => {
    medirDe(360, 640);
    await abrir();
    await elegir(FIADO);
    await elegir(persona('Sra. Carmen'));
    expect(
      escondidos(
        ...(await Promise.all([EFECTIVO, YAPE_PLIN, CON_TARJETA, FIADO].map(opcion))),
        ...(await Promise.all(quienes().map((nombre) => opcion(persona(nombre))))),
        screen.getByText(/^Con esta deberá/),
        await boton(FIAR_A_CARMEN),
      ),
    ).toEqual([]);
    expect(quienes()).toHaveLength(2);
    noDice('Calcula el vuelto', 'Se anota en su cuenta');
  });

  it('un nombre largo va en un renglón del botón, y el lector lo dice entero', async () => {
    const largo = 'Señora Maximiliana Huamanchumo del 1402B';
    expect(largo).toHaveLength(40);
    await fiandoCo01(servidor, [unCliente(1, { nombre: largo })]);
    await elegir(persona(largo));
    await boton(`Fiar S/ 17.00 a ${largo}`);
    expect(screen.getByText(new RegExp(`^Fiar S/\\s17\\.00 a ${largo}`)).props.numberOfLines).toBe(1);
  });
});

describe('CA-17 · a la persona correcta', () => {
  it('nadie viene elegido, y sin elegir no se puede fiar', async () => {
    const app = await fiandoCo01(servidor);
    expect(elegidos()).toEqual([]);
    noDice('Con esta deberá');
    expect(await boton(T.nadie)).toBeDisabled();
    await pulsar(T.nadie);
    expect(app.getPathname()).toBe('/cobrar');
    expect(venta().porEnviar).toEqual([]);
    expect(servidor.de('vender')).toEqual([]);
  });

  it('tampoco si hay un solo cliente', async () => {
    await fiandoCo01(servidor, [CARMEN]);
    expect(elegidos()).toEqual([]);
    expect(await boton(T.nadie)).toBeDisabled();
  });

  it('al cambiar de persona, el botón y lo que deberá son de la nueva', async () => {
    await fiandoCo01(servidor);
    await elegir(persona('Sra. Carmen'));
    await elegir(persona('Lucía Peña'));
    expect(elegidos()).toEqual(['Lucía Peña']);
    dice('Con esta deberá S/ 25.20');
    noDice('Con esta deberá S/ 29.50');
    expect(hay(FIAR_A_CARMEN)).toBe(0);
    await pulsar('Fiar S/ 17.00 a Lucía Peña');
    expect(seLeFio()).toEqual([[LUCIA.id, 1700]]);
  });

  it('una bajada que cambiaría el orden no mueve la lista; al volver a entrar, sí', async () => {
    await fiandoCo01(servidor);
    const antes = ['Sra. Carmen', 'Lucía Peña', 'Don Julio del 302'];
    expect(quienes()).toEqual(antes);
    servidor.otroCelularFia(ANGEL.id, 100, HOY);
    servidor.otroCelularFia(JULIO.id, 500, HOY - 60_000);
    await avanzar(31_000);
    // La deuda nueva sí se ve: 8.50 + 5.00.
    dice('Ya debe S/ 13.50');
    expect(quienes()).toEqual(antes);
    await elegir(persona('Lucía Peña'));
    servidor.otroCelularFia(LUCIA.id, 100, HOY + 1000);
    await avanzar(31_000);
    expect(quienes()).toEqual(antes);
    expect(elegidos()).toEqual(['Lucía Peña']);

    await pulsar('Volver');
    await pulsar('Cobrar');
    await elegir(FIADO);
    expect(quienes()).toEqual(['Lucía Peña', 'Ángel Quispe', 'Don Julio del 302']);
  });

  it('dos con el mismo nombre se distinguen por su celular', async () => {
    await fiandoCo01(servidor, [
      CARMEN,
      unCliente(5, { nombre: 'SRA. CÁRMEN' }),
      { ...JULIO, celular: '900111222' },
    ]);
    dice('Ya debe S/ 12.50 · cel. termina en 321', 'Sin deuda · sin celular');
    // De quien no se repite no se dice.
    noDice('termina en 222');
    expect(filas()[0]).toContain('termina en 321');
    expect(filas()[2]).toContain('sin celular');
  });

  it('tocar otro medio y volver conserva a quién se eligió', async () => {
    await fiandoCo01(servidor);
    await elegir(persona('Lucía Peña'));
    await elegir(EFECTIVO);
    noDice('¿A quién le fías?');
    await boton('Confirmar venta');
    await elegir(FIADO);
    expect(elegidos()).toEqual(['Lucía Peña']);
    // Y si al final paga, no se le fía a nadie.
    await elegir(CON_TARJETA);
    await confirmar();
    expect(servidor.ventas()).toMatchObject([{ datos: { pago: { medio: 'tarjeta' } } }]);
    expect(seLeFio()).toEqual([]);
  });

  it('una venta no hereda a quién se le fió la de antes', async () => {
    await fiandoCo01(servidor);
    await elegir(persona('Sra. Carmen'));
    await pulsar(FIAR_A_CARMEN);
    await pulsar('Volver al inicio');
    await venderDeTodo(...CO_01_COMPLETO);
    await irACobrar();
    expect(medioElegido()).toEqual(['Efectivo']);
    await elegir(FIADO);
    expect(elegidos()).toEqual([]);
    // CA-22: ya cuenta lo recién fiado.
    dice('Ya debe S/ 29.50');
  });
});

describe('CA-18 · lo que debe y lo que deberá', () => {
  it.each([
    ['Sra. Carmen', 'Ya debe S/ 12.50', 'Con esta deberá S/ 29.50'],
    ['Ángel Quispe', 'Sin deuda', 'Con esta deberá S/ 17.00'],
  ])('%s: «%s» y «%s»', async (nombre, debe, debera) => {
    await fiandoCo01(servidor, [CARMEN, ANGEL]);
    dice(debe);
    noDice('Con esta deberá');
    await elegir(persona(nombre));
    dice(debe, debera);
    const oido = filas().find((fila) => fila.startsWith(nombre));
    expect(oido!.toLowerCase()).toContain(debe.toLowerCase());
    expect(oido!.toLowerCase()).toContain(debera.toLowerCase());
  });

  it('no hay tope: a quien debe S/ 50000.00 se le fía igual', async () => {
    await fiandoCo01(servidor, [{ ...CARMEN, deuda: 5_000_000 }]);
    await elegir(persona('Sra. Carmen'));
    dice('Ya debe S/ 50000.00', 'Con esta deberá S/ 50017.00');
    await pulsar(FIAR_A_CARMEN);
    await seLee('Venta registrada');
    expect(servidor.cliente(CARMEN.id).deuda).toBe(5_001_700);
  });
});

describe('CA-21 · sin internet y sin nadie', () => {
  it('se fía a los guardados y se dice de cuándo son; «+ Cliente nuevo» está apagado', async () => {
    const app = await sinInternetDesdeAyer(servidor);
    await venderDeTodo(...CO_01_COMPLETO);
    await irACobrar();
    noDice(T.necesita);
    await elegir(FIADO);
    dice(T.deAyer, T.necesita);
    expect(await boton(CLIENTE_NUEVO)).toBeDisabled();
    await pulsar(CLIENTE_NUEVO);
    expect(app.getPathname()).toBe('/cobrar');
    await elegir(persona('Sra. Carmen'));
    await pulsar(FIAR_A_CARMEN);
    await seLee('Venta registrada');
    expect(venta().porEnviar).toMatchObject([
      { total: 1700, pago: { medio: 'fiado', cliente_id: CARMEN.id } },
    ]);
  });

  it('al volver la señal se enciende solo, y la venta y la persona siguen', async () => {
    await sinInternetDesdeAyer(servidor);
    await venderDeTodo(...CO_01_COMPLETO);
    await irACobrar();
    await elegir(FIADO);
    await elegir(persona('Sra. Carmen'));
    await vuelveLaSenal(servidor);
    expect(await boton(CLIENTE_NUEVO)).toBeEnabled();
    noDice(T.necesita, 'Sin internet');
    expect(elegidos()).toEqual(['Sra. Carmen']);
    expect(lineas()).toHaveLength(4);
    await boton(FIAR_A_CARMEN);
  });

  it('sin clientes lo dice y ofrece agregar', async () => {
    await fiandoCo01(servidor, []);
    dice(T.sinClientes);
    expect(await boton('Agregar cliente')).toBeEnabled();
    expect(await boton(T.nadie)).toBeDisabled();
    expect(hay(T.buscarOtro)).toBe(0);
    noDice('Sin internet', T.trayendo);
  });

  it('sin internet y sin clientes dice qué hacer, y todavía se cobra de otra forma', async () => {
    await sinInternetDesdeAyer(servidor, { clientes: [] });
    await venderDeTodo(...CO_01_COMPLETO);
    await irACobrar();
    await elegir(FIADO);
    dice(T.primero);
    noDice(T.sinClientes);
    expect(await boton(T.nadie)).toBeDisabled();
    await elegir(EFECTIVO);
    await confirmar();
    expect(venta().porEnviar).toHaveLength(1);
  });

  it('mientras baja la primera lista lo dice, y al llegar se ven solos', async () => {
    const soltar = servidor.retener('listar_clientes');
    await fiandoCo01(servidor);
    dice(T.trayendo);
    noDice(T.sinClientes, T.primero);
    soltar('normal');
    await avanzar(500);
    noDice(T.trayendo);
    expect(quienes()[0]).toBe('Sra. Carmen');
  });
});

describe('CA-28 · un solo fiado', () => {
  it('dos toques en «Fiar» guardan uno, y detrás queda «Inicio»', async () => {
    const atras = teclaAtras();
    const app = await fiandoCo01(servidor);
    await elegir(persona('Sra. Carmen'));
    const fia = await boton(FIAR_A_CARMEN);
    // El segundo llega antes de que el botón se apague.
    await act(() => {
      const { onClick: tocar } = fia.props as { onClick: (evento: object) => void };
      const evento = { persist: () => {}, stopPropagation: () => {}, nativeEvent: {} };
      tocar(evento);
      tocar(evento);
    });
    await seLee('Venta registrada');
    await avanzar(1000);
    expect(app.getPathname()).toBe('/venta-lista');
    expect(seLeFio()).toEqual([[CARMEN.id, 1700]]);
    expect(servidor.ventas()).toHaveLength(1);
    expect(venta().porEnviar).toEqual([]);
    await atras();
    expect(app.getPathname()).toBe('/inicio');
  });

  it('mientras se guarda no se puede cambiar de persona ni volver', async () => {
    const app = await fiandoCo01(servidor);
    await elegir(persona('Sra. Carmen'));
    let soltar = () => {};
    disco.espera = new Promise<void>((listo) => (soltar = listo));
    await pulsar(FIAR_A_CARMEN);
    await elegir(persona('Lucía Peña'));
    expect(elegidos()).toEqual(['Sra. Carmen']);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/cobrar');
    disco.espera = null;
    await act(() => soltar());
    await avanzar(1000);
    dice('Le fiaste a Sra. Carmen');
    expect(seLeFio()).toEqual([[CARMEN.id, 1700]]);
  });

  it('si el celular no puede guardarlo, lo dice, y el segundo toque lo guarda', async () => {
    const app = await fiandoCo01(servidor);
    await elegir(persona('Sra. Carmen'));
    falla.sinEspacio = true;
    await pulsar(FIAR_A_CARMEN);
    dice('Tu celular no pudo guardar la venta.');
    // Ese botón aquí no está: no se le puede mandar a tocarlo.
    noDice('Confirmar venta');
    expect(app.getPathname()).toBe('/cobrar');
    expect(elegidos()).toEqual(['Sra. Carmen']);
    expect(lineas()).toHaveLength(4);
    falla.sinEspacio = false;
    await pulsar(FIAR_A_CARMEN);
    await seLee('Venta registrada');
    expect(seLeFio()).toEqual([[CARMEN.id, 1700]]);
  });
});

describe('CA-29 · un enlace a «Cobrar»', () => {
  const CONSULTA = `medio=fiado&fiado=1&cliente=${CARMEN.id}&cliente_id=${CARMEN.id}&id=${CARMEN.id}&elegido=${CARMEN.id}&nombre=MarcaAjena&buscar=MarcaAjena`;

  it('no elige el medio ni a la persona, y no guarda nada', async () => {
    guardarSesion();
    servidor.productos = TIENDA_POR_KILO;
    servidor.clientes = CLIENTES;
    await arrancar();
    await venderDeTodo(...CO_01_COMPLETO);
    await cerrar();
    const app = await arrancar(HOY, `/cobrar?${CONSULTA}`);
    await tocable('Confirmar venta');
    await avanzar(500);
    expect(medioElegido()).toEqual(['Efectivo']);
    await elegir(FIADO);
    expect(elegidos()).toEqual([]);
    expect(await boton(T.nadie)).toBeDisabled();
    expect(screen.queryByLabelText(BUSCAR_CLIENTE)).toBeNull();
    expect(leido()).not.toContain('MarcaAjena');
    expect(app.getPathname()).toBe('/cobrar');
    expect(servidor.de('vender')).toEqual([]);
    expect(servidor.de('crear_cliente')).toEqual([]);
  });
});
