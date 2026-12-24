// Ataque a fiar desde el celular (spec 010, CA-22, CA-26 y CA-28): una tarde al azar con dos
// celulares y mala señal, y salir en el peor momento, con el disco lento o la app muriendo.
import type { Cliente } from '@mi-bodega/cliente';

import {
  almacen,
  avanzar,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
} from '../acceso/tests/apoyo';
import {
  CARMEN,
  CLIENTES,
  deudaVista,
  guardado,
  JULIO,
  LUCIA,
  rastrosDe,
  unCliente,
} from '../clientes/tests/clientes';
import { AJENA, correr } from '../productos/tests/catalogo';
import { disco, falla } from '../tests/expo-sqlite';
import { AHORA } from './tests/hechas';
import { encenderEntera, encenderSola, type Proceso, reencenderEntera } from './tests/proceso';
import { confirmada, fiadoA, irA, llevar, terminar, TIENDA_POR_KILO } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(() => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = CLIENTES;
});
afterEach(async () => {
  Object.assign(falla, { sinEspacio: false, sinBorrar: false, tras: null });
  disco.espera = null;
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado('Carmen')).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** Siempre los mismos números para la misma semilla. */
function azar(semilla: number) {
  let s = semilla;
  return (hasta: number) => {
    s = (Math.imul(s, 1_103_515_245) + 12_345) >>> 0;
    return Math.floor((s / 4_294_967_296) * hasta);
  };
}

describe('CA-22 · una tarde de fiados al azar', () => {
  it.each(Array.from({ length: 12 }, (_, i) => i + 1))('semilla %i', async (semilla) => {
    const al = azar(semilla * 7919);
    const personas = [CARMEN, JULIO, LUCIA];
    app = await encenderEntera();
    /** Lo fiado en este celular; lo que fíe el otro ya está en el servidor. */
    const mias = new Map<string, { de: string; total: number }>();
    const mal: string[] = [];
    /** La verdad: lo que hay en el servidor más lo de este celular que todavía no le llegó. */
    const verdad = ({ id }: Cliente) => {
      const llegaron = new Set(servidor.ventas().map((v) => v.id));
      return [...mias]
        .filter(([venta, { de }]) => de === id && !llegaron.has(venta))
        .reduce((suma, [, { total }]) => suma + total, servidor.cliente(id).deuda);
    };
    const mirar = () =>
      void Promise.resolve().then(() => {
        for (const p of personas) {
          const vista = deudaVista(app, p);
          if (vista !== undefined && vista > verdad(p)) {
            mal.push(`${p.nombre}: se ve ${vista} y son ${verdad(p)}`);
          }
        }
      });
    const seguir = () => {
      app.catalogo.suscribirCatalogo(mirar);
      app.ventas.suscribirVentas(mirar);
    };
    seguir();
    const pendientes: (() => void)[] = [];
    for (let paso = 0; paso < 45; paso += 1) {
      const persona = personas[al(3)]!;
      const antes = personas.map((p) => deudaVista(app, p)!);
      const que = al(10);
      if (que < 4) {
        const total = 1 + al(900);
        await llevar(app.ventas, [`o${paso}`, total]);
        // Se cuenta desde antes: la suscripción mira en el mismo instante.
        const pago = fiadoA(persona);
        const reserva = `r${paso}`;
        mias.set(reserva, { de: persona.id, total });
        const id = await confirmada(app.ventas, pago);
        mias.delete(reserva);
        mias.set(id, { de: persona.id, total });
      } else if (que < 6) servidor.otroCelularFia(persona.id, 1 + al(900));
      else if (que === 6) servidor.cortado = !servidor.cortado;
      else if (que === 7) {
        const cual = (['vender', 'listar_clientes', 'listar_productos'] as const)[al(3)]!;
        const soltar = servidor.retener(cual);
        pendientes.push(() => soltar('normal'));
      } else if (que === 8) pendientes.shift()?.();
      else if (al(4) === 0) {
        for (const soltar of pendientes.splice(0)) soltar();
        app = await reencenderEntera(app);
        seguir();
      }
      await avanzar([50, 4_000, 31_000][al(3)]!);
      // Aquí nadie paga: ninguna deuda baja jamás.
      personas.forEach((p, i) => {
        const ahora = deudaVista(app, p)!;
        if (ahora < antes[i]!) mal.push(`paso ${paso}: ${p.nombre} bajó de ${antes[i]} a ${ahora}`);
      });
    }
    servidor.cortado = false;
    for (const soltar of pendientes.splice(0)) soltar();
    await avanzar(95_000);
    expect(mal).toEqual([]);
    expect(app.ventas.verVentas()).toMatchObject({ porEnviar: [], noAceptadas: [] });
    for (const p of personas) {
      const suyos = servidor.cuentas(p.id).map((m) => m.cambio);
      const enElLibro = suyos.reduce((a, b) => a + b, p.deuda);
      expect([guardado(app, p)!.deuda, deudaVista(app, p)]).toEqual([enElLibro, enElLibro]);
    }
    for (const [id, { de, total }] of mias) {
      expect(servidor.cuentas().filter((m) => m.venta_id === id)).toMatchObject([
        { cliente_id: de, cambio: total },
      ]);
    }
  });
});

describe('a quién se le fía', () => {
  it('dos toques, uno por persona, mientras se guarda: se le fía solo a la primera', async () => {
    app = await encenderEntera();
    await llevar(app.ventas, ['o', 1700]);
    const dos = [CARMEN, LUCIA].map((p) => app.ventas.confirmar(fiadoA(p)));
    const [una, otra] = await terminar(Promise.all(dos));
    expect(otra).toEqual(una);
    expect(servidor.cuentas()).toMatchObject([{ cliente_id: CARMEN.id, cambio: 1700 }]);
    expect([deudaVista(app, CARMEN), deudaVista(app, LUCIA)]).toEqual([2950, 820]);
  });

  it.each(Array.from({ length: 10 }, (_, i) => i))(
    'el disco falla tras %i operaciones al fiarle a Carmen, y se elige a Lucía: queda en una sola cuenta',
    async (operaciones) => {
      app = await encenderEntera();
      await llevar(app.ventas, ['o', 1700]);
      falla.tras = operaciones;
      const primera = await terminar(app.ventas.confirmar(fiadoA(CARMEN)));
      falla.tras = null;
      const deQuien = primera === 'fallo' ? LUCIA : CARMEN;
      // Si ni deshacer se pudo, el toque siguiente también falla y el otro ya no.
      for (let toque = 0; app.ventas.verVentas().lineas.length > 0 && toque < 3; toque += 1) {
        await terminar(app.ventas.confirmar(fiadoA(LUCIA)));
      }
      app = await reencenderEntera(app);
      await avanzar(31_000);
      expect(servidor.cuentas()).toMatchObject([{ cliente_id: deQuien.id, cambio: 1700 }]);
      expect(app.ventas.verVentas()).toMatchObject({ lineas: [], porEnviar: [], noAceptadas: [] });
    },
  );
});

const DELATORES = ['Carmen', '987654321', '76543210', 'Julio', 'Rosa'];

describe('CA-26 · irse en el peor momento', () => {
  /** El disco se queda quieto hasta llamar a la función devuelta. */
  function discoLento() {
    let seguir: () => void = () => {};
    disco.espera = new Promise((listo) => (seguir = listo));
    return () => {
      disco.espera = null;
      seguir();
    };
  }
  const ROSA = unCliente(9, { nombre: 'Rosa inventada', celular: '900111222', version: 9000 });

  const IRSE: [string, () => void, Cliente[]][] = [
    [
      '«Salir»',
      () => {
        almacen.delete('sesion');
        void app.catalogo.borrarCatalogo();
        void app.ventas.olvidarVentaActual();
        app.ventas.cerrarVentas();
      },
      [],
    ],
    [
      'entrar con otra bodega',
      () => {
        almacen.set('sesion', JSON.stringify(AJENA));
        servidor.clientes = [LUCIA];
        void app.catalogo.abrirCatalogo(AJENA, app.ventas.abrirVentas(AJENA));
      },
      [LUCIA],
    ],
  ];

  it.each(IRSE)('con el disco lento y clientes a medio escribir, %s: no queda nadie', async (_, irse, quedan) => {
    servidor.clientes = [{ ...CARMEN, deuda: 76543210 }, JULIO];
    app = await encenderEntera();
    const { token } = JSON.parse(almacen.get('sesion')!) as { token: string };
    const soltarLista = servidor.retener('listar_clientes');
    await avanzar(30_000);
    const seguir = discoLento();
    // Tres escrituras en fila: una respuesta, la bajada y otra respuesta.
    void app.catalogo.guardarClientes(token, ROSA);
    soltarLista({
      status: 200,
      cuerpo: { clientes: [{ ...JULIO, nombre: 'Don Julio del 5', version: 9001 }], hay_mas: true },
    });
    await correr();
    void app.catalogo.guardarClientes(token, { ...ROSA, version: 9002 });
    irse();
    await correr();
    // Y una más, con el token viejo, cuando ya se fue.
    void app.catalogo.guardarClientes(token, { ...ROSA, version: 9003 });
    seguir();
    await avanzar(31_000);
    expect(app.catalogo.verCatalogo().clientes).toEqual(quedan);
    expect(rastrosDe(...DELATORES)).toEqual([]);
  });

  it('la bajada de clientes recibe `sesion_cerrada` con otra respuesta esperando el disco: no queda nadie', async () => {
    servidor.clientes = [{ ...CARMEN, deuda: 76543210 }, JULIO];
    app = await encenderEntera();
    const { token } = JSON.parse(almacen.get('sesion')!) as { token: string };
    servidor.responder('listar_clientes', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    const seguir = discoLento();
    void app.catalogo.guardarClientes(token, ROSA);
    await avanzar(31_000);
    seguir();
    void app.catalogo.guardarClientes(token, { ...ROSA, version: 9003 });
    await avanzar(31_000);
    expect(app.catalogo.verCatalogo().clientes).toEqual([]);
    expect(rastrosDe(...DELATORES)).toEqual([]);
  });

  it.each(Array.from({ length: 12 }, (_, i) => i))(
    'la app muere tras %i operaciones de la salida: al abrirla sin sesión y entrar otra bodega, no queda nadie',
    async (operaciones) => {
      servidor.clientes = [{ ...CARMEN, deuda: 76543210 }, JULIO];
      app = await encenderEntera();
      almacen.delete('sesion');
      falla.tras = operaciones;
      void app.catalogo.borrarCatalogo();
      await correr();
      app.matar();
      falla.tras = null;
      app = encenderSola();
      servidor.clientes = [LUCIA];
      almacen.set('sesion', JSON.stringify(AJENA));
      void app.catalogo.abrirCatalogo(AJENA, app.ventas.abrirVentas(AJENA));
      await correr();
      expect(app.catalogo.verCatalogo().clientes).toEqual([LUCIA]);
      expect(rastrosDe(...DELATORES)).toEqual([]);
    },
  );
});
