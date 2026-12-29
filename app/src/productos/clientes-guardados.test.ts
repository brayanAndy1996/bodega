// Los clientes en `catalogo.db` (spec 010, CA-8, CA-21, CA-26, CA-27 y CA-33;
// contrato/valores.md, «En el celular»). Se prueba por lo que se ve en memoria, lo que se pide y lo
// que queda en los archivos, byte por byte.
import type { Cliente } from '@mi-bodega/cliente';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';

import {
  almacen,
  avanzar,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
} from '../acceso/tests/apoyo';
import {
  CARMEN,
  CLIENTES,
  JULIO,
  LUCIA,
  muchosClientes,
  rastrosDe,
  unCliente,
} from '../clientes/tests/clientes';
import { falla } from '../tests/expo-sqlite';
import { tablasDe } from '../ventas/tests/archivos';
import { actualizarCatalogo, antesDeCadaBajada, guardarClientes, verCatalogo } from './catalogo';
import {
  abrirComo,
  AJENA,
  cerrarApp,
  correr,
  enMemoria,
  ensuciarArchivo,
  escribirCatalogoAnterior,
  reabrir,
  rutaDelArchivo,
  salirDeLaCuenta,
  SESION,
} from './tests/catalogo';
import { conexionGuardada, escribirConexion, HORA, LUNES } from './tests/conexion';
import { productos } from './tests/datos';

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
  jest.setSystemTime(LUNES);
  servidor = prepararCelular();
  servidor.productos = productos(3);
  servidor.clientes = CLIENTES;
  antesDeCadaBajada(() => Promise.resolve());
});
afterEach(async () => {
  Object.assign(falla, { sinBorrar: false, sinCerrar: false, sinEspacio: false, tras: null });
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado('Carmen')).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** Los que hay en memoria, en un orden fijo. */
const losClientes = () =>
  [...verCatalogo().clientes].sort((a, b) => (a.id < b.id ? -1 : 1));
const pagina = (clientes: Cliente[], hay_mas = false): Respuesta => ({
  status: 200,
  cuerpo: { clientes, hay_mas },
});
const SESION_CERRADA = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);

