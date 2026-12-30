// Segunda ronda del ataque a la entrega sin sesión (spec 014, A1): la app que muere mientras guarda el
// pase, el mismo número en dos bodegas, la bienvenida con un envío en camino y lo que vuelve a leerse.
import type { SesionAbierta } from '@mi-bodega/cliente';

import { AJENA, cerrarApp, correr, SESION } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import { escribirVentasDeLa006, filasDeCola, idDeVenta, ventaGuardada } from '../ventas/tests/archivos';
import { celularCerrado, enIngreso, IDS, NUMERO, PASE, SEIS, TEXTO_014 as T } from '../ventas/tests/marcadas';
import { arrancar, boton, botones, cerrar, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { correrLaCola, encenderCerrada, encenderSola, type Proceso } from '../ventas/tests/proceso';
import { GASEOSA, irA, TIENDA } from '../ventas/tests/ventas';
import { toqueSeco } from '../ventas/tests/anular';
import {
  almacen,
  avanzar,
  BODEGA,
  demora,
  DISPOSITIVO,
  escrito,
  expuestoEnAlgunLado,
  fallas,
  guardarSesion,
  llenarIngreso,
  llenarRegistro,
  OTRO_TOKEN,
  prepararCelular,
  tocable,
  tocar,
  TOKEN,
  token,
} from './tests/apoyo';
import { EL_23, SOLO_DEL_SERVIDOR } from './tests/celulares';
import { PIN } from './tests/pantallas-celulares';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
});
afterEach(async () => {
  falla.error = null;
  demora.ms = 0;
  fallas.leer.clear();
  fallas.guardar.clear();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  for (const suyo of [TOKEN, OTRO_TOKEN]) expect(expuestoEnAlgunLado(suyo)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const enLaCola = () => filasDeCola().map((f) => f.id);
const entraron = () => servidor.ventas().map((v) => v.id).sort();
const stock = () => servidor.producto(GASEOSA.id).stock;
/** Con qué tokens salió cada una, sin repetir. */
const tokensDe = (ids: string[]) => [
  ...new Set(servidor.entregadas().flatMap(([id, suyo]) => (ids.includes(id!) ? [suyo] : []))),
];

type LaSesion = typeof import('./sesion');
const laSesion = ({ pases }: Proceso) => pases as unknown as LaSesion;

// ---------------------------------------------------------------- el pase que no se llegó a guardar

describe('vuelve a entrar a su bodega y su pase nuevo no se guarda: nada sale con el de antes', () => {
  // Con el de antes, el servidor cuenta la venta como hecha tras aquel cierre: a los 3 días, 422.
  const VIEJO = token(7);
  const NUEVA: SesionAbierta = { ...SESION, token: OTRO_TOKEN };

  /** Entra, `rompe` ocurre al guardar; después vende seis sin señal, le cierran la sesión y entrega. */
  async function entraYVende(rompe: (proceso: Proceso) => Promise<Proceso>) {
    servidor.cerrarEste(SOLO_DEL_SERVIDOR, VIEJO);
    almacen.set('dispositivo', DISPOSITIVO);
    almacen.set('pases', JSON.stringify([[NUMERO, VIEJO, BODEGA.id]]));
    const app = await rompe(encenderSola());
    expect(JSON.parse(almacen.get('sesion')!)).toMatchObject({ token: OTRO_TOKEN });
    app.matar();
    escribirVentasDeLa006({ cola: SEIS });
    servidor.cerrarEste(SOLO_DEL_SERVIDOR, OTRO_TOKEN);
    const otra = encenderSola();
    const cierre = laSesion(otra).olvidarSesion(OTRO_TOKEN, 'servidor');
    await correr();
    await expect(cierre).resolves.toBe('borrada');
    otra.matar();
    const ultima = await encenderCerrada();
    await correrLaCola();
    ultima.matar();
    expect(enLaCola().length + entraron().length).toBe(6);
    expect(tokensDe(IDS)).not.toContain(VIEJO);
  }

  it('la app muere entre guardar la sesión y su pase', () =>
    entraYVende(async (app) => {
      demora.ms = 100;
      void laSesion(app).guardarSesion(NUEVA, NUMERO);
      // 023: antes de guardarla puede leer la que había. Muere apenas quedó escrita, sean los pasos que sean.
      const guardada = () => almacen.get('sesion')?.includes(OTRO_TOKEN) ?? false;
      for (let ms = 0; ms < 2000 && !guardada(); ms += 10) await avanzar(10);
      expect([guardada(), almacen.get('pases')?.includes(OTRO_TOKEN)]).toEqual([true, false]);
      app.matar();
      demora.ms = 0;
      return encenderSola();
    }));

  it.each(['leer', 'guardar'] as const)('en ese momento el celular no puede %s los pases', (cual) =>
    entraYVende(async (app) => {
      fallas[cual].add('pases');
      void laSesion(app).guardarSesion(NUEVA, NUMERO);
      await correr();
      fallas[cual].clear();
      return app;
    }),
  );
});

it('la app muere en cualquier momento al entrar a otra bodega con el mismo número: las seis salen con lo suyo', async () => {
  let entera = false;
  for (let corte = 0; !entera; corte += 1) {
    expect(corte).toBeLessThan(40);
    servidor = prepararCelular();
    celularCerrado(servidor);
    let app = encenderSola();
    demora.ms = 20;
    let termino = false;
    void laSesion(app)
      .guardarSesion(AJENA, NUMERO)
      .then(() => (termino = true));
    await avanzar(corte * 10);
    entera = termino;
    app.matar();
    demora.ms = 0;
    // Si llegó a entrar, cierran esa sesión.
    servidor.cerrarEste(SOLO_DEL_SERVIDOR, AJENA.token);
    app = encenderSola();
    void laSesion(app).olvidarSesion(AJENA.token, 'servidor');
    await correr();
    app.matar();
    app = await encenderCerrada();
    await correrLaCola();
    app.matar();
    expect(entraron()).toEqual(IDS);
    expect(tokensDe(IDS)).toEqual([TOKEN]);
    expect(enLaCola()).toEqual([]);
  }
});

// ---------------------------------------------------------------- la bienvenida

const DE_OTRA = ventaGuardada(60, 300, [[GASEOSA, 1]], { hora: EL_23 - 30_000 });

it('desde la bienvenida, con un envío en camino, su número crea otra bodega: cada una con lo suyo y una vez', async () => {
  celularCerrado(servidor);
  const soltar = servidor.retener('vender');
  await arrancar(EL_23);
  await seLee(T.enviando(6));
  await tocar('Empezar');
  servidor.responder('registrar_bodega', {
    status: 201,
    cuerpo: { token: OTRO_TOKEN, bodega: AJENA.bodega },
  });
  await llenarRegistro({ nombre: AJENA.bodega.nombre, celular: NUMERO, pin: PIN });
  await pulsar('Crear mi bodega');
  await tocable('Ajustes');
  soltar('se_pierde');
  await avanzar(61_000);
  expect(tokensDe(IDS)).toEqual([TOKEN]);
  // La nueva también deja una por enviar, y la cierran.
  await cerrar();
  escribirVentasDeLa006({ cola: [DE_OTRA] }, AJENA.bodega.id);
  servidor.cerrarEste(SOLO_DEL_SERVIDOR, OTRO_TOKEN);
  await arrancar(EL_23);
  await avanzar(61_000);
  await seLee(SOLO_DEL_SERVIDOR);
  expect(tokensDe(IDS)).toEqual([TOKEN]);
  expect(tokensDe([DE_OTRA.id])).toEqual([OTRO_TOKEN]);
  expect(entraron()).toEqual([...IDS, DE_OTRA.id].sort());
  expect(stock()).toBe(17);
  expect(enLaCola()).toEqual([]);
});

it('va y vuelve entre la bienvenida, «Ingreso» y «Ventas por enviar»: un solo envío, sin repetir', async () => {
  celularCerrado(servidor);
  const soltar = servidor.retener('vender');
  const app = await arrancar(EL_23);
  for (let vez = 0; vez < 3; vez += 1) {
    await tocar('Ya tengo cuenta');
    await seLee(T.enviando(6));
    await pulsar('Volver');
    await seLee('Empezar', T.enviando(6));
  }
  expect(app.getPathname()).toBe('/');
  soltar('normal');
  await avanzar(61_000);
  await seLee(T.listo(6));
  expect(servidor.enviadas()).toEqual(IDS);
});

it('toca «Ingresar», vuelve a la bienvenida y la respuesta llega después: entra, y cada venta una vez', async () => {
  celularCerrado(servidor);
  const envio = servidor.retener('vender');
  const ingreso = servidor.retener('ingresar');
  const app = await arrancar(EL_23);
  await tocar('Ya tengo cuenta');
  await llenarIngreso(NUMERO, PIN);
  await pulsar('Ingresar');
  await pulsar('Volver');
  await seLee('Empezar');
  ingreso('normal');
  await avanzar(1000);
  envio('normal');
  await avanzar(61_000);
  expect(app.getPathname()).toBe('/inicio');
  expect(entraron()).toEqual(IDS);
  expect(stock()).toBe(18);
  expect(enLaCola()).toEqual([]);
});

it('la sesión se puede leer otra vez mientras escribe en «Ingreso»: no le borra lo escrito, y al volver entra', async () => {
  guardarSesion();
  almacen.set('pases', JSON.stringify([PASE]));
  escribirVentasDeLa006({ cola: SEIS });
  fallas.leer.add('sesion');
  const app = await arrancar(EL_23);
  await seLee(T.noSeLeen);
  await tocar('Ya tengo cuenta');
  await llenarIngreso(NUMERO, PIN);
  fallas.leer.clear();
  await avanzar(31_000);
  expect(app.getPathname()).toBe('/ingreso');
  await expect(escrito('Tu PIN')).resolves.toBe(PIN);
  expect(servidor.enviadas()).toEqual([]);
  await pulsar('Volver');
  await avanzar(31_000);
  expect(app.getPathname()).toBe('/inicio');
  expect(entraron()).toEqual(IDS);
  expect(servidor.enviadas()).toEqual(IDS);
});

it('los pases no se leen, y vuelven con «Ya tengo cuenta» ya a la vista: salen una vez y el aviso se va', async () => {
  celularCerrado(servidor);
  fallas.leer.add('pases');
  await arrancar(EL_23);
  await seLee(T.noSeLeen);
  await tocar('Ya tengo cuenta');
  fallas.leer.clear();
  await avanzar(31_000);
  await seLee(T.listo(6));
  expect(leido()).not.toContain(T.noSeLeen);
  expect(servidor.enviadas()).toEqual(IDS);
});

it('«Salir» con la cola trabada y otra persona entra a otra bodega: esperan, y salen con lo suyo al salir ella', async () => {
  guardarSesion();
  almacen.set('pases', JSON.stringify([PASE]));
  escribirVentasDeLa006({ cola: SEIS });
  IDS.forEach((id) => servidor.trabadas.add(id));
  const app = await arrancar(EL_23, '/ajustes');
  await avanzar(1000);
  await pulsar('Salir');
  await avanzar(4000);
  if (app.getPathname() !== '/') await pulsar('Salir');
  await avanzar(4000);
  expect(app.getPathname()).toBe('/');
  await seLee(T.esperando(6));
  servidor.responder('ingresar', { status: 201, cuerpo: { token: OTRO_TOKEN, bodega: AJENA.bodega } });
  await tocar('Ya tengo cuenta');
  await llenarIngreso('955666777', PIN);
  await pulsar('Ingresar');
  await tocable('Ajustes');
  servidor.trabadas.clear();
  await avanzar(61_000);
  expect(entraron()).toEqual([]);
  await tocar('Ajustes');
  await seLee('Ventas de otra bodega', '6 ventas por enviar');
  await pulsar('Salir');
  await avanzar(31_000);
  await seLee(T.listo(6));
  expect(tokensDe(IDS)).toEqual([TOKEN]);
  expect(entraron()).toEqual(IDS);
});

it('«Ya la vi»: el disco falla, se repite con dos toques, y queda vista también al abrir otra vez', async () => {
  const yaEstaba = {
    ...ventaGuardada(8, 300, [[GASEOSA, 1]], {
      hora: EL_23 - 3_600_000,
      rechazo: 'Esta venta ya se había guardado con otros datos. Vale la primera.',
    }),
    enCuentas: true,
  };
  celularCerrado(servidor, [yaEstaba]);
  await enIngreso(EL_23, '/por-enviar');
  falla.error = new Error('disco');
  await pulsar(T.yaLaVi);
  expect(botones(T.yaLaVi)).toHaveLength(1);
  falla.error = null;
  const elBoton = await boton(T.yaLaVi);
  await toqueSeco(elBoton);
  await toqueSeco(elBoton);
  await avanzar(300);
  await seLee('No falta enviar ninguna venta.');
  await cerrar();
  await arrancar(EL_23);
  await avanzar(1000);
  expect(leido()).not.toMatch(/ya estaba|no entró/);
  expect(enLaCola()).toEqual([idDeVenta(8)]);
  expect(servidor.pedidos).toEqual([]);
});
