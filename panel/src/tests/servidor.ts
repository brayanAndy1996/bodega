// Un servidor simulado, escrito desde `valores.md`: guarda lo que le piden, y pierde, demora o
// cambia sus respuestas cuando la prueba lo dice.
import type {
  Activacion,
  BodegaConPagos,
  BodegaDelPanel,
  BuscarBodegas,
  DatosActivacion,
  IngresoDelPanel,
} from '@mi-bodega/cliente/panel';
import { vi } from 'vitest';

import {
  CLAVE,
  CODIGOS,
  FECHAS,
  HOY,
  INGRESO_ANTERIOR,
  MENSAJE,
  TODAS,
  USUARIO,
  VENCE,
} from './datos';

export type Operacion =
  | 'ingresar'
  | 'salir'
  | 'buscar'
  | 'ver'
  | 'activar'
  | 'deshacer'
  | 'crear_codigo'
  | 'liberar'
  | 'salud';

export type Pedido = {
  operacion: Operacion | null;
  metodo: string;
  direccion: string;
  autorizacion: string | null;
  cuerpo: unknown;
};

type Contesta = { status: number; cuerpo?: unknown };
type Codigo = keyof typeof MENSAJE;

/**
 * - `no_llega`: el pedido se pierde a la ida, sin hacer nada.
 * - `se_pierde`: se hace, y la respuesta se pierde.
 * - `cuelga`: se hace, y no contesta nunca.
 */
type Falla = 'no_llega' | 'se_pierde' | 'cuelga' | (() => Response);

type Guardada = {
  bodega: BodegaDelPanel;
  /** De la más nueva a la más vieja, con lo que había antes de cada una. */
  pagos: { pago: Activacion; antes: BodegaDelPanel; datos: string }[];
  /** En `FECHAS`, la primera a la que llega 1 mes. */
  desde: number;
};

export const error = (status: number, codigo: Codigo, otros: object = {}): Contesta => ({
  status,
  cuerpo: { codigo, mensaje: MENSAJE[codigo], ...otros },
});

export const respuesta = ({ status, cuerpo }: Contesta): Response =>
  cuerpo === undefined
    ? new Response(null, { status })
    : new Response(JSON.stringify(cuerpo), {
        status,
        headers: { 'content-type': 'application/json' },
      });

const RUTAS: [string, RegExp, Operacion][] = [
  ['POST', /^\/v1\/panel\/sesiones$/, 'ingresar'],
  ['DELETE', /^\/v1\/panel\/sesiones\/actual$/, 'salir'],
  ['POST', /^\/v1\/panel\/bodegas\/buscar$/, 'buscar'],
  ['GET', /^\/v1\/panel\/bodegas\/([0-9a-f-]{36})$/, 'ver'],
  ['PUT', /^\/v1\/panel\/bodegas\/([0-9a-f-]{36})\/activaciones\/([0-9a-f-]{36})$/, 'activar'],
  ['DELETE', /^\/v1\/panel\/bodegas\/([0-9a-f-]{36})\/activaciones\/([0-9a-f-]{36})$/, 'deshacer'],
  ['POST', /^\/v1\/panel\/bodegas\/([0-9a-f-]{36})\/codigos-de-pin$/, 'crear_codigo'],
  ['PUT', /^\/v1\/panel\/bodegas\/([0-9a-f-]{36})\/liberacion$/, 'liberar'],
  ['GET', /^\/v1\/salud$/, 'salud'],
];

/** El identificador que crea el panel es un UUID de verdad, no solo 36 signos. */
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;

const limpio = (t: string) => t.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

const llavesDeMas = (cuerpo: unknown, permitidas: string[]) =>
  Object.keys(cuerpo as object).filter((llave) => !permitidas.includes(llave));