describe('bajar', () => {
  it('CA-8 · primero los productos y luego los clientes, cada uno desde su `version`', async () => {
    await abrirComo();
    expect(servidor.pedidos.map((p) => p.operacion)).toEqual(['listar_productos', 'listar_clientes']);
    expect([servidor.desdes(), servidor.desdesDeClientes()]).toEqual([[0], [0]]);
    expect(losClientes()).toStrictEqual(CLIENTES);
    expect(verCatalogo()).toMatchObject({
      completo: true, clientesCompletos: true, bajando: false, fallo: null,
    });
    await avanzar(30_000);
    expect([servidor.desdes(), servidor.desdesDeClientes()]).toEqual([[0, 3], [0, 1004]]);
  });

  it('sin ningún cliente la lista igual está completa', async () => {
    servidor.clientes = [];
    await abrirComo();
    expect(verCatalogo()).toMatchObject({ clientes: [], clientesCompletos: true, fallo: null });
  });

  it('CA-8 · con «hay_mas» sigue hasta terminar, sin perder ni repetir', async () => {
    servidor.clientesPorPagina = 2;
    servidor.clientes = muchosClientes(5);
    await abrirComo();
    expect(servidor.desdesDeClientes()).toEqual([0, 1002, 1004]);
    expect(losClientes()).toStrictEqual(muchosClientes(5));
    expect(verCatalogo().clientesCompletos).toBe(true);
  });

  it('CA-19 · 5 000 clientes bajan de 200 en 200 y siguen al abrir sin internet', async () => {
    servidor.clientes = muchosClientes(5000);
    await abrirComo();
    await avanzar(3_000);
    expect(losClientes()).toHaveLength(5000);
    servidor.cortado = true;
    await reabrir();
    expect(losClientes()).toStrictEqual(muchosClientes(5000));
  }, 60_000);

  it('si dice que hay más pero no avanza, no pide sin parar', async () => {
    await abrirComo();
    servidor.responder('listar_clientes', pagina([], true));
    await avanzar(30_000);
    expect(servidor.desdesDeClientes()).toEqual([0, 1004]);
    expect(verCatalogo().bajando).toBe(false);
  });

  it('CA-8 · otro celular le fía: la deuda nueva se ve en 30 segundos', async () => {
    await abrirComo();
    servidor.otroCelularFia(CARMEN.id, 500);
    expect(losClientes()[0]!.deuda).toBe(1250);
    await avanzar(30_000);
    expect(losClientes()[0]).toStrictEqual(servidor.cliente(CARMEN.id));
    expect(losClientes()[0]!.deuda).toBe(1750);
  });

  it('CA-8 · una bajada cortada sigue desde la última página, aun tras cerrar la app', async () => {
    servidor.clientesPorPagina = 2;
    servidor.clientes = muchosClientes(5);
    servidor.responder('listar_clientes', pagina(muchosClientes(2), true), 'sin_conexion');
    await abrirComo();
    expect(losClientes()).toStrictEqual(muchosClientes(2));
    expect(verCatalogo()).toMatchObject({
      completo: true, clientesCompletos: false, bajando: false, fallo: { estado: 'sin_conexion' },
    });
    await reabrir();
    expect(servidor.desdesDeClientes().slice(2)).toEqual([1002, 1004]);
    expect(losClientes()).toStrictEqual(muchosClientes(5));
    expect(verCatalogo()).toMatchObject({ clientesCompletos: true, fallo: null });
  });

  it.each(Array.from({ length: 61 }, (_, i) => i))(
    'CA-28 · si la app muere tras %i operaciones del disco, al volver no falta ninguno',
    async (operaciones) => {
      servidor.clientesPorPagina = 2;
      servidor.clientes = muchosClientes(5);
      falla.tras = operaciones;
      await abrirComo();
      await cerrarApp();
      falla.tras = null;
      await abrirComo();
      expect(losClientes()).toStrictEqual(muchosClientes(5));
      await reabrir();
      expect(losClientes()).toStrictEqual(muchosClientes(5));
      expect(enMemoria()).toStrictEqual(productos(3));
      expect(verCatalogo().clientesCompletos).toBe(true);
    },
  );
});

describe('si falla la de clientes', () => {
  it.each<[string, Respuesta]>([
    ['la red falla', 'sin_conexion'],
    ['un 503', error(503, 'no_disponible', MENSAJE.noDisponible)],
    ['una respuesta rota', { status: 200, cuerpo: { clientes: [{ id: 'x' }], hay_mas: false } }],
  ])('CA-21 · %s: los productos ya se ven, y la fecha de la lista no se anota', async (_, respuesta) => {
    servidor.responder('listar_clientes', respuesta);
    await abrirComo();
    expect(enMemoria()).toStrictEqual(productos(3));
    expect(verCatalogo()).toMatchObject({
      completo: true, clientes: [], clientesCompletos: false, bajando: false,
      fallo: { estado: expect.any(String) as string },
      conexion: { lista: null },
    });
    await avanzar(30_000);
    expect(losClientes()).toStrictEqual(CLIENTES);
    expect(verCatalogo()).toMatchObject({ clientesCompletos: true, fallo: null });
    expect(verCatalogo().conexion!.lista).toBeGreaterThanOrEqual(LUNES + 30_000);
  });

  it('CA-21 · la fecha que se dice sin internet es la de la última vez que bajaron las dos', async () => {
    await abrirComo();
    const lista = verCatalogo().conexion!.lista;
    expect(lista).toBeGreaterThanOrEqual(LUNES);
    servidor.responder('listar_clientes', 'sin_conexion');
    await avanzar(30_000);
    expect(verCatalogo().conexion).toMatchObject({ lista });
    expect(conexionGuardada()).toMatchObject([{ lista }]);
  });

  it('si falla la de productos, la de clientes espera a la próxima', async () => {
    servidor.responder('listar_productos', 'sin_conexion');
    await abrirComo();
    expect(verCatalogo()).toMatchObject({ clientesCompletos: false, conexion: { lista: null } });
    await avanzar(30_000);
    expect(losClientes()).toStrictEqual(CLIENTES);
  });
});

