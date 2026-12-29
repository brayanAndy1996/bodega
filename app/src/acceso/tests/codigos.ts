// Lo que el servidor simulado de `apoyo.ts` sabe de crear un PIN con un código (spec 021,
// contrato/valores.md, «El código» y «Usar el código»). No es una prueba y no importa nada de la app.
//
// El código se pone como lo crea el panel: `servidor.crearCodigo('900000001', '123456789012', hora)`. Vale
// 24 horas y una vez. `servidor.contacto` es lo que dice `GET /v1/ayuda`; con `servidor.esAnterior`, las dos
// rutas dan 404 y entrar cerrando los demás no dice cuántos cerró.
import type { Respuesta } from './apoyo';

/** valores.md, «Errores nuevos», y los dos motivos de `sesion_cerrada`. */
export const MENSAJE_PIN = {
  codigoErrado:
    'Ese código no sirve: está mal escrito, venció o ya se usó. Si ya creaste tu PIN nuevo, entra con él.',
  pinRestablecido:
    'Se creó un PIN nuevo para tu cuenta con un código del administrador. Si no fuiste tú, escríbele.',
  numeroLiberado:
    'Este número es de otra persona y ya no entra a esta bodega. Crea la tuya con tu propio número.',
};

const UN_DIA_MS = 24 * 60 * 60 * 1000;

type Creado = { codigo: string; creado: number };

export function libroDeCodigos() {
  /** Uno por celular: crear otro reemplaza al anterior. */
  const vigentes = new Map<string, Creado>();
  const juntas = (celular: string) => celular.replace(/[ -]/g, '');
  return {
    crear: (celular: string, creado: Creado) => void vigentes.set(juntas(celular), creado),
    /** Lo borra y dice cuándo se creó, o el mismo 401 para todo lo que no sirve. */
    usar({ celular = '', codigo }: Record<string, string>): { creado: number } | { rechazo: Respuesta } {
      const suyo = vigentes.get(juntas(celular));
      if (!suyo || suyo.codigo !== codigo || Date.now() >= suyo.creado + UN_DIA_MS) {
        const cuerpo = { codigo: 'codigo_de_pin_errado', mensaje: MENSAJE_PIN.codigoErrado };
        return { rechazo: { status: 401, cuerpo } };
      }
      vigentes.delete(juntas(celular));
      return { creado: suyo.creado };
    },
  };
}
