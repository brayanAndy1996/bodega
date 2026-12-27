// Ventas de otra bodega en este celular, con una sesión abierta (spec 014, CA-18; contrato/valores.md,
// «Ventas de otra bodega»): no se envían, y lo dicen «Ventas por enviar» y «Ajustes».
import {
  almacen,
  avanzar,
  guardarSesion,
  OTRO_TOKEN,
  prepararCelular,
  TOKEN,
} from '../acceso/tests/apoyo';
import { EL_23, SOLO_DEL_SERVIDOR } from '../acceso/tests/celulares';
import { AJENA, cerrarApp } from '../productos/tests/catalogo';
import { enRojo } from '../productos/tests/stock';
import { diceEnOrden, noDice } from './tests/anular';
import { colaDe, escribirVentasDeLa006, filasDeCola } from './tests/archivos';
import {
  otraBodega,
  PASE,
  rechazada,
  SEIS,
  TEXTO_014 as T,
  unaDe,
  yaGuardada,
} from './tests/marcadas';
import { arrancar, boton, botones, pulsar, seLee, venta } from './tests/pantallas';
import { TEXTO_007 } from './tests/sin-senal';
import { GASEOSA, irA, TIENDA } from './tests/ventas';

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
  irA(EL_23);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
  guardarSesion();
  almacen.set('pases', JSON.stringify([PASE, ['911222333', OTRO_TOKEN, AJENA.bodega.id]]));
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const NUBE = 'Tus datos están guardados en internet';
const SI_PIERDES = 'Si pierdes o cambias tu celular, entra con tu número y tu PIN.';
const NINGUNA_FALTA = 'No falta enviar ninguna venta.';
const FILA = /^Ventas de otra bodega/;
/** Las que dejó en este celular quien usa la otra bodega. */
const dejoOtra = (cuantas: number) => {
  const suyas = colaDe(cuantas, GASEOSA, EL_23).map((v, i) => ({
    ...v,
    id: `00000000-0000-4000-c000-${String(i).padStart(12, '0')}`,
  }));
  escribirVentasDeLa006({ cola: suyas }, AJENA.bodega.id);
  return suyas.map(({ id }) => id);
};
const abrir = async (ruta: string) => {
  const app = await arrancar(EL_23, ruta);
  await avanzar(1000);
  return app;
};
const deOtras = () => (venta() as { deOtras?: number }).deOtras;

describe('«Ventas por enviar»', () => {
  it('seis: en lugar de «No falta enviar ninguna», y siguen ahí sin enviarse', async () => {
    const suyas = dejoOtra(6);
    await abrir('/por-enviar');
    await seLee(T.deOtras(6));
    noDice(NINGUNA_FALTA, 'S/', AJENA.bodega.nombre, GASEOSA.nombre);
    expect(enRojo()).toEqual([]);
    expect(botones('Enviar ahora')).toEqual([]);
    await avanzar(61_000);
    expect(servidor.enviadas()).toEqual([]);
    expect(filasDeCola().map((f) => f.id)).toEqual(suyas);
  });

  it('una, en singular', async () => {
    dejoOtra(1);
    await abrir('/por-enviar');
    await seLee(T.deOtrasUna);
    noDice(NINGUNA_FALTA, '1 ventas');
  });

  it('con seis suyas, la tarjeta y «Enviar ahora» siguen como siempre', async () => {
    dejoOtra(2);
    escribirVentasDeLa006({ cola: SEIS });
    servidor.cortado = true;
    await abrir('/por-enviar');
    await seLee('Faltan enviar 6 ventas', TEXTO_007.guardadas);
    await pulsar('Enviar ahora');
    await seLee(TEXTO_007.todaviaNo, TEXTO_007.guardadas);
    noDice('vuelvas a entrar', '8 ventas', 'Las otras');
    await boton('Enviar ahora');
  });

  it('debajo de lo demás: las suyas se cuentan aparte', async () => {
    dejoOtra(6);
    escribirVentasDeLa006({ cola: [rechazada(8), yaGuardada(9), ...SEIS.slice(0, 2)] });
    servidor.cortado = true;
    await abrir('/por-enviar');
    await seLee(T.deOtras(6));
    diceEnOrden('Faltan enviar 2 ventas', T.deOtras(6));
    diceEnOrden('1 venta de S/ 12.00 no entró a tus cuentas', T.deOtras(6));
    diceEnOrden(T.yaEstaba, T.deOtras(6));
    noDice('8 ventas');
  });

  it('las rechazadas de otra bodega no cuentan', async () => {
    escribirVentasDeLa006({ cola: [rechazada(8), yaGuardada(9)] }, AJENA.bodega.id);
    await abrir('/por-enviar');
    await seLee(NINGUNA_FALTA);
    noDice('otra bodega', 'S/ 12.00');
  });
});

