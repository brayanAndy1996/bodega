// Tercera ronda del ataque a la entrega (spec 014, R1): «Ventas por enviar» sin sesión, con ventas de dos
// bodegas y una sin pase. La señal, el servidor, los 401 y los toques van al azar; en cada momento la
// tarjeta tiene que decir lo que de verdad puede salir y, si ya se tocó, cómo terminó el último intento.
import { fireEvent } from 'expo-router/testing-library';

import { avanzar, prepararCelular, TOKEN } from '../acceso/tests/apoyo';
import { EL_23, SOLO_DEL_SERVIDOR } from '../acceso/tests/celulares';
import { AJENA, cerrarApp } from '../productos/tests/catalogo';
import { filasDeCola } from './tests/archivos';
import { celularCerrado, enIngreso, otraBodega, PASE, SEIS, unaDe } from './tests/marcadas';
import { botones, leido } from './tests/pantallas';
import { TEXTO_007 as T } from './tests/sin-senal';
import { irA } from './tests/ventas';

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
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

function azar(semilla: number) {
  let s = semilla * 7919 + 1;
  return (hasta: number) => {
    s = (Math.imul(s, 1103515245) + 12345) & 0x7fffffff;
    return (s >> 8) % hasta;
  };
}

/** De contrato/valores.md, «Ventas por enviar, sin sesión». */
function tarjeta(faltan: number, salen: number): string {
  if (salen === faltan) return T.guardadas;
  if (salen === 0) {
    return faltan === 1
      ? 'Está guardada en tu celular. Se enviará cuando vuelvas a entrar.'
      : 'Están guardadas en tu celular. Se enviarán cuando vuelvas a entrar.';
  }
  const luego = faltan - salen;
  return `Están guardadas en tu celular. ${salen} ${salen === 1 ? 'se envía sola' : 'se envían solas'} cuando hay internet y la app está abierta. ${luego === 1 ? 'La otra se enviará' : `Las otras ${luego} se enviarán`} cuando vuelvas a entrar.`;
}

const TODOS = /Están? guardadas? en tu celular\..*?(app está abierta|vuelvas a entrar)\.( (La otra|Las otras \d+) se enviarán? cuando vuelvas a entrar\.)?/;

