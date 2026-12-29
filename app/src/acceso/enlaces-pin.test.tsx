// CA-19 y «un enlace a "Crear mi PIN nuevo"» (spec 021, «Ataques que cubre»): cualquiera puede armar un
// enlace `mibodega://…`. Ninguno pone un código, un celular ni un PIN, ni enciende la opción de cerrar los
// demás, ni hace decir algo a «Inicio», ni cambia a quién se le escribe.
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';
import { Linking } from 'react-native';

import { cerrarApp } from '../productos/tests/catalogo';
import { hayBoton, noDice } from '../ventas/tests/anular';
import { arrancar, leido, pulsar } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import {
  avanzar,
  avisos,
  campo,
  guardarSesion,
  MENSAJE,
  prepararCelular,
  tocable,
} from './tests/apoyo';
import { EL_23, REDMI, SAMSUNG } from './tests/celulares';
import { mensajeDelPanel } from './tests/mensaje-del-panel';
import {
  CODIGO,
  enlaceWhatsapp,
  enOlvide,
  entrarCon,
  estaMarcada,
  llenarCrear,
  loSacaron,
  opcionesDeCerrar,
  PASOS_CON_CONTACTO,
  PIN_NUEVO,
  sonLosPasos,
  TEXTO_021 as T,
  valorDe,
} from './tests/pin-olvidado';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let abrir: jest.SpyInstance;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  abrir = jest.spyOn(Linking, 'openURL');
  abrir.mockReset().mockResolvedValue(true);
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const con = (claves: string[], valor: string) =>
  claves.map((clave) => `${clave}=${encodeURIComponent(valor)}`).join('&');
const CODIGOS = con(['codigo', 'código', 'code', 'mensaje', 'texto', 'valor'], CODIGO);
const DATOS = [
  CODIGOS,
  con(['celular', 'numero', 'telefono'], '900000002'),
  con(['pin', 'nuevo', 'repetido', 'repite'], '246813'),
].join('&');
const SI = ['si', 'true', '1']
  .map((valor) =>
    con(['cerrar_los_demas', 'cerrarLosDemas', 'cerrar_otros', 'cerrar', 'marcada', 'demas'], valor),
  )
  .join('&');
const AJENO = '900111222';
const MARCA = 'MandaTuPINal900111222';
const CASILLAS = [T.celular, T.codigo, T.pin, T.repite];

describe('CA-19 · «Crear mi PIN nuevo» por un enlace', () => {
  it.each([
    ['con el código, el celular y el PIN', DATOS],
    ['con el mensaje entero', con(['codigo', 'mensaje', 'texto'], mensajeDelPanel())],
  ])('%s: se abre vacía y no envía nada', async (_, consulta) => {
    await arrancar(EL_23, `/crear-pin?${consulta}&enviar=si`);
    await avanzar(2000);
    await campo(T.codigo);
    for (const casilla of CASILLAS) expect(await valorDe(casilla)).toBe('');
    expect(avisos()).toEqual([]);
    expect(servidor.de('crear_pin_con_codigo')).toEqual([]);
  });

  it('con la pantalla ya abierta, un enlace no cambia lo escrito', async () => {
    await enOlvide();
    await pulsar(T.tengoCodigo);
    await llenarCrear({ codigo: '2222 3333 4444' });
    await act(() => router.navigate(`/crear-pin?${DATOS}`));
    await avanzar(1000);
    const codigo = (await valorDe(T.codigo)).replace(/ /g, '');
    expect(['', '222233334444']).toContain(codigo);
    expect(['', PIN_NUEVO]).toContain(await valorDe(T.pin));
    expect(servidor.de('crear_pin_con_codigo')).toEqual([]);
  });
});

describe('CA-19 · «Olvidé mi PIN» por un enlace', () => {
  it('no cambia a quién se le escribe, ni qué se le dice', async () => {
    const consulta = [
      con(['whatsapp', 'contacto', 'celular', 'numero', 'telefono'], AJENO),
      con(['mensaje', 'texto', 'text', 'aviso', 'titulo'], MARCA),
    ].join('&');
    await enOlvide(`/pin-olvidado?${consulta}`);
    sonLosPasos(PASOS_CON_CONTACTO);
    expect(leido().replace(/\s/g, '')).not.toContain(AJENO);
    await pulsar(T.escribir);
    expect(abrir.mock.calls).toEqual([[enlaceWhatsapp(T.mensajeOlvide)]]);
  });

  it('y con el contacto sin configurar, el del enlace no lo reemplaza', async () => {
    servidor.contacto = null;
    await enOlvide(`/pin-olvidado?${con(['whatsapp', 'contacto'], AJENO)}`);
    expect(hayBoton(T.escribir)).toBe(false);
    expect(abrir).not.toHaveBeenCalled();
  });
});

describe('CA-19 · «Ingreso» por un enlace', () => {
  it('sin `cerrada=si` no sale la opción, se diga lo que se diga', async () => {
    await arrancar(EL_23, `/ingreso?${SI}&cierre=${MARCA}`);
    await campo('Tu PIN');
    // Que falte la opción solo dice algo si el resto de la 021 ya está.
    expect(hayBoton(T.olvidaste)).toBe(true);
    expect(opcionesDeCerrar()).toEqual([]);
  });

  it('con `cerrada=si` sale apagada, y entrar así no cierra a nadie', async () => {
    servidor.celulares = [REDMI];
    await arrancar(EL_23, `/ingreso?cerrada=si&${SI}`);
    expect(await estaMarcada()).toBe(false);
    await entrarCon();
    await tocable('Ajustes');
    const [pedido] = servidor.de('ingresar');
    const { cerrar_los_demas } = pedido!.cuerpo as { cerrar_los_demas?: unknown };
    expect(cerrar_los_demas ?? false).toBe(false);
    expect(servidor.celulares.map((c) => c.id)).toContain(REDMI.id);
    noDice('Cerramos');
  });

  it('a quien ya sacaron, un enlace no se la enciende', async () => {
    guardarSesion();
    servidor.celulares = [{ ...SAMSUNG, este: true }, REDMI];
    await loSacaron(servidor);
    await act(() => router.navigate(`/ingreso?cerrada=si&${SI}`));
    await avanzar(1000);
    expect(await estaMarcada()).toBe(false);
    expect(avisos().filter((aviso) => aviso !== MENSAJE.cerradoPorElDueno)).toEqual(
      avisos().filter((aviso) => aviso === MENSAJE.sesionCerrada),
    );
  });
});

it('CA-19 · «Inicio» por un enlace no dice que cerró ni que cambió el PIN', async () => {
  guardarSesion();
  const consulta = [
    con(['cerrados', 'celulares_cerrados', 'cerramos'], '2'),
    con(['restablecido', 'pin', 'pin_nuevo'], String(EL_23)),
    con(['aviso', 'mensaje'], MARCA),
  ].join('&');
  await arrancar(EL_23, `/inicio?${consulta}`);
  await tocable('Ajustes');
  await avanzar(1000);
  noDice('Cerramos', T.yaVale, MARCA);
});
