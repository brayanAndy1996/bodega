import {
  activarBodega,
  type BodegaConPagos,
  type DatosActivacion,
} from '@mi-bodega/cliente/panel';

import { conSesion } from './sesion';

export type Activada =
  /** `deshecha`: se guardó, pero en otra pestaña ya la deshicieron. */
  | { estado: 'guardada'; datos: BodegaConPagos; deshecha: boolean }
  /** No se sabe si se guardó. `enviar` otra vez repite lo mismo, y nada se puede cambiar. */
  | { estado: 'en_duda' }
  /** Un 409: se cierra el formulario, se dice el mensaje y se trae la bodega. */
  | { estado: 'cambiada'; mensaje: string }
  /** No se guardó. Se puede corregir y enviar otra vez. */
  | { estado: 'rechazada'; mensaje: string }
  /** La sesión se cerró: «Ingreso» ya está a la vista. */
  | { estado: 'fuera' };

/**
 * Un formulario de «Activar». Créalo una vez, al abrirlo (`useState(() => crearActivacion(id))`): su
 * identificador es el mismo en todos los envíos, y así un pago no se anota dos veces.
 */
export function crearActivacion(bodegaId: string) {
  const activacionId = crypto.randomUUID();
  /** Lo que quizá ya se guardó: mientras no se sepa, se repite esto y no otra cosa. */
  let enDuda: DatosActivacion | null = null;
  let enCurso: Promise<Activada> | null = null;

  async function pedir(datos: DatosActivacion): Promise<Activada> {
    const resultado = await conSesion((url, token) =>
      activarBodega(url, token, bodegaId, activacionId, datos),
    );
    if (!resultado) return { estado: 'fuera' };
    // Un 503 puede llegar cuando la base se cayó al guardar.
    if (
      resultado.estado === 'sin_conexion' ||
      (resultado.estado === 'rechazado' && resultado.codigo === 'no_disponible')
    ) {
      enDuda = datos;
      return { estado: 'en_duda' };
    }
    enDuda = null;
    if (resultado.estado === 'listo') {
      const suya = resultado.datos.activaciones.find(({ id }) => id === activacionId);
      return { estado: 'guardada', datos: resultado.datos, deshecha: suya?.deshecha ?? false };
    }
    const { codigo, mensaje } = resultado;
    const cambio = ['bodega_cambiada', 'activacion_ya_guardada', 'bodega_sin_dueno'].includes(codigo);
    return { estado: cambio ? 'cambiada' : 'rechazada', mensaje };
  }

  return {
    /** Dos toques seguidos son un solo envío. */
    enviar(datos: DatosActivacion): Promise<Activada> {
      enCurso ??= pedir(enDuda ?? datos).finally(() => {
        enCurso = null;
      });
      return enCurso;
    },
  };
}
