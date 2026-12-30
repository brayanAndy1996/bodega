// Lo que se dice de los celulares (spec 013; contrato/valores.md, «Textos en la app»). Los mensajes
// que manda el servidor no están aquí: se muestran como llegan.
import type { CelularAbierto } from '@mi-bodega/cliente';

import { conArticulo, escribirCuando } from '../ventas/textos';

// ---------------------------------------------------------------- una fila

export const nombreDe = (celular: CelularAbierto): string => celular.modelo || 'Celular sin nombre';

/** «Se usó ayer, 6:15 p. m.» · «Se usó el 20 de diciembre, 4:40 p. m.». */
export function cuandoSeUso({ usado }: CelularAbierto): string {
  return `Se usó ${conArticulo(escribirCuando(usado))}`;
}

/** «Entró hoy» · «Entró ayer» · «Entró el 2 de diciembre». */
export function cuandoEntro({ entro }: CelularAbierto): string {
  const [dia = ''] = escribirCuando(entro).split(',');
  return `Entró ${conArticulo(dia)}`;
}

export const ESTE_CELULAR = 'Este celular';
export const CERRAR = 'Cerrar';
/** Lo que dice el lector de pantalla de la fila y de su botón. */
export const filaLeida = (celular: CelularAbierto) => {
  const uso = cuandoSeUso(celular);
  const quien = celular.persona ? `, ${celular.persona}` : '';
  return `${nombreDe(celular)}${quien}, ${uso.charAt(0).toLowerCase()}${uso.slice(1)}`;
};
export const cerrarLeido = (celular: CelularAbierto) => `${CERRAR} ${nombreDe(celular)}`;

// ---------------------------------------------------------------- Ajustes y la lista

export const TITULO = 'Celulares con tu cuenta';
export const AJUSTES_DETALLE = 'Mira cuáles están abiertos';
export const AJUSTES_SIN_INTERNET = 'Necesita internet';

/** «3 de 5 celulares abiertos». Con tope de 1 se dice `UNO_A_LA_VEZ`. */
export const cuantosAbiertos = (cuantos: number, tope: number) =>
  `${cuantos} de ${tope} celulares abiertos`;
/** Con la lista llena, tras `cuantosAbiertos`. */
export const PARA_ENTRAR_EN_OTRO = 'Para entrar en otro, cierra uno.';
export const UNO_A_LA_VEZ =
  'Tu plan permite usar un celular a la vez. Si entras en otro, este se cierra.';

export const preguntaCerrar = (celular: CelularAbierto) => `¿Cerrar ${nombreDe(celular)}?`;
export const AL_CERRAR =
  'Cuando tenga internet, dejará de ver tus ventas y tus datos. Para volver a entrar pedirá el PIN.';
export const VENTAS_AL_VOLVER =
  'Si le faltan ventas por enviar, se enviarán solas cuando tenga internet.';
export const SI_CERRAR = 'Sí, cerrar';
export const NO = 'No';
export const CERRANDO = 'Cerrando…';

export const quedoCerrado = (nombre: string) => `${nombre} quedó cerrado.`;
export const LO_PERDISTE = '¿Lo perdiste? Cambia también tu PIN.';
export const CAMBIAR_MI_PIN = 'Cambiar mi PIN';

/** Al cerrar, encima de «Sí, cerrar». */
export const CERRAR_SIN_RESPUESTA =
  'No hay conexión con el servidor. Toca «Sí, cerrar» otra vez.';
/** Bajo el aviso de que no hay conexión al abrir la lista. */
export const PROBAR_DE_NUEVO = 'Probar de nuevo';
export const SIN_INTERNET_CON_LISTA = 'Necesitas internet para cerrar un celular.';
export const SIN_INTERNET_SIN_LISTA =
  'Necesitas internet para ver tus celulares.';

// ---------------------------------------------------------------- al ingresar, con el tope lleno

export const TOPE_TITULO = 'Ya no entran más celulares';
/** `cuantos`: los que trae la lista. */
export const topeElige = (cuantos: number) =>
  `Tu plan permite ${cuantos} celulares a la vez. Elige cuál cerrar para entrar en este.`;
export const ELIGE_UN_CELULAR = 'Elige un celular';
export const CERRAR_ESE_Y_ENTRAR = 'Cerrar ese y entrar';
export const ENTRO_OTRO = 'Entró otro celular mientras elegías. Elige otra vez.';
export const PIDE_AL_DUENO =
  'Tu bodega ya usa todos los celulares que permite su plan. Pídele al dueño que cierre uno: en su celular, en «Ajustes».';
