// CA-12 y CA-13 (spec 016): «Anotar gasto». Textos de contrato/valores.md y cifras escritas a mano.
import { screen } from 'expo-router/testing-library';
import { DeviceEventEmitter, Keyboard, TextInput } from 'react-native';

import {
  avanzar,
  avisos,
  campo,
  escrito,
  prepararCelular,
  uuid,
} from '../acceso/tests/apoyo';
import { elMartes } from '../acceso/tests/resumen';
import { medidasDeSiempre, medirDe, saleElTeclado } from '../clientes/tests/pantallas';
import { noSeVenJuntos } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { sinCortar, teclaAtras } from '../productos/tests/stock';
import { dice, noDice, toqueSeco } from '../ventas/tests/anular';
import { boton, botones, HOY } from '../ventas/tests/pantallas';
import { irA, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  abrirGastos,
  abrirHoja,
  ANOTAR,
  enviados,
  enviar,
  filasDeGasto,
  lasCompras,
  llenar,
  losGastos,
  nombreDelBoton,
  paginas,
  T,
  tocarY,
} from './tests/apoyo';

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
  servidor.productos = TIENDA_POR_KILO;
  servidor.resumen = elMartes();
  servidor.gastos = losGastos();
  servidor.comprasDelDueno = lasCompras();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

afterEach(medidasDeSiempre);

/** Los que ya estaban sin quitar. */
const DE_ANTES = [
  ['Agua', 4130, '2026-11-30'],
  ['Alquiler', 35000, '2026-12-01'],
  ['Luz', 8640, '2026-12-15'],
  ['Pasajes al mercado', 1450, '2026-12-20'],
  ['Bolsas', 1200, '2026-12-22'],
];
const RUTA = (n: number) => `PUT /v1/dueno/gastos/${uuid(n)}`;
const CUERPO = '{"concepto":"Luz","monto":8640,"fecha":"2026-12-22"}';

describe('CA-12 · tres toques y el monto', () => {
  it('«Anotar gasto», «Luz», el monto y el botón, que dice cuánto', async () => {
    await abrirGastos(servidor);
    await abrirHoja(); // toque 1
    expect(await nombreDelBoton()).toBe('Anotar gasto');
    dice(T.enQue, T.cuanto, T.cuando, 'Hoy', ...T.paraTocar);
    const foco = jest.spyOn(TextInput.prototype as unknown as { focus: () => void }, 'focus');
    await tocarY(/^Luz$/); // toque 2
    expect(await escrito(T.enQue)).toBe('Luz');
    // Sin monto, tocar uno de los seis deja el dedo en el monto: no hace falta otro toque.
    expect(foco).toHaveBeenCalled();
    await llenar('Luz', '86.40');
    expect(await nombreDelBoton()).toBe('Anotar gasto de S/ 86.40');
    await enviar(); // toque 3
    expect(enviados(servidor, 'anotar_gasto')).toEqual([[RUTA(1), CUERPO]]);
    expect(servidor.gastosVivos()).toEqual([...DE_ANTES, ['Luz', 8640, '2026-12-22']]);
    dice('Listo. Anotaste S/ 86.40 de Luz.', 'S/ 549.30', '5 gastos');
    expect(filasDeGasto()).toContain('Quitar Luz, S/ 86.40, Hoy');
    expect(botones(/^Cerrar$/)).toEqual([]);
  });

  it('a 360 × 640 con el teclado abierto se ven el monto y el botón', async () => {
    medirDe(360, 640);
    await abrirGastos(servidor);
    await abrirHoja();
    await saleElTeclado(280);
    await llenar('Luz', '86.40');
    expect(noSeVenJuntos(() => false, await campo(T.cuanto), await boton(ANOTAR))).toEqual([]);
  });

  // Con el teclado abierto, el aviso quitaba sitio y tapaba la casilla del monto (V1).
  it.each([
    ['sin concepto', '', '5', T.sinConcepto],
    ['sin monto', 'Luz', '', T.sinMonto],
    ['con 0', 'Luz', '0', T.montoCero],
    ['con un monto muy alto', 'Luz', '100000', T.montoAlto],
  ])(
    'a 360 × 640, %s: se cierra el teclado, queda lo escrito y se ven la casilla y el aviso',
    async (_, concepto, monto, aviso) => {
      medirDe(360, 640);
      await abrirGastos(servidor);
      await abrirHoja();
      await saleElTeclado(280);
      // Como en el celular: al cerrarse el teclado la pantalla recupera su alto.
      const cerrarTeclado = jest.spyOn(Keyboard, 'dismiss').mockImplementation(() => {
        medirDe(360, 640);
        DeviceEventEmitter.emit('keyboardDidHide', {});
      });
      // El simulado de React Native trae las llamadas de antes.
      cerrarTeclado.mockClear();
      await llenar(concepto, monto);
      await enviar();
      expect(cerrarTeclado).toHaveBeenCalled();
      expect(avisos()).toEqual([aviso]);
      expect([await escrito(T.enQue), await escrito(T.cuanto)]).toEqual([concepto, monto]);
      const casilla = await campo(T.cuanto);
      const dicho = screen.getByText(sinCortar(aviso));
      expect(noSeVenJuntos(() => false, casilla, dicho)).toEqual([]);
      expect(servidor.de('anotar_gasto')).toEqual([]);
    },
  );

  it.each([
    ['', '5', T.sinConcepto],
    ['Luz', '', T.sinMonto],
    ['Luz', '0', T.montoCero],
    ['Luz', '100000', T.montoAlto],
  ])('en «%s» con monto «%s» lo dice y no envía nada', async (concepto, monto, aviso) => {
    await abrirGastos(servidor);
    await abrirHoja();
    await llenar(concepto, monto);
    await enviar();
    dice(aviso);
    expect(servidor.de('anotar_gasto')).toEqual([]);
    expect(await escrito(T.enQue)).toBe(concepto);
  });

  it.each([
    ['2026-12-22T15:42:00Z', 51, '2026-11-01', '1 de noviembre'],
    ['2027-01-03T15:42:00Z', 33, '2026-12-01', '1 de diciembre'],
    ['2027-03-01T15:42:00Z', 28, '2027-02-01', '1 de febrero'],
  ])('«¿Cuándo fue?», visto el %s: %i días atrás llega al %s y no pasa', async (ahora, dias, fecha, dicho) => {
    irA(Date.parse(ahora));
    await abrirGastos(servidor, Date.parse(ahora));
    await abrirHoja();
    const despues = async () => (await boton('Un día después')).props.accessibilityState as object;
    expect(await despues()).toMatchObject({ disabled: true });
    await tocarY('Un día antes', 10);
    dice('Ayer');
    for (let i = 1; i < dias; i += 1) await tocarY('Un día antes', 10);
    dice(dicho);
    expect((await boton('Un día antes')).props.accessibilityState).toMatchObject({ disabled: true });
    await llenar('Luz', '5');
    await enviar();
    expect(servidor.de('anotar_gasto').map((p) => p.cuerpo?.fecha)).toEqual([fecha]);
    dice('Listo. Anotaste S/ 5.00 de Luz.');
  });
});

