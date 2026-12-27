// «Ventas por enviar» sin sesión (spec 014, CA-16 y CA-18; contrato/valores.md, «Ventas por enviar, sin
// sesión»): lo que dice la tarjeta sale de cuántas pueden salir en ese momento, y no de haber tocado. Con
// sesión, en `por-enviar.test.tsx` y `de-otra-bodega.test.tsx`; las medidas, en `medidas-entrega.test.tsx`.
import type { TestInstance } from 'test-renderer';

import {
  aLaVista,
  avanzar,
  error,
  expuestoEnAlgunLado,
  prepararCelular,
  TOKEN,
} from '../acceso/tests/apoyo';
import { EL_23, SOLO_DEL_SERVIDOR } from '../acceso/tests/celulares';
import { AJENA, cerrarApp } from '../productos/tests/catalogo';
import { diceEnOrden, noDice } from './tests/anular';
import { filasDeCola } from './tests/archivos';
import {
  celularCerrado,
  enIngreso,
  IDS,
  PASE,
  rechazada,
  SEIS,
  TEXTO_014 as T,
  unaDe,
} from './tests/marcadas';
import { botones, leido, pulsar, seLee, venta } from './tests/pantallas';
import { TEXTO_007 } from './tests/sin-senal';
import { irA, TIENDA } from './tests/ventas';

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
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  for (const suyo of [TOKEN, AJENA.token]) expect(expuestoEnAlgunLado(suyo)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const { guardadas: TODAS, todaviaNo: SIN_RED, noTodas: NO_TODAS, trabada: TRABADA } = TEXTO_007;
const CUANDO_VUELVAS = 'cuando vuelvas a entrar';
const PASE_DE_OTRA: [string, string, string] = ['911222333', AJENA.token, AJENA.bodega.id];

const enLaCola = () => filasDeCola().map((f) => f.id);
const abrir = () => enIngreso(EL_23, '/por-enviar');
/** Dos de otra bodega que también usó este celular. */
const dosDeOtra = () => [50, 51].map((n) => unaDe(AJENA.bodega.id, n));
/** Con dos bodegas y los dos pases, las dos cerradas. */
function deDosBodegas(cola = SEIS) {
  celularCerrado(servidor, cola, [PASE, PASE_DE_OTRA]);
  servidor.cerrarEste(SOLO_DEL_SERVIDOR, AJENA.token);
}
/** Vuelve la señal, y la app prueba sola. */
async function vuelveLaSenal() {
  servidor.cortado = false;
  await avanzar(31_000);
}
const veces = (texto: string) => leido().split(texto).length - 1;
/** «Enviar ahora» está o no, diga lo que diga mientras envía. */
const hayBoton = () => botones(/^(Enviar ahora|Enviando…)$/).length === 1;
/** El lector lo dice solo al cambiar: ese texto, o algo que lo contiene, es una región viva o un aviso. */
function seLeeSolo(texto: string) {
  const esa = aLaVista().filter(
    (e) => e.type === 'Text' && e.children.length === 1 && e.children[0] === texto,
  );
  expect(esa).toHaveLength(1);
  for (let e: TestInstance | null = esa[0]!; e; e = e.parent) {
    const { accessibilityLiveRegion: viva, accessibilityRole, role } = e.props;
    if (viva === 'polite' || viva === 'assertive') return true;
    if (accessibilityRole === 'alert' || role === 'alert') return true;
  }
  return false;
}
/** Nada de lo que va debajo del botón, ni lo de «Ingreso». */
const nadaDebajo = () => noDice(SIN_RED, NO_TODAS, 'No borres la app.', 'Listo.');

describe('pueden salir todas', () => {
  it('el texto de siempre, antes y después de tocar sin conexión', async () => {
    celularCerrado(servidor);
    servidor.cortado = true;
    await abrir();
    await seLee('Faltan enviar 6 ventas', 'S/ 18.00', TODAS);
    noDice(CUANDO_VUELVAS, SIN_RED);
    await pulsar('Enviar ahora');
    await seLee('Faltan enviar 6 ventas', TODAS, SIN_RED);
    diceEnOrden(TODAS, 'Enviar ahora', SIN_RED);
    noDice(CUANDO_VUELVAS, NO_TODAS, 'Faltan enviar 6 ventas.');
    expect(hayBoton()).toBe(true);
    expect(enLaCola()).toEqual(IDS);
  });

  it('de dos bodegas, cada una con su pase: se cuentan juntas', async () => {
    deDosBodegas();
    dosDeOtra();
    servidor.cortado = true;
    await abrir();
    await seLee('Faltan enviar 8 ventas', 'S/ 24.00', TODAS);
    noDice(CUANDO_VUELVAS, 'Las otras');
  });

  it('si el servidor contesta y no entran, la app sigue probando', async () => {
    celularCerrado(servidor);
    IDS.forEach((id) => servidor.trabadas.add(id));
    await abrir();
    await pulsar('Enviar ahora');
    await avanzar(1000);
    await seLee(TODAS, NO_TODAS);
    diceEnOrden('Enviar ahora', NO_TODAS);
    noDice(SIN_RED, CUANDO_VUELVAS);
  });

  it('una estaba trabada y ahora no hay internet: dice eso, y no que el servidor contestó', async () => {
    celularCerrado(servidor);
    servidor.trabadas.add(IDS[0]!);
    servidor.trabadas.add(IDS[1]!);
    await abrir();
    await seLee(TRABADA);
    servidor.cortado = true;
    await pulsar('Enviar ahora');
    await seLee(SIN_RED);
    noDice(NO_TODAS);
  });

  it('se toca y entran todas: ninguna falta', async () => {
    celularCerrado(servidor);
    servidor.cortado = true;
    await abrir();
    servidor.cortado = false;
    await pulsar('Enviar ahora');
    await avanzar(1000);
    await seLee(TEXTO_007.vacia);
    nadaDebajo();
    expect(enLaCola()).toEqual([]);
  });
});

describe('pueden salir algunas', () => {
  it('6 de 8, antes y después de tocar sin conexión', async () => {
    celularCerrado(servidor);
    const DOS = dosDeOtra();
    servidor.cortado = true;
    await abrir();
    await seLee('Faltan enviar 8 ventas', 'S/ 24.00', T.salenSeisDeOcho);
    noDice(TODAS, SIN_RED);
    await pulsar('Enviar ahora');
    await seLee('Faltan enviar 8 ventas', T.salenSeisDeOcho, SIN_RED);
    diceEnOrden(T.salenSeisDeOcho, 'Enviar ahora', SIN_RED);
    // Ni lo de «Ingreso», que cuenta también las que no pueden.
    noDice(TODAS, NO_TODAS, T.esperandoYOtras(8, 6, 2));
    expect(hayBoton()).toBe(true);
    expect(servidor.enviadas().filter((id) => DOS.includes(id))).toEqual([]);
  });

  it('1 y 1, en singular, antes y después', async () => {
    celularCerrado(servidor, SEIS.slice(0, 1));
    unaDe(AJENA.bodega.id, 50);
    servidor.cortado = true;
    await abrir();
    await seLee('Faltan enviar 2 ventas', 'S/ 6.00', T.saleUnaDeDos);
    await pulsar('Enviar ahora');
    await seLee(T.saleUnaDeDos, SIN_RED);
    noDice('1 se envían', 'Las otras 1');
  });

  it('se toca y entran las 6: baja el número, cambia el texto y se va el botón', async () => {
    celularCerrado(servidor);
    const DOS = dosDeOtra();
    servidor.cortado = true;
    await abrir();
    await seLee(T.salenSeisDeOcho);
    servidor.cortado = false;
    await pulsar('Enviar ahora');
    await avanzar(1000);
    await seLee('Faltan enviar 2 ventas', 'S/ 6.00', T.ningunaSale);
    noDice(T.salenSeisDeOcho, TODAS);
    nadaDebajo();
    expect(hayBoton()).toBe(false);
    expect(seLeeSolo(T.ningunaSale)).toBe(true);
    expect(enLaCola()).toEqual(DOS);
  });

  it('entran sin tocar nada, y queda una: también cambia, y en singular', async () => {
    celularCerrado(servidor);
    unaDe(AJENA.bodega.id, 50);
    servidor.cortado = true;
    await abrir();
    await vuelveLaSenal();
    await seLee('Falta enviar 1 venta', 'S/ 3.00', T.ningunaSaleUna);
    nadaDebajo();
    expect(hayBoton()).toBe(false);
  });

  it('el servidor contesta y las 6 siguen: dice que la app sigue probando', async () => {
    celularCerrado(servidor);
    dosDeOtra();
    IDS.forEach((id) => servidor.trabadas.add(id));
    await abrir();
    await pulsar('Enviar ahora');
    await avanzar(1000);
    await seLee('Faltan enviar 8 ventas', T.salenSeisDeOcho, NO_TODAS);
    noDice(SIN_RED);
  });
});

describe('no puede salir ninguna', () => {
  it.each([
    [6, SEIS, 'Faltan enviar 6 ventas', T.ningunaSale],
    [1, SEIS.slice(0, 1), 'Falta enviar 1 venta', T.ningunaSaleUna],
  ])('sin pase, con %i: cuándo se enviarán, y sin botón', async (_, cola, titulo, texto) => {
    celularCerrado(servidor, cola, []);
    await abrir();
    await seLee(titulo, texto);
    noDice(TODAS, 'Se envían solas');
    nadaDebajo();
    expect(hayBoton()).toBe(false);
    // Al final de la lista sí va, una sola vez.
    diceEnOrden(texto, TEXTO_007.noBorres);
    expect(veces('No borres')).toBe(1);
    await avanzar(61_000);
    await seLee(texto);
    expect(servidor.pedidos).toEqual([]);
  });

  it('tras un 401 al abrir', async () => {
    celularCerrado(servidor);
    servidor.olvidarToken(TOKEN);
    await abrir();
    await seLee('Faltan enviar 6 ventas', T.ningunaSale);
    noDice(TODAS);
    nadaDebajo();
    expect(hayBoton()).toBe(false);
    expect(enLaCola()).toEqual(IDS);
  });

  it('tras un 401 al tocar: se va el botón, y lo nuevo se lee solo', async () => {
    celularCerrado(servidor);
    servidor.cortado = true;
    await abrir();
    await seLee(TODAS);
    servidor.olvidarToken(TOKEN);
    servidor.cortado = false;
    await pulsar('Enviar ahora');
    await avanzar(1000);
    await seLee('Faltan enviar 6 ventas', T.ningunaSale);
    noDice(TODAS);
    nadaDebajo();
    expect(hayBoton()).toBe(false);
    expect(seLeeSolo(T.ningunaSale)).toBe(true);
  });

  it('tras un 401 de los que la app prueba sola: lo de antes de tocar también se quita', async () => {
    celularCerrado(servidor);
    servidor.cortado = true;
    await abrir();
    await pulsar('Enviar ahora');
    await seLee(TODAS, SIN_RED);
    servidor.olvidarToken(TOKEN);
    await vuelveLaSenal();
    await seLee('Faltan enviar 6 ventas', T.ningunaSale);
    noDice(TODAS);
    nadaDebajo();
    expect(hayBoton()).toBe(false);
  });

  it('solo una no aceptada: no hay tarjeta que explicar', async () => {
    celularCerrado(servidor, [rechazada(8)], []);
    await abrir();
    await seLee('1 venta de S/ 12.00 no entró a tus cuentas');
    noDice(CUANDO_VUELVAS, 'guardadas en tu celular', 'guardada en tu celular');
    expect(hayBoton()).toBe(false);
  });
});

describe('el 401 de una de dos bodegas, al tocar', () => {
  /** El de `TOKEN`; después sigue la otra, que contesta así. */
  async function tocarCon(...deLaOtra: Parameters<typeof servidor.responder>[1][]) {
    servidor.olvidarToken(TOKEN);
    servidor.cortado = false;
    servidor.responder('vender', error(401, 'sesion_cerrada', SOLO_DEL_SERVIDOR), ...deLaOtra);
    await pulsar('Enviar ahora');
    await avanzar(1000);
  }

  it('la otra no tiene señal: el texto cambia y debajo va solo cómo le fue a esa', async () => {
    deDosBodegas();
    dosDeOtra();
    servidor.cortado = true;
    await abrir();
    await seLee(TODAS);
    await tocarCon('sin_conexion');
    await seLee('Faltan enviar 8 ventas', T.salenDosDeOcho, SIN_RED);
    noDice(TODAS, NO_TODAS);
    expect(hayBoton()).toBe(true);
  });

  it('a la otra le contestó un 503: no todas entraron', async () => {
    deDosBodegas();
    const DOS = dosDeOtra();
    DOS.forEach((id) => servidor.trabadas.add(id));
    servidor.cortado = true;
    await abrir();
    await tocarCon();
    await seLee('Faltan enviar 8 ventas', T.salenDosDeOcho, NO_TODAS);
    noDice(TODAS, SIN_RED);
  });

  it('la otra entra: quedan las del 401, sin botón ni nada debajo', async () => {
    deDosBodegas();
    dosDeOtra();
    servidor.cortado = true;
    await abrir();
    await tocarCon();
    await seLee('Faltan enviar 6 ventas', T.ningunaSale);
    nadaDebajo();
    expect(hayBoton()).toBe(false);
  });
});

describe('una fila trabada que ya no puede salir', () => {
  it('tras un 401 no dice que la app sigue probando', async () => {
    celularCerrado(servidor);
    servidor.trabadas.add(IDS[0]!);
    servidor.trabadas.add(IDS[1]!);
    await abrir();
    await seLee(TRABADA);
    servidor.olvidarToken(TOKEN);
    await avanzar(31_000);
    await seLee(T.ningunaSale);
    noDice(TRABADA, 'sigue probando');
    expect(venta().porEnviar.map((v) => v.trabada)).toEqual(Array(6).fill(false));
  });

  it('la de otra bodega, que sí puede, lo sigue diciendo', async () => {
    deDosBodegas(SEIS.slice(0, 1));
    const deOtra = unaDe(AJENA.bodega.id, 50);
    servidor.trabadas.add(IDS[0]!);
    servidor.trabadas.add(deOtra);
    await abrir();
    await seLee(TRABADA);
    expect(veces(TRABADA)).toBe(2);
    servidor.olvidarToken(TOKEN);
    await avanzar(31_000);
    await seLee('Faltan enviar 2 ventas', T.saleUnaDeDos);
    expect(veces(TRABADA)).toBe(1);
    expect(venta().porEnviar.filter((v) => v.trabada).map((v) => v.id)).toEqual([deOtra]);
  });
});