describe('CA-22 · cada página espera al envío de la cola', () => {
  /** Desde ahora ningún envío termina hasta llamar a la función devuelta. */
  function envioLento() {
    let terminar: () => void = () => {};
    const envio = new Promise<void>((listo) => (terminar = listo));
    antesDeCadaBajada(() => envio);
    return () => terminar();
  }

  it('menos la primera lista', async () => {
    envioLento();
    await abrirComo();
    expect(losClientes()).toStrictEqual(CLIENTES);
  });

  it('una deuda nueva no se ve hasta que termina', async () => {
    await abrirComo();
    const terminar = envioLento();
    servidor.otroCelularFia(CARMEN.id, 500);
    await avanzar(30_100);
    expect(losClientes()[0]!.deuda).toBe(1250);
    terminar();
    await correr();
    expect(losClientes()[0]!.deuda).toBe(1750);
  });
});

describe('`guardarClientes`', () => {
  const NUEVO = unCliente(9, { nombre: 'Rosa inventada', version: 2000 });

  it('CA-22 · se ve enseguida y queda guardado, sin mover desde dónde se baja', async () => {
    await abrirComo();
    servidor.cortado = true;
    const guardando = guardarClientes(SESION.token, NUEVO);
    // En el mismo instante: así la deuda que se ve no salta.
    expect(verCatalogo().clientes).toContainEqual(NUEVO);
    await correr();
    await guardando;
    await reabrir();
    expect(losClientes()).toStrictEqual([...CLIENTES, NUEVO]);
    servidor.cortado = false;
    await avanzar(30_000);
    expect(servidor.desdesDeClientes().at(-1)).toBe(1004);
  });

  it('CA-22 · de dos copias vale la de mayor `version`, venga de donde venga', async () => {
    await abrirComo();
    const nueva = { ...CARMEN, deuda: 3450, version: 2001 };
    const vieja = { ...CARMEN, deuda: 2950, version: 2000 };
    await guardarClientes(SESION.token, nueva);
    await guardarClientes(SESION.token, vieja);
    expect(losClientes()[0]).toStrictEqual(nueva);
    servidor.responder('listar_clientes', pagina([vieja]));
    await avanzar(30_000);
    expect(losClientes()[0]).toStrictEqual(nueva);
    servidor.cortado = true;
    await reabrir();
    expect(losClientes()[0]).toStrictEqual(nueva);
  });

  it('CA-27 · con el token de otra sesión, o sin ninguna, no guarda nada', async () => {
    await guardarClientes(SESION.token, NUEVO);
    await abrirComo();
    await guardarClientes(AJENA.token, NUEVO);
    await correr();
    expect(losClientes()).toStrictEqual(CLIENTES);
    expect(rastrosDe('Rosa')).toEqual([]);
  });
});

/** Distinta de cualquier otro número: si aparece en un archivo, es la deuda. */
const DEUDA = 76543210;
const DELATORES = ['Carmen', '987654321', String(DEUDA)];
const DELATORA = { ...CARMEN, deuda: DEUDA };

