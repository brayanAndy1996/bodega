// Ataques al stock que se ve por kilo (spec 008, tarea A1): pesadas en la cola mientras el producto
// cambia de forma, de precio o de stock en otro celular. La cuenta se hace aparte.
import type { Producto } from '@mi-bodega/cliente';

import { avanzar, prepararCelular } from '../acceso/tests/apoyo';
import { gramosDeMonto } from '../acceso/tests/ventas';
import { centimos } from '../calculo';
import { verCatalogo } from '../productos/catalogo';
import { correr } from '../productos/tests/catalogo';
import { abrirPantalla, seVe, stocksPintados } from './tests/app';
import {
  confirmada,
  GASEOSA,
  irA,
  laVenta,
  llevar,
  PAPA_3,
  pesa,
  por,
  QUESO,
  sueltas,
  terminar,
  TIENDA_POR_KILO,
  YAPE,
} from './tests/ventas';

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
  irA(Date.parse('2026-12-22T15:42:00Z'));
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const venta = () => laVenta().verVentas();
const azar = (semilla: number) => () => {
  semilla = (semilla * 1_103_515_245 + 12_345) % 2_147_483_648;
  return semilla / 2_147_483_648;
};
const LOS_QUE_CAMBIAN = [PAPA_3, QUESO, GASEOSA];

/** El del catálogo menos lo que falta enviar de la forma en que hoy se vende. */
function deberiaVerse({ id }: Producto): number {
  const { stock, se_vende_por: forma } = verCatalogo().productos.find((p) => p.id === id)!;
  return sueltas(venta().porEnviar.flatMap((v) => v.lineas))
    .filter((l) => l.producto_id === id && (l.modo === 'unidad') === (forma === 'unidad'))
    .reduce(
      (queda, l) => queda - (l.cantidad ?? l.gramos ?? gramosDeMonto(l.monto!, l.precio!)),
      stock,
    );
}

it.each([1, 2, 3, 4, 5, 6])('una mañana con otro celular cambiando todo, número %i', async (semilla) => {
  const sale = azar(semilla * 7907);
  const uno = <T,>(de: readonly T[]) => de[Math.floor(sale() * de.length)]!;
  await abrirPantalla();
  let clave = 0;
  for (let paso = 0; paso < 22; paso += 1) {
    const que = sale();
    const de = seVe(uno(LOS_QUE_CAMBIAN))!;
    if (que < 0.5) {
      const v = laVenta();
      for (let i = 0; i < 1 + Math.floor(sale() * 3); i += 1) {
        const otro = seVe(uno(LOS_QUE_CAMBIAN))!;
        clave += 1;
        if (otro.se_vende_por === 'unidad') v.agregar(otro);
        else if (sale() < 0.5) v.guardarPesada(`c${clave}`, otro, pesa(20 + Math.floor(sale() * 900)));
        else v.guardarPesada(`c${clave}`, otro, por(10 + Math.floor(sale() * 900)));
      }
      v.guardarOtroMonto(`o${clave}`, centimos(305));
      await correr();
      await confirmada(v, YAPE);
    } else if (que < 0.65) servidor.cortado = !servidor.cortado;
    else if (que < 0.75) servidor.responder('vender', 'se_pierde');
    else if (que < 0.85) {
      servidor.otroCelular({ id: de.id, se_vende_por: uno(['kilo', 'unidad'] as const) });
    } else if (que < 0.92) servidor.otroCelular({ id: de.id, precio: 50 + Math.floor(sale() * 900) });
    else servidor.otroCelularRecibe(de.id, { cantidad: 1000 });
    await avanzar(Math.floor(sale() * 40_000));
    for (const p of LOS_QUE_CAMBIAN) {
      expect([paso, p.nombre, seVe(p)?.stock]).toEqual([paso, p.nombre, deberiaVerse(p)]);
    }
  }
  servidor.cortado = false;
  await avanzar(95_000);
  expect(venta()).toMatchObject({ porEnviar: [], noAceptadas: [] });
  for (const p of LOS_QUE_CAMBIAN) {
    expect([p.nombre, seVe(p)?.stock]).toEqual([p.nombre, servidor.producto(p.id).stock]);
  }
  for (const { marcas } of servidor.ventas()) expect(marcas).not.toContain('total_distinto');
});

it('30 pesadas en 10 ventas sin señal, a medio enviar: el stock no salta en ninguna respuesta', async () => {
  await abrirPantalla();
  servidor.cortado = true;
  let va = 3000;
  for (let v = 0; v < 10; v += 1) {
    await llevar(
      laVenta(),
      [`a${v}`, PAPA_3, pesa(33)],
      [`b${v}`, PAPA_3, por(5)],
      [`c${v}`, PAPA_3, por(17)],
    );
    await confirmada(laVenta(), YAPE);
    // 5 céntimos son 14.3 g y 17 son 48.6 g: 14 y 49.
    va -= 33 + 14 + 49;
    expect(seVe(PAPA_3)?.stock).toBe(va);
  }
  const antes = stocksPintados(PAPA_3).length;
  servidor.cortado = false;
  servidor.responder('vender', 'normal', 'normal', 'se_pierde', 'normal');
  await terminar(laVenta().enviarPendientes());
  await avanzar(65_000);
  expect(servidor.ventas()).toHaveLength(10);
  expect(servidor.producto(PAPA_3.id).stock).toBe(va);
  expect(stocksPintados(PAPA_3).slice(antes)).toEqual([]);
});

it('de kilo a unidad y de vuelta con las pesadas en la cola: se ve lo que quedará al llegar', async () => {
  await abrirPantalla();
  servidor.cortado = true;
  await llevar(laVenta(), ['a', PAPA_3, pesa(677)], ['b', PAPA_3, por(200)]);
  await confirmada(laVenta(), YAPE);
  servidor.otroCelular({ id: PAPA_3.id, se_vende_por: 'unidad' });
  servidor.otroCelular({ id: PAPA_3.id, se_vende_por: 'kilo' });
  servidor.otroCelularCuenta(PAPA_3.id, 5000);
  servidor.responder('vender', 'sin_conexion', 'sin_conexion');
  servidor.cortado = false;
  await avanzar(31_000);
  const visto = seVe(PAPA_3)?.stock;
  await avanzar(65_000);
  expect(servidor.ventas()).toMatchObject([{ marcas: [] }]);
  expect([visto, seVe(PAPA_3)?.stock, servidor.producto(PAPA_3.id).stock]).toEqual([
    5000 - 677 - 571,
    5000 - 677 - 571,
    5000 - 677 - 571,
  ]);
});
