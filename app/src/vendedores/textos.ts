// Lo que se dice de los vendedores (spec 023; contrato/valores.md, «Textos»). Los mensajes que manda el
// servidor no están aquí: se muestran como llegan.
import type { Vendedor } from '@mi-bodega/cliente';

import { escribirCelular } from '../clientes/textos';
import { conArticulo, escribirCuando } from '../ventas/textos';

export const TITULO = 'Vendedores';

/** Con acceso: también quien todavía no creó su PIN. Un estado que la app no conoce no lo tiene. */
export const tieneAcceso = ({ estado }: Vendedor) =>
  estado === 'con_acceso' || estado === 'por_entrar';

// ---------------------------------------------------------------- la fila de «Ajustes»

export const conAcceso = (cuantos: number) =>
  cuantos === 0 ? 'Dales acceso sin mostrar tus ganancias' : `${cuantos} con acceso`;
export const NECESITA_INTERNET = 'Necesita internet';
export const CARGANDO = 'Cargando…';

// ---------------------------------------------------------------- la lista

export const cuantosVendedores = (cuantos: number) =>
  `${cuantos} ${cuantos === 1 ? 'vendedor' : 'vendedores'}`;
export const HASTA_CINCO = 'Hasta 5 celulares a la vez, contando el tuyo.';
export const NINGUNO = 'Todavía no tienes vendedores.';
export const VENDERAN = 'Venderán con su celular y no verán tus costos, ganancias ni gastos.';
export const NADIE_CON_ACCESO = 'Ningún vendedor tiene acceso ahora.';
export const AGREGAR = 'Agregar vendedor';
export const SIN_ACCESO = 'Sin acceso';
export const BASICO =
  'Tu plan Básico no incluye vendedores. Con el plan Negocio puedes tener hasta 10.';
export const PARA_VER = 'Necesitas internet para ver tus vendedores.';
export const PROBAR = 'Probar de nuevo';

export const celularDe = ({ celular }: Vendedor) => escribirCelular(celular);

/** La tercera línea de su fila. */
export function estadoDe(vendedor: Vendedor): string {
  const { estado, usado, codigo_vence: vence } = vendedor;
  if (estado === 'con_acceso') {
    return usado == null ? 'Tiene acceso' : `Usó la app ${conArticulo(escribirCuando(usado))}`;
  }
  if (estado === 'por_entrar') {
    return vence != null && vence > Date.now()
      ? `Falta que cree su PIN. Su código vence ${conArticulo(escribirCuando(vence))}`
      : 'Falta que cree su PIN. Su código venció.';
  }
  return 'Ya no puede entrar.';
}

export const filaLeida = (vendedor: Vendedor) =>
  `${vendedor.nombre}, ${celularDe(vendedor)}, ${estadoDe(vendedor)}`;

// ---------------------------------------------------------------- «Agregar vendedor»

export const NOMBRE = 'Su nombre';
export const CELULAR = 'Su celular';
export const TU_PIN = 'Tu PIN';
export const TE_LO_PEDIMOS = 'Te lo pedimos para que nadie dé acceso sin ti.';
export const CREAR_CODIGO = 'Crear su código';
export const yaEsDe = (nombre: string) => `Ese número ya es de ${nombre}.`;
export const NO_SABEMOS =
  'No sabemos si se guardó. Toca «Crear su código» otra vez: no se repite.';
export const PARA_GUARDAR = 'Necesitas internet para guardar.';

// ---------------------------------------------------------------- el código

export const codigoPara = (nombre: string) => `Código para ${nombre}`;
export const agrupado = (codigo: string) => codigo.replace(/(....)(?=.)/g, '$1 ');

/** «29/12/2026, 10:40», en la hora de Lima, que es siempre UTC-5. */
export function escribirVence(instante: number): string {
  const lima = new Date(instante - 5 * 60 * 60 * 1000).toISOString();
  return `${lima.slice(0, 10).split('-').reverse().join('/')}, ${lima.slice(11, 16)}`;
}

export const venceYSirve = (vence: number) => `Vence el ${escribirVence(vence)}. Sirve una vez.`;
export const CON_EL = 'Con él crea su propio PIN en su celular.';
export const MIENTRAS = 'Mientras no lo use, vale su PIN de antes.';
export const ENVIAR = 'Enviar por WhatsApp';
export const LISTO = 'Listo';
export const AL_SALIR = 'Al salir de aquí no se vuelve a mostrar. Si lo pierde, crea otro.';
export const NO_SE_ABRIO = 'Tu celular no pudo abrir WhatsApp. Díctale el código.';

/** Con algún número en el nombre no se dice: el lector del código podría tomarlo por él. */
export function mensajeDelCodigo(nombre: string, codigo: string, vence: number): string {
  return [
    `Hola${/\p{N}/u.test(nombre) ? '' : `, ${nombre}`}. Este es tu código para entrar a Mi Bodega:`,
    agrupado(codigo),
    `Vence el ${escribirVence(vence)} y sirve una vez.`,
    'Abre la app, toca «Tengo un código» y crea tu PIN.',
    'No se lo des a nadie.',
  ].join('\n');
}

// ---------------------------------------------------------------- la pantalla de cada uno

export const CREAR_OTRO = 'Crear un código para su PIN';
export const QUITAR = 'Quitarle el acceso';
export const VOLVER_A_DAR = 'Volver a darle acceso';
export const ESCRIBE_TU_PIN = 'Escribe tu PIN';
export const NO_SABEMOS_DEL_CODIGO =
  'No sabemos si se creó el código. Toca otra vez: te damos otro.';
export const NO_ESTA = 'Ese vendedor no está en tu bodega.';

// ---------------------------------------------------------------- quitar

export const preguntaQuitar = (nombre: string) => `¿Quitarle el acceso a ${nombre}?`;
export const QUE_PASA =
  'Su celular se cierra apenas tenga internet. Lo que ya vendió se queda en tus cuentas, y lo que le falte enviar entrará para que lo revises.';
export const SI_QUITAR = 'Sí, quitar';
export const NO = 'No';
export const QUITANDO = 'Quitando…';
export const yaNoEntra = (nombre: string) => `${nombre} ya no puede entrar.`;
export const SABE_TU_PIN = '¿Sabe tu PIN? Cámbialo.';
export const QUITAR_SIN_RESPUESTA =
  'No hay conexión con el servidor. Toca «Sí, quitar» otra vez.';
