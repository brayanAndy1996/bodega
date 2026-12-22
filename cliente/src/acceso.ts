import type { components } from './esquema';
import { crearCliente } from './index';

export type Registro = components['schemas']['Registro'];
export type Ingreso = components['schemas']['Ingreso'];
export type CambioPin = components['schemas']['CambioPin'];
export type SesionAbierta = components['schemas']['SesionAbierta'];
export type Producto = components['schemas']['Producto'];
export type CodigoError = components['schemas']['CodigoError'];

export type Resultado<T> =
  | { estado: 'listo'; datos: T }
  | { estado: 'rechazado'; codigo: CodigoError; mensaje: string; esperaSegundos?: number }
  | { estado: 'sin_conexion' };

/** Lo que se le dice a la persona sin respuesta, o con una que no cumple el contrato. */
export const SIN_CONEXION =
  'No hay conexión con el servidor. Revisa tu internet y prueba de nuevo.';

const ESPERA_MAXIMA_MS = 10_000;

// El tipo obliga a que estén todos los códigos del contrato, y ninguno más.
const CODIGOS: Record<CodigoError, true> = {
  pedido_invalido: true,
  credenciales_invalidas: true,
  sesion_cerrada: true,
  celular_registrado: true,
  nombre_invalido: true,
  celular_invalido: true,
  pin_invalido: true,
  pin_facil: true,
  pin_actual_errado: true,
  pin_igual: true,
  nombre_de_producto_invalido: true,
  codigo_invalido: true,
  codigo_de_otra_tienda: true,
  precio_invalido: true,
  producto_no_existe: true,
  codigo_repetido: true,
  producto_cambiado: true,
  demasiados_intentos: true,
  demasiados_ingresos: true,
  conexion_frenada: true,
  registros_frenados: true,
  no_disponible: true,
};

type Respuesta = { data?: unknown; error?: unknown; response: Response };

/** Nunca lanza, ni deja en el resultado nada de lo que se envió. */
async function pedir<T>(
  enviar: (signal: AbortSignal) => Promise<Respuesta>,
  exitos: number[],
  leer: (cuerpo: unknown) => T | undefined,
): Promise<Resultado<T>> {
  const corte = new AbortController();
  const reloj = setTimeout(() => corte.abort(), ESPERA_MAXIMA_MS);
  try {
    const { data, error, response } = await enviar(corte.signal);
    if (exitos.includes(response.status)) {
      const datos = leer(data);
      if (datos !== undefined) return { estado: 'listo', datos };
    } else if (!response.ok && esObjeto(error)) {
      const { codigo, mensaje } = error;
      if (esCodigo(codigo) && typeof mensaje === 'string') {
        const espera = error.espera_segundos;
        return {
          estado: 'rechazado',
          codigo,
          mensaje,
          ...(esEspera(espera) ? { esperaSegundos: espera } : {}),
        };
      }
    }
    return { estado: 'sin_conexion' };
  } catch {
    return { estado: 'sin_conexion' };
  } finally {
    clearTimeout(reloj);
  }
}

const esObjeto = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null;

const esEspera = (v: unknown): v is number => Number.isSafeInteger(v) && (v as number) > 0;

const esCodigo = (v: unknown): v is CodigoError =>
  typeof v === 'string' && Object.hasOwn(CODIGOS, v);

function leerSesion(cuerpo: unknown): SesionAbierta | undefined {
  if (!esObjeto(cuerpo)) return undefined;
  const { token, bodega } = cuerpo;
  if (typeof token !== 'string' || !esObjeto(bodega)) return undefined;
  if (typeof bodega.id !== 'string' || typeof bodega.nombre !== 'string') return undefined;
  return cuerpo as SesionAbierta;
}

function esProducto(v: unknown): v is Producto {
  return (
    esObjeto(v) &&
    typeof v.id === 'string' &&
    typeof v.nombre === 'string' &&
    (v.se_vende_por === 'unidad' || v.se_vende_por === 'kilo') &&
    Number.isSafeInteger(v.precio) &&
    (v.precio as number) >= 0
  );
}

function leerProductos(cuerpo: unknown): Producto[] | undefined {
  if (!esObjeto(cuerpo) || !Array.isArray(cuerpo.productos)) return undefined;
  const productos: unknown[] = cuerpo.productos;
  return productos.every(esProducto) ? productos : undefined;
}

const conSesion = (token: string) => ({ authorization: `Bearer ${token}` });

export function registrarBodega(
  url: string,
  bodegaId: string,
  registro: Registro,
): Promise<Resultado<SesionAbierta>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/bodegas/{bodega_id}', {
        params: { path: { bodega_id: bodegaId } },
        body: registro,
        signal,
      }),
    [200, 201],
    leerSesion,
  );
}

export function ingresar(url: string, ingreso: Ingreso): Promise<Resultado<SesionAbierta>> {
  return pedir(
    (signal) => crearCliente(url).POST('/v1/sesiones', { body: ingreso, signal }),
    [201],
    leerSesion,
  );
}

export function salir(url: string, token: string): Promise<Resultado<null>> {
  return pedir(
    (signal) =>
      crearCliente(url).DELETE('/v1/sesiones/actual', { headers: conSesion(token), signal }),
    [204],
    () => null,
  );
}

export function cambiarPin(
  url: string,
  token: string,
  cambio: CambioPin,
): Promise<Resultado<null>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/pin', { headers: conSesion(token), body: cambio, signal }),
    [204],
    () => null,
  );
}

export function listarProductos(url: string, token: string): Promise<Resultado<Producto[]>> {
  return pedir(
    (signal) => crearCliente(url).GET('/v1/productos', { headers: conSesion(token), signal }),
    [200],
    leerProductos,
  );
}