it.each(Array.from({ length: 12 }, (_, i) => i + 1))(
  'semilla %i: la tarjeta, el botón y lo de debajo cuadran con lo que puede salir',
  async (semilla) => {
    const al = azar(semilla);
    const deAqui = SEIS.slice(0, 1 + al(6));
    celularCerrado(servidor, deAqui, [
      PASE,
      ['911222333', AJENA.token, AJENA.bodega.id],
    ]);
    servidor.cerrarEste(SOLO_DEL_SERVIDOR, AJENA.token);
    const tokenDe = new Map<string, string | null>(deAqui.map(({ id }) => [id, TOKEN]));
    for (let n = 50; n < 50 + al(4); n += 1) tokenDe.set(unaDe(AJENA.bodega.id, n), AJENA.token);
    if (al(3) === 0) tokenDe.set(unaDe(otraBodega(2), 60), null);
    const todas = [...tokenDe.keys()];

    /** Lo que recibió el celular por cada envío, en orden. `null`: se cortó. */
    const recibido: { suyo: string; status: number | null }[] = [];
    const simulado = globalThis.fetch;
    globalThis.fetch = async (entrada, opciones) => {
      const antes = servidor.de('vender').length;
      let status: number | null = null;
      try {
        const respuesta = await simulado(entrada, opciones);
        status = respuesta.status;
        return respuesta;
      } finally {
        const envio = servidor.de('vender')[antes];
        if (envio) recibido.push({ suyo: envio.autorizacion!.slice('Bearer '.length), status });
      }
    };
    const historia: string[] = [];
    let tocado = false;

    const comprobar = () => {
      const donde = historia.join(' · ');
      const enCola = new Set(filasDeCola().map((f) => f.id));
      const faltan = todas.filter((id) => enCola.has(id));
      // Con esos ya contestó 401: la app no vuelve a probar.
      const malos = new Set(recibido.filter((r) => r.status === 401).map((r) => r.suyo));
      const salen = faltan.filter((id) => {
        const suyo = tokenDe.get(id);
        return suyo && !malos.has(suyo);
      });
      const dice = leido();
      if (faltan.length === 0) {
        expect({ donde, hay: dice.includes(T.vacia) }).toEqual({ donde, hay: true });
        return;
      }
      const titulo =
        faltan.length === 1 ? 'Falta enviar 1 venta' : `Faltan enviar ${faltan.length} ventas`;
      expect({ donde, titulo: dice.includes(titulo) }).toEqual({ donde, titulo: true });
      expect({ donde, tarjeta: TODOS.exec(dice)?.[0] }).toEqual({
        donde,
        tarjeta: tarjeta(faltan.length, salen.length),
      });
      expect({ donde, boton: botones('Enviar ahora').length }).toEqual({
        donde,
        boton: salen.length > 0 ? 1 : 0,
      });
      const debajo = [T.todaviaNo, T.noTodas].filter((t) => dice.includes(t));
      // Un intento termina en el primer envío que se corta: el último envío dice cómo terminó.
      const seCorto = recibido.at(-1)?.status === null;
      expect({ donde, debajo }).toEqual({
        donde,
        debajo: tocado && salen.length > 0 ? [seCorto ? T.todaviaNo : T.noTodas] : [],
      });
      // «La app sigue probando» en una fila, solo de las que pueden salir.
      const probando = dice.split(T.trabada).length - 1;
      expect({ donde, probando: probando <= salen.length }).toEqual({ donde, probando: true });
    };

    servidor.cortado = al(2) === 0;
    historia.push(servidor.cortado ? 'sin señal' : 'con señal');
    await enIngreso(EL_23, '/por-enviar');
    comprobar();
    for (let paso = 0; paso < 30; paso += 1) {
      const que = al(7);
      if (que === 0) {
        servidor.cortado = !servidor.cortado;
        historia.push(servidor.cortado ? 'se va la señal' : 'vuelve la señal');
        continue;
      }
      if (que === 1) {
        const id = todas[al(todas.length)]!;
        if (!servidor.trabadas.delete(id)) servidor.trabadas.add(id);
        historia.push(`${servidor.trabadas.has(id) ? 'se traba' : 'se destraba'} ${id.slice(-2)}`);
        continue;
      }
      if (que === 2 && al(4) === 0) {
        const suyo = al(2) ? TOKEN : AJENA.token;
        servidor.olvidarToken(suyo);
        historia.push(`se olvida ${suyo === TOKEN ? 'el de aquí' : 'el de la otra'}`);
        continue;
      }
      if (que === 6) {
        // Contesta a uno o a dos envíos, y se corta en el siguiente.
        const bien = 1 + al(2);
        servidor.responder('vender', ...Array<'normal'>(bien).fill('normal'), 'sin_conexion');
        historia.push(`se corta tras ${bien}`);
        continue;
      }
      const toca = que >= 3 && botones('Enviar ahora').length > 0;
      if (toca) {
        historia.push('toca');
        tocado = true;
        const doble = al(2) === 0;
        const boton = botones('Enviar ahora')[0]!;
        await fireEvent.press(boton);
        if (doble) await fireEvent.press(boton);
        await avanzar(1000);
      } else {
        historia.push('espera');
        await avanzar(30_000);
        await avanzar(1000);
      }
      comprobar();
    }
    // Ninguna salió con el token de otra bodega, y ninguna entró dos veces.
    for (const [id, suyo] of servidor.entregadas()) expect(suyo).toBe(tokenDe.get(id!));
    const entraron = servidor.ventas().map((v) => v.id);
    expect(new Set(entraron).size).toBe(entraron.length);
    const quedan = filasDeCola().map((f) => f.id);
    expect([...entraron, ...quedan].sort()).toEqual([...todas].sort());
  },
);
