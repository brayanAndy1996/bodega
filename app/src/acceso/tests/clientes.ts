// Lo que el servidor simulado de `apoyo.ts` sabe de clientes, de fiar y de pagar (spec 010,
// contrato/valores.md: «Crear un cliente», «Corregirlo», «Vender fiado» y «Leer»; spec 011: «Pagar»,
// «Anular un pago», «Qué redondeo se quita» y «La cuenta»). No es una prueba y no importa nada de la
// app: limpia nombres y celulares, redondea y suma deudas por su cuenta. Que lo haga bien lo
// comprueban `clientes/servidor-simulado.test.ts` y `clientes/servidor-paga.test.ts`.
//
// La `deuda` de un cliente puesto a mano en `servidor.clientes` es la que diga, aunque su cuenta
// salga vacía: cuenta como si la hubiera tenido desde antes de su primer movimiento.
// `servidor.otroCelularFia`, `servidor.otroCelularPaga` y lo que llega sí dejan su movimiento.
import type {
  Cliente,
  CuentaCliente,
  DatosCliente,
  DatosClienteDueno,
  DatosPago,
  ListaClientes,
  MedioDeCobro,
  MovimientoDeCuenta,
  PagoGuardado,
} from '@mi-bodega/cliente';

import type { Respuesta } from './apoyo';

/** valores.md, «Errores nuevos». */
export const MENSAJE_CLIENTE = {
  nombreDeClienteInvalido:
    'Escribe el nombre del cliente con letras o números, 40 como máximo.',
  clienteNoExiste: 'Ese cliente no está en tu bodega.',
  clienteYaGuardado:
    'Este cliente ya se había guardado con otros datos. Quedaron los primeros.',
  clienteCambiado:
    'Este cliente cambió mientras lo escribías. Si guardas otra vez, queda lo que escribiste.',
  // 011
  pagoInvalido:
    'Escribe cuánto te pagó. En efectivo, sin céntimos sueltos: S/ 8.50, no S/ 8.57.',
  pagoMayorQueLaDeuda:
    'Ahora debe menos que eso. Mira cuánto debe y anota el pago otra vez.',
  pagoYaGuardado:
    'El pago que tocaste antes sí se anotó. Revisa la cuenta antes de anotar otro.',
  pagoNoExiste: 'Ese pago no está en tu bodega.',
};

const CELULAR_INVALIDO = 'Escribe un celular de 9 números que empiece en 9.';

/** Marcas que no se ven: las de «Crear un cliente» y las que se cuelan al pegar. */
const INVISIBLES = /\p{Cf}/gu;
/** Los controles menos el tabulador y el salto de línea. */
const CONTROLES = /[^\P{Cc}\t\n\r]/u;

/** Como queda guardado; `null`: 422. */
export function limpiarNombre(escrito: string): string | null {
  if (CONTROLES.test(escrito)) return null;
  const nombre = escrito.replace(INVISIBLES, '').trim().replace(/\s+/g, ' ');
  return [...nombre].length <= 40 && /[\p{L}\p{N}]/u.test(nombre) ? nombre : null;
}

/** Las 9 cifras; `null`: 422. */
export function limpiarCelular(escrito: string): string | null {
  const limpio = escrito.replace(/[\s\p{Cf}\p{Pd}.()]/gu, '');
  const cifras = limpio.replace(limpio.length === 11 ? /^51/ : /^\+51/, '');
  return /^9\d{8}$/.test(cifras) ? cifras : null;
}

/** Una fila del libro de la cuenta, como en la base: también los redondeos y lo devuelto (011). */
export type FilaDeCuenta = {
  id: string;
  cliente_id: string;
  tipo: 'fiado' | 'pago' | 'redondeo' | 'anulacion';
  hora: number;
  /** Lo que le hizo a la deuda. */
  cambio: number;
  /** La que tomó el cliente con ella: un pago y su redondeo, la misma. */
  version: number;
  /** Cuándo la anotó el servidor. */
  en: number;
  /** Solo en un `fiado`. */
  venta_id: string | null;
  /** Solo en un `pago`. */
  medio: MedioDeCobro | null;
  /** Solo en un `redondeo`. */
  de_pago: string | null;
  /** Solo en una `anulacion`: la fila que devuelve. */
  anula: string | null;
};
const SOLO_EN_LO_SUYO = { venta_id: null, medio: null, de_pago: null, anula: null };

