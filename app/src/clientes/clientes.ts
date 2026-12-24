// Ordenar, buscar, reconocer a alguien repetido, crear y corregir (spec 010, contrato/valores.md).
import {
  type Cliente,
  corregirCliente,
  type DatosCliente,
  type DatosClienteDueno,
  guardarCliente,
  type Resultado,
  type SesionAbierta,
} from '@mi-bodega/cliente';

import { loQueDebe } from '../calculo';
import { direccionDelServidor } from '../conexion/direccion';
import { sinTildes } from '../productos/buscar';
import { guardarClientes, mostrarCorregido, perderSesion } from '../productos/catalogo';
import { sesionDeVentas, suscribirVentas, verVentas } from '../ventas/ventas';
import { AVISO_DE_CLIENTE } from './textos';
import type { ClienteQueSeVe } from './useClientes';

// ---------------------------------------------------------------- lo escrito, como lo limpia el servidor

/** Sin marcas invisibles ni espacios de sobra. */
const limpiarNombre = (nombre: string) =>
  nombre.replace(/\p{Cf}/gu, '').trim().replace(/\s+/g, ' ');

/** Las 9 cifras, o `null` si no es un celular. */
function limpiarCelular(celular: string): string | null {
  const limpio = celular.replace(/[\s\p{Cf}\p{Pd}.()]/gu, '');
  const cifras = limpio.replace(limpio.length === 11 ? /^51/ : /^\+51/, '');
  return /^9[0-9]{8}$/.test(cifras) ? cifras : null;
}

/** Qué corregir antes de guardar, o `null`. Primero el nombre. */
export function avisoDeCliente({ nombre, celular }: DatosCliente): string | null {
  const limpio = limpiarNombre(nombre);
  if (!limpio) return AVISO_DE_CLIENTE.nombreVacio;
  if ([...limpio].length > 40 || !/[\p{L}\p{N}]/u.test(limpio)) {
    return AVISO_DE_CLIENTE.nombreInvalido;
  }
  return celular != null && limpiarCelular(celular) === null ? AVISO_DE_CLIENTE.celular : null;
}

// ---------------------------------------------------------------- el orden y la búsqueda

// Con miles de clientes no se puede recalcular en cada tecla.
const nombres = new WeakMap<ClienteQueSeVe, string>();

/** El nombre para comparar: sin tildes, mayúsculas ni espacios de sobra. */
function claveDe(cliente: ClienteQueSeVe): string {
  let clave = nombres.get(cliente);
  if (clave === undefined) {
    clave = sinTildes(limpiarNombre(cliente.nombre));
    nombres.set(cliente, clave);
  }
  return clave;
}

const comparar = <T extends string | number>(a: T, b: T) => (a < b ? -1 : a > b ? 1 : 0);

/** El `id` deja en un orden fijo a dos con el mismo nombre. */
const porNombre = (a: ClienteQueSeVe, b: ClienteQueSeVe) =>
  comparar(claveDe(a), claveDe(b)) || comparar(a.id, b.id);

/** Primero a quien se le fió hace menos; después los demás, por nombre. */
export const paraCobrar = (clientes: ClienteQueSeVe[]): ClienteQueSeVe[] =>
  [...clientes].sort(
    (a, b) => comparar(b.ultimaVez ?? 0, a.ultimaVez ?? 0) || porNombre(a, b),
  );

/** De la deuda más alta a la más baja; los que no deben, al final. */
export const paraFiados = (clientes: ClienteQueSeVe[]): ClienteQueSeVe[] =>
  [...clientes].sort(
    (a, b) => comparar(loQueDebe(b.deuda), loQueDebe(a.deuda)) || porNombre(a, b),
  );

/** Por todas las palabras del nombre, o por 3 cifras seguidas o más del celular. */
export function buscarClientes(clientes: ClienteQueSeVe[], texto: string): ClienteQueSeVe[] {
  const palabras = sinTildes(texto).split(/\s+/).filter(Boolean);
  // El celular se muestra en grupos de 3: también se puede buscar así.
  const escrito = texto.replace(/[\s\p{Cf}\p{Pd}]/gu, '');
  const cifras = /^[0-9]{3,}$/.test(escrito) ? escrito : null;
  return clientes.filter((cliente) => {
    const nombre = claveDe(cliente);
    return (
      palabras.every((palabra) => nombre.includes(palabra)) ||
      (cifras !== null && (cliente.celular?.includes(cifras) ?? false))
    );
  });
}

/** Los `id` de quienes comparten su nombre con otro: su renglón suma `paraDistinguir`. */
export function conElMismoNombre(clientes: ClienteQueSeVe[]): Set<string> {
  const primeros = new Map<string, string>();
  const repetidos = new Set<string>();
  for (const cliente of clientes) {
    const clave = claveDe(cliente);
    const primero = primeros.get(clave);
    if (primero === undefined) primeros.set(clave, cliente.id);
    else repetidos.add(primero).add(cliente.id);
  }
  return repetidos;
}