export function crearServidor(bodegas: readonly BodegaDelPanel[] = TODAS) {
  const guardadas = new Map<string, Guardada>(
    bodegas.map((bodega) => [bodega.id, { bodega, pagos: [], desde: 0 }]),
  );
  const abiertas = new Set<string>();
  const codigosUsados = new Set<string>();
  const fallas = new Map<Operacion, Falla>();
  const retenidas = new Map<Operacion, Promise<void>>();
  let entregados = 0;
  let conConexion = true;

  const servidor = {
    /** Todo lo que llegó a pedirse, también lo que se perdió. */
    pedidos: [] as Pedido[],
    /** Pedidos que el contrato no permite. Al final de cada prueba está vacío. */
    violaciones: [] as string[],
    tokens: [] as string[],
    /** Los códigos de PIN que creó, en orden, también si su respuesta se perdió (021). */
    codigos: [] as string[],
    vence: VENCE,
    porPagina: 50,
    anterior: INGRESO_ANTERIOR as number | null,
    de: (operacion: Operacion) => servidor.pedidos.filter((p) => p.operacion === operacion),
    bodega: (id: string) => guardadas.get(id)!,
    /** Los pagos sin deshacer de una bodega. */
    pagosDe: (id: string) => guardadas.get(id)!.pagos.filter(({ pago }) => !pago.deshecha),
    caer: () => {
      conConexion = false;
    },
    levantar: () => {
      conConexion = true;
    },
    fallar: (operacion: Operacion, falla: Falla) => fallas.set(operacion, falla),
    contestar: (operacion: Operacion, contesta: Contesta) =>
      fallas.set(operacion, () => respuesta(contesta)),
    arreglar: (operacion: Operacion) => fallas.delete(operacion),
    cerrarSesiones: () => abiertas.clear(),
    /** Demora las respuestas de una operación. `yaNo` deja pasar las nuevas, no las de antes. */
    retener: (operacion: Operacion) => {
      let soltar = () => {};
      retenidas.set(operacion, new Promise<void>((listo) => (soltar = listo)));
      const yaNo = () => void retenidas.delete(operacion);
      return {
        yaNo,
        soltar: () => {
          yaNo();
          soltar();
        },
      };
    },
    /** Lo que haría otra pestaña: activar por 1 mes en Básico. */
    activarDesdeOtraPestana: (bodegaId: string, pagoId: string) => {
      const guardada = guardadas.get(bodegaId)!;
      activar(guardada, pagoId, {
        plan: 'basico',
        meses: 1,
        monto: 0,
        ultimo_dia: FECHAS[guardada.desde]!,
      });
    },
    deshacerDesdeOtraPestana: (bodegaId: string) => {
      const guardada = guardadas.get(bodegaId)!;
      deshacer(guardada, guardada.pagos.find(({ pago }) => !pago.deshecha)!.pago.id);
    },
    liberarDesdeOtraPestana: (bodegaId: string) => void liberar(guardadas.get(bodegaId)!),
    instalar: () => vi.stubGlobal('fetch', vi.fn(contestar)),
  };

  function conPagos({ bodega, pagos, desde }: Guardada): BodegaConPagos {
    const ultimo = pagos.find(({ pago }) => !pago.deshecha);
    return {
      bodega,
      si_activas: FECHAS.slice(desde, desde + 12),
      activaciones: pagos.map(({ pago }) => pago),
      deshacer: ultimo
        ? {
            activacion_id: ultimo.pago.id,
            plan: ultimo.antes.plan,
            estado: ultimo.antes.estado,
            ultimo_dia: ultimo.antes.ultimo_dia,
          }
        : null,
    };
  }

  function activar(guardada: Guardada, id: string, datos: DatosActivacion): Contesta {
    const escrito = JSON.stringify([datos.plan, datos.meses, datos.monto, datos.ultimo_dia]);
    const mismo = guardada.pagos.find(({ pago }) => pago.id === id);
    if (mismo) {
      return mismo.datos === escrito
        ? { status: 200, cuerpo: conPagos(guardada) }
        : error(409, 'activacion_ya_guardada');
    }
    if (!guardada.bodega.celular) return error(409, 'bodega_sin_dueno');
    const hasta = FECHAS[guardada.desde + datos.meses - 1];
    if (hasta !== datos.ultimo_dia) return error(409, 'bodega_cambiada');
    guardada.pagos.unshift({
      pago: { ...datos, id, dia: HOY, administrador: USUARIO, deshecha: false },
      antes: guardada.bodega,
      datos: escrito,
    });
    guardada.bodega = {
      ...guardada.bodega,
      plan: datos.plan,
      estado: 'activa',
      ultimo_dia: hasta,
    };
    guardada.desde += datos.meses;
    return { status: 200, cuerpo: conPagos(guardada) };
  }

  function deshacer(guardada: Guardada, id: string): Contesta {
    const cual = guardada.pagos.find(({ pago }) => pago.id === id);
    if (!cual) return error(404, 'activacion_no_existe');
    if (!cual.pago.deshecha) {
      if (cual !== guardada.pagos.find(({ pago }) => !pago.deshecha)) {
        return error(409, 'bodega_cambiada');
      }
      cual.pago = { ...cual.pago, deshecha: true };
      guardada.bodega = cual.antes;
      guardada.desde -= cual.pago.meses;
    }
    return { status: 200, cuerpo: conPagos(guardada) };
  }

  function crearCodigo({ bodega }: Guardada): Contesta {
    if (!bodega.celular) return error(409, 'bodega_sin_dueno');
    const codigo = CODIGOS[servidor.codigos.length];
    if (!codigo) return error(429, 'demasiados_codigos', { espera_segundos: 3600 });
    servidor.codigos.push(codigo);
    return { status: 201, cuerpo: { codigo, vence: servidor.vence } };
  }

  /** Repetirlo no cambia nada. */
  function liberar(guardada: Guardada): Contesta {
    // También con uno deshecho.
    if (guardada.pagos.length > 0) return error(409, 'bodega_activada');
    guardada.bodega = { ...guardada.bodega, celular: null };
    return { status: 200, cuerpo: conPagos(guardada) };
  }

  function buscar(cuerpo: BuscarBodegas): Contesta {
    const texto = cuerpo.texto?.trim() ?? '';
    if ([...texto].length > 40) return error(400, 'pedido_invalido');
    const cifras = texto.replace(/[^0-9]/g, '');
    const esCelular = cifras.length >= 3 && !/\p{L}/u.test(texto);
    const halladas = [...guardadas.values()]
      .map(({ bodega }) => bodega)
      .filter(({ estado, ultimo_dia }) => {
        if (cuerpo.filtro === 'todas') return true;
        if (cuerpo.filtro === 'solo_ver') return estado === 'solo_ver';
        return estado === 'gracia' || (estado !== 'solo_ver' && ultimo_dia <= '2027-01-04');
      })
      .filter(({ nombre, celular }) =>
        esCelular ? celular?.includes(cifras) : limpio(nombre).includes(limpio(texto)),
      );
    const desde = cuerpo.siguiente ? Number(cuerpo.siguiente.split('.')[0]) : 0;
    const hasta = desde + servidor.porPagina;
    return {
      status: 200,
      cuerpo: {
        hoy: HOY,
        bodegas: halladas.slice(desde, hasta),
        siguiente: hasta < halladas.length ? `${hasta}.${halladas[hasta - 1]!.id}` : null,
      },
    };
  }

  function ingresar(cuerpo: IngresoDelPanel): Contesta {
    const codigo = cuerpo.codigo.replace(/\s/g, '');
    const junto = (t: string) => t.replace(/[-\s]/g, '').toLowerCase();
    if (!/^[0-9]{6}$/.test(codigo)) return error(400, 'pedido_invalido');
    if (
      cuerpo.usuario.trim().toLowerCase() !== USUARIO ||
      junto(cuerpo.clave) !== junto(CLAVE) ||
      codigo === '000000' ||
      codigosUsados.has(codigo)
    ) {
      return error(401, 'credenciales_invalidas');
    }
    codigosUsados.add(codigo);
    entregados += 1;
    const token = `${entregados}f`.repeat(32).slice(0, 64);
    abiertas.add(token);
    servidor.tokens.push(token);
    return { status: 201, cuerpo: { token, usuario: USUARIO, anterior: servidor.anterior } };
  }

  function atender(pedido: Pedido, partes: string[]): Contesta {
    const { operacion, autorizacion, cuerpo } = pedido;
    if (operacion === 'salud') return { status: 200, cuerpo: { base: 'responde', version: '0.1.0' } };
    if (operacion === 'ingresar') {
      const deMas = llavesDeMas(cuerpo, ['usuario', 'clave', 'codigo']);
      if (deMas.length) servidor.violaciones.push(`ingresar envía de más: ${deMas.join()}`);
      if (autorizacion) servidor.violaciones.push('ingresar envía un token');
      return ingresar(cuerpo as IngresoDelPanel);
    }
    const token = autorizacion?.replace(/^Bearer /, '') ?? '';
    if (!servidor.tokens.includes(token)) servidor.violaciones.push(`${operacion} sin su token`);
    if (!abiertas.has(token)) return error(401, 'sesion_cerrada');
    if (operacion === 'salir') {
      abiertas.delete(token);
      return { status: 204 };
    }
    if (operacion === 'buscar') {
      const deMas = llavesDeMas(cuerpo, ['filtro', 'siguiente', 'texto']);
      if (deMas.length) servidor.violaciones.push(`buscar envía de más: ${deMas.join()}`);
      return buscar(cuerpo as BuscarBodegas);
    }
    const guardada = guardadas.get(partes[0]!);
    if (!guardada) return error(404, 'bodega_no_existe');
    if (operacion === 'ver') return { status: 200, cuerpo: conPagos(guardada) };
    if (operacion === 'deshacer') return deshacer(guardada, partes[1]!);
    if (operacion === 'crear_codigo' || operacion === 'liberar') {
      if (cuerpo !== null) servidor.violaciones.push(`${operacion} lleva un cuerpo`);
      return operacion === 'liberar' ? liberar(guardada) : crearCodigo(guardada);
    }
    const datos = cuerpo as DatosActivacion;
    const deMas = llavesDeMas(datos, ['plan', 'meses', 'monto', 'ultimo_dia']);
    if (deMas.length) servidor.violaciones.push(`activar envía de más: ${deMas.join()}`);
    if (!UUID.test(partes[1]!)) servidor.violaciones.push('activacion_id no es un UUID');
    if (!Number.isSafeInteger(datos.monto)) servidor.violaciones.push('el monto no es un entero');
    if (!(datos.meses >= 1 && datos.meses <= 12)) return error(422, 'meses_invalidos');
    if (datos.monto < 0 || datos.monto > 9_999_999) return error(422, 'monto_invalido');
    return activar(guardada, partes[1]!, datos);
  }

  async function contestar(entrada: RequestInfo | URL, opciones?: RequestInit): Promise<Response> {
    const pedido = new Request(entrada, opciones);
    const { pathname } = new URL(pedido.url);
    const corte = pedido.signal;
    const texto = await pedido.text();
    const ruta = RUTAS.find(([metodo, forma]) => metodo === pedido.method && forma.test(pathname));
    const operacion = ruta?.[2] ?? null;
    const anotado: Pedido = {
      operacion,
      metodo: pedido.method,
      direccion: pedido.url,
      autorizacion: pedido.headers.get('authorization'),
      cuerpo: texto ? (JSON.parse(texto) as unknown) : null,
    };
    servidor.pedidos.push(anotado);
    if (!operacion) {
      servidor.violaciones.push(`${pedido.method} ${pathname} no está en el contrato`);
      return respuesta({ status: 404 });
    }
    const falla = fallas.get(operacion);
    if (!conConexion || falla === 'no_llega') throw new TypeError('Failed to fetch');
    if (typeof falla === 'function') return falla();

    const contesta = atender(anotado, ruta![1].exec(pathname)!.slice(1));
    const cortado = new Promise<never>((_, romper) => {
      const cortar = () => romper(new DOMException('Cortado', 'AbortError'));
      if (corte.aborted) cortar();
      corte.addEventListener('abort', cortar);
    });
    // Lo cortado que nadie espera no es un error de la prueba.
    cortado.catch(() => {});
    if (falla === 'se_pierde') throw new TypeError('Failed to fetch');
    if (falla === 'cuelga') return cortado;
    const espera = retenidas.get(operacion);
    if (espera) await Promise.race([espera, cortado]);
    return respuesta(contesta);
  }

  return servidor;
}

export type Servidor = ReturnType<typeof crearServidor>;