describe('CA-13 · sin respuesta se dice, y no se anota dos veces', () => {
  it.each(['sin_conexion', 'se_pierde'] as const)(
    '%s: otro toque lleva el mismo identificador y los mismos datos',
    async (falla) => {
      await abrirGastos(servidor);
      await abrirHoja();
      await llenar('Luz', '86.40');
      servidor.responder('anotar_gasto', falla);
      await enviar();
      dice(T.sinRespuesta);
      expect([await escrito(T.enQue), await escrito(T.cuanto)]).toEqual(['Luz', '86.40']);
      await enviar();
      expect(enviados(servidor, 'anotar_gasto')).toEqual([
        [RUTA(1), CUERPO],
        [RUTA(1), CUERPO],
      ]);
      expect(servidor.gastosVivos()).toEqual([...DE_ANTES, ['Luz', 8640, '2026-12-22']]);
      // Si ya había entrado (200), lo dice así; si no, es el primero.
      dice(
        falla === 'se_pierde'
          ? 'Ya estaba anotado: S/ 86.40 de Luz.'
          : 'Listo. Anotaste S/ 86.40 de Luz.',
        'S/ 549.30',
        '5 gastos',
      );
    },
  );

  it('tres veces sin respuesta y con el servidor colgado: siempre el mismo pedido', async () => {
    await abrirGastos(servidor);
    await abrirHoja();
    await llenar('Luz', '86.40');
    servidor.responder('anotar_gasto', 'se_pierde', 'colgado', 'sin_conexion');
    await enviar();
    await enviar();
    await avanzar(20_000);
    dice(T.sinRespuesta);
    await enviar();
    await enviar();
    expect(new Set(enviados(servidor, 'anotar_gasto').map((p) => p.join())).size).toBe(1);
    expect(servidor.de('anotar_gasto')).toHaveLength(4);
    expect(servidor.gastosVivos()).toHaveLength(6);
  });

  it('dos toques seguidos anotan uno', async () => {
    await abrirGastos(servidor);
    await abrirHoja();
    await llenar('Luz', '86.40');
    const soltar = servidor.retener('anotar_gasto');
    const elBoton = await boton(ANOTAR);
    await toqueSeco(elBoton);
    await toqueSeco(elBoton);
    await avanzar(300);
    expect(servidor.de('anotar_gasto')).toHaveLength(1);
    soltar('normal');
    await avanzar(300);
    expect(servidor.gastosVivos()).toHaveLength(6);
  });

  it('el siguiente gasto, aunque diga lo mismo, lleva otro identificador', async () => {
    await abrirGastos(servidor);
    for (let i = 0; i < 2; i += 1) {
      await abrirHoja();
      expect([await escrito(T.enQue), await escrito(T.cuanto)]).toEqual(['', '']);
      await llenar('Luz', '86.40');
      await enviar();
    }
    const rutas = enviados(servidor, 'anotar_gasto').map(([ruta]) => ruta);
    expect(new Set(rutas).size).toBe(2);
    expect(servidor.gastosVivos()).toHaveLength(7);
  });

  it('tras un 409 dice por qué, pide la lista otra vez y usa un identificador nuevo', async () => {
    await abrirGastos(servidor);
    await abrirHoja();
    await llenar('Luz', '86.40');
    servidor.responder('anotar_gasto', 'se_pierde');
    await enviar();
    // Se corrige el monto antes de repetir: el `id` ya está con otros datos.
    await llenar('Luz', '90');
    const listas = servidor.de('ver_gastos').length;
    await enviar();
    dice('Ese gasto ya se había anotado con otros datos. Míralo en tu lista.');
    expect(servidor.de('ver_gastos').length).toBe(listas + 1);
    await enviar();
    const [a, b, c] = enviados(servidor, 'anotar_gasto').map(([ruta]) => ruta);
    expect(a).toBe(b);
    expect(c).not.toBe(b);
    expect(servidor.gastosVivos()).toHaveLength(7);
  });

  it('503 no dice si entró: el mismo identificador, y al cerrar se pide la lista otra vez', async () => {
    await abrirGastos(servidor);
    await abrirHoja();
    await llenar('Luz', '86.40');
    const mensaje = 'El servidor no responde. Prueba de nuevo en un minuto.';
    const no = { status: 503, cuerpo: { codigo: 'no_disponible', mensaje } };
    servidor.responder('anotar_gasto', no, no);
    await enviar();
    dice(mensaje);
    await enviar();
    expect(new Set(enviados(servidor, 'anotar_gasto').map((p) => p.join())).size).toBe(1);
    const antes = paginas(servidor, 'ver_gastos').length;
    await tocarY('Cerrar');
    expect(paginas(servidor, 'ver_gastos').length).toBe(antes + 1);
  });

  it('cerrar con una duda pide la lista otra vez, donde ya sale, y olvida lo escrito', async () => {
    await abrirGastos(servidor);
    await abrirHoja();
    await llenar('Cuadernos', '7');
    servidor.responder('anotar_gasto', 'se_pierde');
    await enviar();
    await tocarY('Cerrar');
    expect(filasDeGasto()).toContain('Quitar Cuadernos, S/ 7.00, Hoy');
    dice('S/ 469.90', '5 gastos');
    await abrirHoja();
    expect([await escrito(T.enQue), await escrito(T.cuanto)]).toEqual(['', '']);
    noDice(T.sinRespuesta);
  });

  it('un 422 del servidor se muestra y no se pierde lo escrito', async () => {
    await abrirGastos(servidor);
    await abrirHoja();
    await llenar('Luz', '86.40');
    const mensaje = 'Elige un día de este mes o del mes pasado, hasta hoy.';
    servidor.responder('anotar_gasto', {
      status: 422,
      cuerpo: { codigo: 'fecha_invalida', mensaje },
    });
    await enviar();
    dice(mensaje);
    expect([await escrito(T.enQue), await escrito(T.cuanto)]).toEqual(['Luz', '86.40']);
  });

  it('con 403 al anotar, queda el mensaje del servidor y nada más', async () => {
    await abrirGastos(servidor);
    await abrirHoja();
    await llenar('Luz', '86.40');
    servidor.esVendedor = true;
    await enviar();
    dice('dueño');
    noDice('Gastaste', 'S/ 462.90', 'Bolsas', T.anotar);
    expect(botones(ANOTAR)).toEqual([]);
  });

  it('mientras se envía, ni «Cerrar» ni «atrás» cierran: se ve en qué quedó', async () => {
    const atras = teclaAtras();
    await abrirGastos(servidor);
    await abrirHoja();
    await llenar('Luz', '86.40');
    const soltar = servidor.retener('anotar_gasto');
    await enviar();
    await tocarY('Cerrar');
    await atras();
    await campo(T.cuanto);
    soltar('normal');
    await avanzar(500);
    dice('Listo. Anotaste S/ 86.40 de Luz.');
    expect(botones(/^Cerrar$/)).toEqual([]);
  });
});