/** Quien ya tiene ese nombre o ese celular. `menos`: el que se corrige no choca consigo mismo. */
export function parecidoA(
  { nombre, celular }: DatosCliente,
  clientes: ClienteQueSeVe[],
  menos?: string,
): { cliente: ClienteQueSeVe; por: 'nombre' | 'celular' } | null {
  const otros = clientes.filter(({ id }) => id !== menos);
  const clave = sinTildes(limpiarNombre(nombre));
  const tocayo = otros.find((cliente) => claveDe(cliente) === clave);
  if (tocayo) return { cliente: tocayo, por: 'nombre' };
  const suyo = celular == null ? null : limpiarCelular(celular);
  const mismo = suyo && otros.find((cliente) => cliente.celular === suyo);
  return mismo ? { cliente: mismo, por: 'celular' } : null;
}

// ---------------------------------------------------------------- guardar

/** Las copias que esperan a que salgan de la cola los fiados de ese cliente, por su `id`. */
const enEspera = new Map<string, { sesion: SesionAbierta; cliente: Cliente }>();

/**
 * La copia de un cliente que no llegó con una venta. Puede contar ya un fiado que el celular cree
 * por enviar, y se sumaría dos veces: su deuda espera, y lo corregido se ve enseguida.
 */
export function recibirCliente(sesion: SesionAbierta, cliente: Cliente): void {
  if (sesion !== sesionDeVentas()) return;
  if (!tieneFiadosPorEnviar(cliente.id)) {
    void guardarClientes(sesion.token, cliente);
    return;
  }
  const otra = enEspera.get(cliente.id);
  if (otra?.sesion !== sesion || otra.cliente.version < cliente.version) {
    enEspera.set(cliente.id, { sesion, cliente });
  }
  mostrarCorregido(sesion.token, cliente);
}

const tieneFiadosPorEnviar = (id: string) =>
  verVentas().porEnviar.some(({ pago }) => pago.medio === 'fiado' && pago.cliente_id === id);

// En el mismo instante en que el fiado sale de la cola: así la deuda no salta. Al cerrar la sesión
// se olvidan.
suscribirVentas(() => {
  for (const [id, { sesion, cliente }] of enEspera) {
    if (sesion === sesionDeVentas() && tieneFiadosPorEnviar(id)) continue;
    enEspera.delete(id);
    if (sesion === sesionDeVentas()) void guardarClientes(sesion.token, cliente);
  }
});

/** `cerrada`: ya no hay sesión, o es otra. La pantalla a la vista va al ingreso. */
export type ClienteGuardado =
  | { estado: 'listo'; cliente: Cliente }
  | { estado: 'ya_estaba' | 'cambiado'; cliente: Cliente; mensaje: string }
  | { estado: 'fallo'; mensaje: string }
  | { estado: 'sin_conexion' }
  | { estado: 'cerrada' };

/** `id` nace al abrir la pantalla: sin respuesta, repetirlo no crea a otro. */
export const guardarNuevo = (id: string, datos: DatosCliente): Promise<ClienteGuardado> =>
  guardar((url, token) => guardarCliente(url, token, id, datos));

/** Con `cambiado`, repetirlo con la `edicion` de ese cliente deja lo escrito. */
export const corregir = (id: string, datos: DatosClienteDueno): Promise<ClienteGuardado> =>
  guardar((url, token) => corregirCliente(url, token, id, datos));

async function guardar(
  pedir: (url: string, token: string) => Promise<Resultado<Cliente>>,
): Promise<ClienteGuardado> {
  const sesion = sesionDeVentas();
  if (!sesion) return { estado: 'cerrada' };
  const { token } = sesion;
  const resultado = await pedir(direccionDelServidor(), token);
  if (sesionDeVentas() !== sesion) return { estado: 'cerrada' };
  if (resultado.estado === 'sin_conexion') return resultado;
  if (resultado.estado === 'listo') {
    recibirCliente(sesion, resultado.datos);
    return { estado: 'listo', cliente: resultado.datos };
  }
  const { codigo, mensaje, cliente } = resultado;
  if (codigo === 'sesion_cerrada') {
    await perderSesion(token, resultado);
    return { estado: 'cerrada' };
  }
  if (!cliente) return { estado: 'fallo', mensaje };
  // A la lista: así se le puede elegir o ver su cuenta.
  recibirCliente(sesion, cliente);
  return {
    estado: codigo === 'cliente_ya_guardado' ? 'ya_estaba' : 'cambiado',
    cliente,
    mensaje,
  };
}