describe('CA-26 · después de salir, ningún archivo dice quién debe', () => {
  beforeEach(async () => {
    servidor.clientes = [DELATORA, JULIO, LUCIA];
    await abrirComo();
    // Si no quedó guardada, las pruebas de abajo no dirían nada.
    expect(rastrosDe(...DELATORES)).toHaveLength(3);
  });

  it('«Salir»', async () => {
    await salirDeLaCuenta();
    expect(rastrosDe(...DELATORES, 'Julio')).toEqual([]);
    expect(verCatalogo()).toMatchObject({ clientes: [], clientesCompletos: false });
  });

  it.each(['listar_productos', 'listar_clientes'] as const)(
    '`sesion_cerrada` al %s',
    async (operacion) => {
      servidor.responder(operacion, SESION_CERRADA);
      await avanzar(30_100);
      expect(rastrosDe(...DELATORES, 'Julio')).toEqual([]);
      expect(verCatalogo()).toMatchObject({
        clientes: [], clientesCompletos: false, fallo: { codigo: 'sesion_cerrada' },
      });
    },
  );

  it.each<[string, () => Promise<void>]>([
    ['sin cerrar la app', () => abrirComo(AJENA)],
    ['tras cerrarla', () => reabrir(AJENA)],
  ])('entrar con otra bodega, %s: empieza desde 0', async (_, entrar) => {
    servidor.clientes = [LUCIA];
    await entrar();
    expect(rastrosDe(...DELATORES, 'Julio')).toEqual([]);
    expect(verCatalogo().clientes).toStrictEqual([LUCIA]);
    expect(servidor.desdesDeClientes()).toEqual([0, 0]);
  });

  it('si el archivo no se puede borrar, se vacían sus tablas', async () => {
    falla.sinBorrar = true;
    await salirDeLaCuenta();
    expect(existsSync(rutaDelArchivo())).toBe(true);
    expect(rastrosDe(...DELATORES, 'Julio')).toEqual([]);
    falla.sinBorrar = false;
    servidor.clientes = [LUCIA];
    await abrirComo();
    expect(verCatalogo().clientes).toStrictEqual([LUCIA]);
    expect(servidor.desdesDeClientes()).toEqual([0, 0]);
  });

  it.each(['salir', 'sesion_cerrada'] as const)(
    'si el archivo no se deja cerrar al %s, tampoco queda nadie, y luego se puede entrar',
    async (como) => {
      falla.sinCerrar = true;
      if (como === 'salir') await salirDeLaCuenta();
      else {
        servidor.responder('listar_productos', SESION_CERRADA);
        await avanzar(30_100);
      }
      expect(rastrosDe(...DELATORES, 'Julio')).toEqual([]);
      falla.sinCerrar = false;
      servidor.clientes = [LUCIA];
      await abrirComo(AJENA);
      expect(verCatalogo().clientes).toStrictEqual([LUCIA]);
      expect(rastrosDe(...DELATORES, 'Julio')).toEqual([]);
      expect(rastrosDe('Peña')).toHaveLength(1);
    },
  );

  it('abrir la app sin sesión y entrar enseguida: el borrado no se lleva la lista nueva', async () => {
    const { leerSesion } =
      jest.requireActual<typeof import('../acceso/sesion')>('../acceso/sesion');
    await cerrarApp();
    almacen.delete('sesion');
    servidor.clientes = [LUCIA];
    await leerSesion();
    await abrirComo(AJENA);
    expect(verCatalogo().clientes).toStrictEqual([LUCIA]);
    await reabrir(AJENA);
    expect(servidor.desdesDeClientes().at(-1)).toBe(LUCIA.version);
    expect(rastrosDe(...DELATORES, 'Julio')).toEqual([]);
  });

  it('lo que se corrigió o cambió tampoco queda en un rincón del archivo', async () => {
    servidor.otroCelularCorrige(CARMEN.id, { nombre: 'Ana', celular: null });
    await avanzar(30_000);
    expect(losClientes()[0]).toMatchObject({ nombre: 'Ana', celular: null });
    await cerrarApp();
    expect(rastrosDe('Carmen', '987654321')).toEqual([]);
  });
});