const MEDIOS: unknown[] = ['efectivo', 'yape_plin', 'tarjeta'];

type Almacen = {
  lista: () => Cliente[];
  /** Entra o reemplaza al que tiene su `id`, con la `version` siguiente de la bodega. */
  poner: (cliente: Omit<Cliente, 'version'>) => Cliente;
  porPagina: () => { clientes: number; movimientos: number };
  /** El identificador del movimiento: lo pone el servidor. */
  nuevoId: () => string;
};

const fallo = (status: number, codigo: string, mensaje: string): Respuesta => ({
  status,
  cuerpo: { codigo, mensaje },
});
const choque = (codigo: string, mensaje: string, cliente: Cliente): Respuesta => ({
  status: 409,
  cuerpo: { codigo, mensaje, cliente },
});

const suma = (filas: FilaDeCuenta[]) => filas.reduce((total, { cambio }) => total + cambio, 0);

export function libroDeClientes({ lista, poner, porPagina, nuevoId }: Almacen) {
  const libro: FilaDeCuenta[] = [];
  const buscar = (id: string) => lista().find((c) => c.id === id);
  const noExiste = () => fallo(404, 'cliente_no_existe', MENSAJE_CLIENTE.clienteNoExiste);

  /** Lo escrito ya limpio, o el 422: primero el nombre. */
  function leer(datos: DatosCliente): { nombre: string; celular: string | null } | Respuesta {
    const nombre = limpiarNombre(datos.nombre);
    if (nombre === null) {
      return fallo(422, 'nombre_de_cliente_invalido', MENSAJE_CLIENTE.nombreDeClienteInvalido);
    }
    const celular = datos.celular == null ? null : limpiarCelular(datos.celular);
    if (datos.celular != null && celular === null) {
      return fallo(422, 'celular_invalido', CELULAR_INVALIDO);
    }
    return { nombre, celular };
  }

  type Escrito = { nombre: string; celular: string | null };
  const estaAsi = (cliente: Cliente, { nombre, celular }: Escrito) =>
    cliente.nombre === nombre && (cliente.celular ?? null) === celular;

  const devuelta = (id: string) => libro.find((m) => m.anula === id);

  /** Un fiado o un pago, como los entrega el servidor. */
  function comoSale({ id, tipo, hora, cambio, venta_id, medio }: FilaDeCuenta): MovimientoDeCuenta {
    const redondeo = libro.find((m) => m.de_pago === id && !devuelta(m.id));
    return {
      id,
      tipo: tipo as MovimientoDeCuenta['tipo'],
      hora,
      cambio,
      venta_id,
      medio,
      redondeo: redondeo ? -redondeo.cambio : 0,
      anulado: devuelta(id)?.en ?? null,
    };
  }

  /**
   * Devuelve ese fiado o ese pago (011, «Qué redondeo se quita»): con él, su redondeo y el del pago
   * que dejó la cuenta en cero después. Y lo perdonado nunca pasa de lo fiado: si pasa, se quitan
   * redondeos desde el último. Lo que ya debía antes de su primer movimiento cuenta como fiado.
   */
  function devolver(fila: FilaDeCuenta): Cliente {
    const actual = buscar(fila.cliente_id)!;
    const suyas = libro.filter((m) => m.cliente_id === fila.cliente_id);
    const valen = suyas.filter((m) => m.tipo !== 'anulacion' && !devuelta(m.id));
    const deAntes = actual.deuda - suma(suyas);
    const quedaEn = (version: number) =>
      deAntes + suma(valen.filter((m) => m.version <= version));
    const cierre = valen
      .map((m) => m.version)
      .filter((version) => version >= fila.version)
      .sort((a, b) => a - b)
      .find((version) => quedaEn(version) <= 0);
    const suyo = (m: FilaDeCuenta) =>
      m.id === fila.id ||
      m.de_pago === fila.id ||
      (m.tipo === 'redondeo' && m.version === cierre);
    const vuelven = valen.filter(suyo);
    const quedan = valen.filter((m) => !suyo(m));
    const fiado = Math.max(0, deAntes) + suma(quedan.filter((m) => m.tipo === 'fiado'));
    const redondeos = quedan
      .filter((m) => m.tipo === 'redondeo')
      .sort((a, b) => a.version - b.version);
    while (0 - suma(redondeos) > fiado) vuelven.push(redondeos.pop()!);
    const quedo = poner({ ...actual, deuda: actual.deuda - suma(vuelven) });
    for (const m of vuelven) {
      libro.push({
        ...SOLO_EN_LO_SUYO,
        id: nuevoId(),
        cliente_id: m.cliente_id,
        tipo: 'anulacion',
        // La de lo que anula: así la última vez no sube por corregir un error.
        hora: m.hora,
        cambio: 0 - m.cambio,
        version: quedo.version,
        en: Date.now(),
        anula: m.id,
      });
    }
    return quedo;
  }

  const conElPago = (status: number, fila: FilaDeCuenta): Respuesta => {
    const cuerpo: PagoGuardado = { pago: comoSale(fila), cliente: buscar(fila.cliente_id)! };
    return { status, cuerpo };
  };
  const noSeEntiende = () =>
    fallo(
      400,
      'pedido_invalido',
      'La app envió algo que el servidor no entiende. Actualiza la app.',
    );

  return {
    buscar,
    noExiste,
    movimientos: (id?: string) => libro.filter((m) => id === undefined || m.cliente_id === id),

    crear(id: string, datos: DatosCliente): Respuesta {
      const escrito = leer(datos);
      if (typeof escrito !== 'object' || 'status' in escrito) return escrito;
      const actual = buscar(id);
      if (actual) {
        return estaAsi(actual, escrito)
          ? { status: 200, cuerpo: actual }
          : choque('cliente_ya_guardado', MENSAJE_CLIENTE.clienteYaGuardado, actual);
      }
      return {
        status: 201,
        cuerpo: poner({ id, ...escrito, deuda: 0, ultima_vez: null, edicion: 1 }),
      };
    },

    corregir(id: string, datos: DatosClienteDueno): Respuesta {
      const escrito = leer(datos);
      if (typeof escrito !== 'object' || 'status' in escrito) return escrito;
      const actual = buscar(id);
      if (!actual) return noExiste();
      if (estaAsi(actual, escrito)) return { status: 200, cuerpo: actual };
      if (datos.edicion !== actual.edicion) {
        return choque('cliente_cambiado', MENSAJE_CLIENTE.clienteCambiado, actual);
      }
      return {
        status: 200,
        cuerpo: poner({ ...actual, ...escrito, edicion: actual.edicion + 1 }),
      };
    },

    /** Una fila `fiado`: sube la deuda, y con ella la `version`. La `edicion` no. */
    fiar(id: string, venta: { id: string; total: number; hora: number }): Cliente {
      const actual = buscar(id)!;
      const quedo = poner({
        ...actual,
        deuda: actual.deuda + venta.total,
        ultima_vez: Math.max(actual.ultima_vez ?? 0, venta.hora),
      });
      libro.push({
        ...SOLO_EN_LO_SUYO,
        id: nuevoId(),
        cliente_id: id,
        tipo: 'fiado',
        hora: venta.hora,
        cambio: venta.total,
        version: quedo.version,
        en: Date.now(),
        venta_id: venta.id,
      });
      return quedo;
    },

    /** Se anuló esa venta (011): su fiado se devuelve. */
    devolverFiado(venta: string) {
      devolver(libro.find((m) => m.tipo === 'fiado' && m.venta_id === venta)!);
    },

    /** «Pagar» (011), en su orden. */
    pagar(id: string, pagoId: string, datos: DatosPago, hora = Date.now()): Respuesta {
      const { monto, medio } = datos;
      const campos = Object.keys(datos).sort().join();
      if (campos !== 'medio,monto' || !Number.isSafeInteger(monto) || !MEDIOS.includes(medio)) {
        return noSeEntiende();
      }
      if (monto <= 0 || (medio === 'efectivo' && monto % 10 !== 0)) {
        return fallo(422, 'pago_invalido', MENSAJE_CLIENTE.pagoInvalido);
      }
      const actual = buscar(id);
      if (!actual) return noExiste();
      const anterior = libro.find((m) => m.id === pagoId);
      if (anterior) {
        const esEse =
          anterior.tipo === 'pago' &&
          anterior.cliente_id === id &&
          anterior.cambio === -monto &&
          anterior.medio === medio;
        return esEse
          ? conElPago(200, anterior)
          : choque('pago_ya_guardado', MENSAJE_CLIENTE.pagoYaGuardado, actual);
      }
      const { deuda } = actual;
      if (deuda < monto) {
        return choque('pago_mayor_que_la_deuda', MENSAJE_CLIENTE.pagoMayorQueLaDeuda, actual);
      }
      const redondeo = medio === 'efectivo' && deuda - monto < 10 ? deuda - monto : 0;
      const quedo = poner({
        ...actual,
        deuda: deuda - monto - redondeo,
        ultima_vez: Math.max(actual.ultima_vez ?? 0, hora),
      });
      const fila: FilaDeCuenta = {
        ...SOLO_EN_LO_SUYO,
        id: pagoId,
        cliente_id: id,
        tipo: 'pago',
        hora,
        cambio: -monto,
        version: quedo.version,
        en: Date.now(),
        medio,
      };
      libro.push(fila);
      if (redondeo > 0) {
        libro.push({
          ...fila,
          id: nuevoId(),
          tipo: 'redondeo',
          cambio: -redondeo,
          medio: null,
          de_pago: pagoId,
        });
      }
      return conElPago(201, fila);
    },

    /** «Anular un pago» (011). Quién lo pide lo decide la prueba: el simulado siempre es el dueño. */
    anularPago(pagoId: string, cuerpo: object): Respuesta {
      if (Object.keys(cuerpo).length > 0) return noSeEntiende();
      const fila = libro.find((m) => m.id === pagoId && m.tipo === 'pago');
      if (!fila) return fallo(404, 'pago_no_existe', MENSAJE_CLIENTE.pagoNoExiste);
      if (devuelta(pagoId)) return conElPago(200, fila);
      devolver(fila);
      return conElPago(201, fila);
    },

    /** Los de `version` mayor, y los que empaten con el último: igual que los productos. */
    listar(desde: number): Respuesta {
      const { clientes: cada } = porPagina();
      const faltan = lista()
        .filter((c) => c.version > desde)
        .sort((a, b) => a.version - b.version);
      let cuantos = Math.min(cada, faltan.length);
      while (cuantos > 0 && faltan[cuantos]?.version === faltan[cuantos - 1]!.version) {
        cuantos += 1;
      }
      const cuerpo: ListaClientes = { clientes: faltan.slice(0, cuantos), hay_mas: cuantos >= cada };
      return { status: 200, cuerpo };
    },

    /** Los fiados y los pagos, por `hora` y luego por `id`, de mayor a menor. */
    cuenta(id: string, despuesDe: string | null): Respuesta {
      const { movimientos: cada } = porPagina();
      const cliente = buscar(id);
      const suyos = libro
        .filter((m) => m.cliente_id === id && (m.tipo === 'fiado' || m.tipo === 'pago'))
        .sort((a, b) => b.hora - a.hora || Number(a.id < b.id) - Number(a.id > b.id));
      const ultimo = suyos.findIndex((m) => m.id === despuesDe);
      if (!cliente || (despuesDe !== null && ultimo < 0)) return noExiste();
      const faltan = suyos.slice(ultimo + 1);
      const cuerpo: CuentaCliente = {
        cliente,
        movimientos: faltan.slice(0, cada).map(comoSale),
        hay_mas: faltan.length > cada,
      };
      return { status: 200, cuerpo };
    },
  };
}
