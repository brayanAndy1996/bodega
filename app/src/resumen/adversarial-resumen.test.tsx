// Ataques al resumen en el celular (spec 015, A1): que un número se vea como de hoy sin serlo, que quede
// una ganancia a la vista de quien ya no es dueño, y que una venta cuente dos veces o ninguna al cruzarse
// el envío con el pedido del resumen.
import { act } from 'expo-router/testing-library';

import { avanzar, prepararCelular, volverDelFondo } from '../acceso/tests/apoyo';
import { conHoy, elMartes } from '../acceso/tests/resumen';
import { cerrarApp } from '../productos/tests/catalogo';
import { dice, noDice } from '../ventas/tests/anular';
import { colaDe, escribirVentasDeLa006 } from '../ventas/tests/archivos';
import { confirmar, HOY, irACobrar, pulsar, vender, venta } from '../ventas/tests/pantallas';
import { GASEOSA, irA, laVenta, LECHE, llenar, YAPE } from '../ventas/tests/ventas';
import { abrirCon, conEtiqueta, pedidos, TEXTO_015 as T } from './tests/apoyo';

jest.mock(
  'expo-secure-store',
  () =>
    jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
      .almacenSeguro,
);
jest.mock(
  'expo-crypto',
  () => jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
  servidor.resumen = elMartes();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** Lo del martes más lo que este servidor tiene guardado en este momento: 4.50 por leche. */
const conLoQueEntro = () => {
  const n = servidor.ventas().length;
  return conHoy({ vendido: 5750 + 450 * n, ventas: 5 + n });
};
/** Desde ahora el servidor suma de verdad: cada pedido ve las ventas que ya entraron. */
const queSume = () => Object.defineProperty(servidor, 'resumen', { get: conLoQueEntro });

async function venderUnaLeche() {
  await llenar(laVenta(), [LECHE, 1]);
  await act(() => void laVenta().confirmar(YAPE));
  await avanzar(50);
}

/** Lo que dice la tarjeta de «Inicio», en céntimos; `null`, sin monto. */
function hoyVendiste(): number | null {
  const [tarjeta] = conEtiqueta((e) => /^Hoy vendiste S\//.test(e));
  if (!tarjeta) return null;
  const etiqueta = String(tarjeta.props.accessibilityLabel ?? tarjeta.props['aria-label']);
  return Number(etiqueta.replace(/[^\d]/g, ''));
}

// ---------------------------------------------------------------- como de hoy, sin serlo

// CA-19: «si cambia el día con la app abierta, lo de ayer no se muestra como de hoy». El celular está en
// el mostrador con la pantalla prendida, y nadie lo toca.
it.each(['/inicio', '/resumen'])(
  'en %s, con la pantalla quieta, al pasar la medianoche no queda lo de ayer como de hoy',
  async (ruta) => {
    await abrirCon(servidor, ruta, Date.parse('2026-12-23T04:59:00Z'));
    dice('57.50');
    servidor.resumen = conHoy({
      desde: '2026-12-23',
      vendido: 0,
      ventas: 0,
      mas_vendidos: [],
    });
    // Las 12:04 de la noche.
    await avanzar(5 * 60_000);
    noDice('57.50');
    dice('S/ 0.00');
  },
);

// ---------------------------------------------------------------- la ganancia, a quien ya no es dueño

// CA-16: «Con 403, «Resumen» queda sin ganancia ni avisos de costo».
it('al dueño que deja de serlo no le queda la ganancia de antes, aunque falle el otro pedido', async () => {
  await abrirCon(servidor);
  dice('14.25', T.sinCosto('S/ 4.90'));
  servidor.esVendedor = true;
  servidor.resumen = null;
  await volverDelFondo(61);
  expect(pedidos(servidor)).toEqual([2, 1]);
  noDice('14.25', 'ganancia', T.sinCosto('S/ 4.90'));
});

// ---------------------------------------------------------------- cada venta, una vez

it('el resumen preguntó justo antes del envío: al final están todas, y ninguna por enviar', async () => {
  queSume();
  await abrirCon(servidor, '/inicio');
  expect(hoyVendiste()).toBe(5750);
  // Pregunta, y la respuesta sale del servidor antes de que entre ninguna, pero llega después.
  const soltar = servidor.retener('ver_resumen_dueno');
  await volverDelFondo(61);
  const deAntes = conLoQueEntro();
  for (let i = 0; i < 4; i += 1) await venderUnaLeche();
  await avanzar(500);
  expect(servidor.ventas()).toHaveLength(4);
  soltar({ status: 200, cuerpo: deAntes });
  await avanzar(1000);
  expect(venta().porEnviar).toEqual([]);
  expect(hoyVendiste()).toBe(5750 + 4 * 450);
});

it('vender sin parar mientras se pide: cada pantalla quieta termina con la cuenta justa', async () => {
  queSume();
  await abrirCon(servidor, '/inicio');
  for (let i = 1; i <= 12; i += 1) {
    const soltar = [servidor.retener('vender'), servidor.retener('ver_resumen_dueno')];
    await venderUnaLeche();
    // Unas veces contesta primero uno y otras el otro.
    if (i % 2) soltar.reverse();
    for (const uno of soltar) {
      uno('normal');
      await avanzar((i % 4) * 7);
    }
    servidor.sinRespuestasPuestas();
    await avanzar(300);
    expect([i, venta().porEnviar.length, hoyVendiste()]).toEqual([i, 0, 5750 + 450 * i]);
  }
});

it('si el servidor no contesta el envío, el resumen no espera para siempre', async () => {
  escribirVentasDeLa006({ cola: colaDe(3, GASEOSA, HOY) });
  servidor.responder('vender', ...Array.from({ length: 40 }, () => 'colgado' as const));
  await abrirCon(servidor);
  // Lo que tarda la app en rendirse con un pedido, y un poco más.
  await avanzar(12_000);
  dice('57.50', T.porEnviar(3));
  // Y sigue sirviendo: pasado el minuto se pide otra vez.
  const [antes] = pedidos(servidor);
  await volverDelFondo(61);
  await avanzar(12_000);
  expect(pedidos(servidor)[0]).toBeGreaterThan(antes);
});

// La venta entró, pero la respuesta se perdió por la mala señal: el celular la tiene por enviar. Hasta el
// siguiente envío puede salir sumada y a la vez «Sin contar 1 por enviar»: ese rato está aceptado en la
// 015, porque si el resumen empezara el envío cambiaría el orden de las ventas. Lo que sí se promete: se
// suma una sola vez, y en 30 segundos como máximo ya no falta.
it('una venta que entró sin saberlo se suma una vez, y en 30 segundos ya no sale por enviar', async () => {
  queSume();
  await abrirCon(servidor, '/inicio');
  await avanzar(61_000);
  // El segundo intento, al abrir «Venta registrada», ni llega.
  servidor.responder('vender', 'se_pierde', 'sin_conexion');
  await vender([LECHE, 1]);
  await irACobrar();
  await confirmar();
  expect(servidor.ventas()).toHaveLength(1);
  expect(venta().porEnviar).toHaveLength(1);
  await pulsar('Volver al inicio');
  for (let s = 0; s <= 70; s += 1) {
    expect([s, hoyVendiste()]).toEqual([s, 6200]);
    if (s >= 30) {
      expect([s, venta().porEnviar.length]).toEqual([s, 0]);
      noDice(T.sinContar(1));
    }
    await avanzar(1000);
  }
  // Se envió otra vez con el mismo identificador, y sigue siendo una.
  expect(new Set(servidor.de('vender').map((p) => p.ruta)).size).toBe(1);
  expect(servidor.de('vender').length).toBeGreaterThan(2);
  expect(servidor.ventas()).toHaveLength(1);
});