describe('CA-26 y CA-27 · lo que llega tarde de otra sesión', () => {
  it.each<[string, () => Promise<void>, Cliente[]]>([
    ['«Salir»', salirDeLaCuenta, []],
    ['entrar con otra bodega', () => abrirComo(AJENA), [LUCIA]],
  ])('la lista que baja mientras se hace %s se descarta', async (_, cambiar, quedan) => {
    const soltar = servidor.retener('listar_clientes');
    await abrirComo();
    servidor.clientes = [LUCIA];
    await cambiar();
    soltar(pagina([DELATORA]));
    await correr();
    expect(verCatalogo().clientes).toStrictEqual(quedan);
    expect(rastrosDe(...DELATORES)).toEqual([]);
  });

  it('salir con los clientes a medio bajar no deja a los que ya habían llegado', async () => {
    servidor.responder('listar_clientes', pagina([DELATORA], true));
    const soltar = servidor.retener('listar_clientes');
    await abrirComo();
    expect(rastrosDe('Carmen')).toHaveLength(1);
    await salirDeLaCuenta();
    soltar(pagina([JULIO]));
    await correr();
    expect(verCatalogo().clientes).toEqual([]);
    expect(rastrosDe(...DELATORES, 'Julio')).toEqual([]);
  });
});

describe('CA-33 · el `catalogo.db` de la app anterior', () => {
  beforeEach(() => {
    escribirCatalogoAnterior(productos(3));
    escribirConexion({ contacto: LUNES - HORA });
  });

  it('los productos no se bajan otra vez, y los clientes bajan solos', async () => {
    await abrirComo();
    expect(enMemoria()).toStrictEqual(productos(3));
    expect([servidor.desdes(), servidor.desdesDeClientes()]).toEqual([[3], [0]]);
    expect(losClientes()).toStrictEqual(CLIENTES);
    expect(verCatalogo()).toMatchObject({ completo: true, clientesCompletos: true, perdido: false });
    expect(tablasDe(rutaDelArchivo())).toEqual({
      estado: ['bodega', 'desde', 'completo'],
      productos: ['id', 'version', 'datos'],
      conexion: ['bodega', 'lista', 'contacto', 'visto'],
      clientes: ['id', 'version', 'datos'],
      estado_clientes: ['bodega', 'desde', 'completo'],
      // 022, «En el celular»: una tabla nueva, con su bodega.
      solo_ver: ['bodega', 'solo_ver'],
    });
  });

  it('sin internet se sigue vendiendo con lo de antes, y no dice que perdió nada', async () => {
    servidor.cortado = true;
    await abrirComo();
    expect(enMemoria()).toStrictEqual(productos(3));
    expect(verCatalogo()).toMatchObject({
      completo: true, clientes: [], clientesCompletos: false, perdido: false,
      conexion: { lista: LUNES - HORA, contacto: LUNES - HORA },
    });
    servidor.cortado = false;
    await avanzar(30_000);
    expect(losClientes()).toStrictEqual(CLIENTES);
  });

  it('con el celular lleno no se pueden crear las tablas: los clientes viven en memoria', async () => {
    falla.sinEspacio = true;
    await abrirComo();
    expect(enMemoria()).toStrictEqual(productos(3));
    expect(losClientes()).toStrictEqual(CLIENTES);
    expect(verCatalogo()).toMatchObject({ clientesCompletos: true, perdido: false });
    expect(rastrosDe('Carmen')).toEqual([]);
    falla.sinEspacio = false;
    await reabrir();
    expect(losClientes()).toStrictEqual(CLIENTES);
    expect(rastrosDe('Carmen')).toHaveLength(1);
  });
});

it('un archivo dañado se rehace, y los clientes bajan otra vez desde 0', async () => {
  await abrirComo();
  await cerrarApp();
  ensuciarArchivo();
  await abrirComo();
  expect(losClientes()).toStrictEqual(CLIENTES);
  expect(servidor.desdesDeClientes()).toEqual([0, 0]);
  await actualizarCatalogo();
  expect(verCatalogo()).toMatchObject({ clientesCompletos: true, perdido: false });
});

it('CA-27 · la app no permite copias en la cuenta de Google', () => {
  const archivo = path.resolve(__dirname, '../../app.json');
  const { expo } = JSON.parse(readFileSync(archivo, 'utf8')) as {
    expo: { android: { allowBackup?: boolean } };
  };
  expect(expo.android.allowBackup).toBe(false);
});