describe('`deOtras`, en `verVentas`', () => {
  it('las cuenta todas, aunque sean de dos bodegas, y no van con las suyas', async () => {
    dejoOtra(6);
    unaDe(otraBodega(2), 50);
    unaDe(otraBodega(2), 51, { rechazo: 'No.' });
    servidor.cortado = true;
    escribirVentasDeLa006({ cola: SEIS.slice(0, 1) });
    await abrir('/inicio');
    expect(deOtras()).toBe(7);
    expect(venta().porEnviar).toHaveLength(1);
    expect(venta().noAceptadas).toEqual([]);
  });

  it('sin ninguna, 0', async () => {
    escribirVentasDeLa006({ cola: [rechazada(8)] });
    await abrir('/inicio');
    expect(deOtras()).toBe(0);
  });
});

describe('«Ajustes»', () => {
  it('seis: una fila que abre la lista; la nube sigue diciendo que lo suyo está guardado', async () => {
    dejoOtra(6);
    const app = await abrir('/ajustes');
    await seLee('Ventas de otra bodega', '6 ventas por enviar');
    diceEnOrden(T.filaDeOtras, '6 ventas por enviar');
    noDice('Faltan enviar', 'S/', AJENA.bodega.nombre);
    await pulsar(FILA);
    expect(app.getPathname()).toBe('/por-enviar');
    await seLee(T.deOtras(6));
  });

  it.each([1, 6])('con %i de otra, la nube solo responde por esta bodega, y no se toca', async (n) => {
    dejoOtra(n);
    await abrir('/ajustes');
    await seLee(T.nubeDeEsta, T.loDeOtra);
    diceEnOrden(T.nubeDeEsta, T.loDeOtra, T.filaDeOtras);
    noDice(NUBE, SI_PIERDES, 'Lo demás');
    expect(botones(/Lo de (esta|otra) bodega/)).toEqual([]);
  });

  it('con tres suyas por enviar: lo demás de esta bodega, y al tocarla se abre la lista', async () => {
    dejoOtra(6);
    escribirVentasDeLa006({ cola: SEIS.slice(0, 3) });
    servidor.cortado = true;
    const app = await abrir('/ajustes');
    await seLee('Faltan enviar 3 ventas', T.loDemasDeEsta, '6 ventas por enviar');
    noDice(NUBE, TEXTO_007.loDemas, T.nubeDeEsta, '9 ventas');
    // Con lector se oye lo mismo que se lee.
    const nube = await boton('Faltan enviar 3 ventas');
    expect(nube.props.accessibilityHint).toBe(T.loDemasDeEsta);
    await pulsar('Faltan enviar 3 ventas');
    expect(app.getPathname()).toBe('/por-enviar');
  });

  it('sin ventas de otra, o con solo rechazadas, dice lo de siempre', async () => {
    escribirVentasDeLa006({ cola: [rechazada(8), yaGuardada(9)] }, AJENA.bodega.id);
    await abrir('/ajustes');
    await seLee(NUBE, SI_PIERDES);
    noDice('de esta bodega', 'otra bodega');
  });

  it('sin ventas de otra y con tres suyas, también lo de siempre', async () => {
    escribirVentasDeLa006({ cola: SEIS.slice(0, 3) });
    servidor.cortado = true;
    await abrir('/ajustes');
    await seLee('Faltan enviar 3 ventas', TEXTO_007.loDemas);
    noDice('de esta bodega', 'otra bodega');
    const nube = await boton('Faltan enviar 3 ventas');
    expect(nube.props.accessibilityHint).toBe(TEXTO_007.loDemas);
  });

  it('una, en singular', async () => {
    dejoOtra(1);
    await abrir('/ajustes');
    await seLee(T.filaDeOtras, '1 venta por enviar');
  });

  it('sin ninguna, no sale', async () => {
    escribirVentasDeLa006({ cola: [rechazada(8)] });
    await abrir('/ajustes');
    await seLee('Ventas que no entraron a tus cuentas');
    expect(botones(FILA)).toEqual([]);
  });

  it('«Salir» no pregunta por ellas; al salir se entregan con su propio pase', async () => {
    const suyas = dejoOtra(6);
    servidor.cerrarEste(SOLO_DEL_SERVIDOR, OTRO_TOKEN);
    const app = await abrir('/ajustes');
    await pulsar('Salir');
    await avanzar(1000);
    expect(app.getPathname()).toBe('/');
    await seLee(T.listo(6));
    expect(servidor.entregadas()).toEqual(suyas.map((id) => [id, OTRO_TOKEN]));
    expect(servidor.entregadas().map(([, suyo]) => suyo)).not.toContain(TOKEN);
  });
});

it('«Inicio» no lo dice', async () => {
  dejoOtra(6);
  await abrir('/inicio');
  noDice('otra bodega', 'enviar', '6 ventas');
});
