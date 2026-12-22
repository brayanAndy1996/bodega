import createClient from 'openapi-fetch';

import type { components, paths } from './esquema';

export type Salud = components['schemas']['Salud'];

export function crearCliente(url: string) {
  return createClient<paths>({ baseUrl: url });
}

/** Los tres estados de la conexión que muestran la app y el panel. */
export type Conexion =
  | { estado: 'conectado' | 'sin_base'; version: string }
  | { estado: 'sin_conexion' };

export const mensajes: Record<Conexion['estado'], string> = {
  conectado: 'Conectado',
  sin_base: 'El servidor responde, pero la base de datos no',
  sin_conexion: 'Sin conexión con el servidor',
};

const ESPERA_MAXIMA_MS = 5000;

/** `GET /v1/salud`. Nunca falla: lo que no cumple el contrato es «sin conexión». */
export async function consultarSalud(url: string): Promise<Conexion> {
  const corte = new AbortController();
  const reloj = setTimeout(() => corte.abort(), ESPERA_MAXIMA_MS);
  try {
    const { data, error, response } = await crearCliente(url).GET('/v1/salud', {
      signal: corte.signal,
    });
    const salud: unknown = data ?? error;
    if (esSalud(salud)) {
      if (response.status === 200 && salud.base === 'responde') {
        return { estado: 'conectado', version: salud.version };
      }
      if (response.status === 503 && salud.base === 'no_responde') {
        return { estado: 'sin_base', version: salud.version };
      }
    }
    return { estado: 'sin_conexion' };
  } catch {
    return { estado: 'sin_conexion' };
  } finally {
    clearTimeout(reloj);
  }
}

// Otro servidor en la misma dirección puede contestar cualquier cosa.
function esSalud(cuerpo: unknown): cuerpo is Salud {
  return (
    typeof cuerpo === 'object' &&
    cuerpo !== null &&
    'base' in cuerpo &&
    'version' in cuerpo &&
    typeof cuerpo.version === 'string'
  );
}

export * from './acceso';
