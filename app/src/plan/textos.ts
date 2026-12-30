// Lo que se dice del plan y de «Solo ver» (spec 022; contrato/valores.md, «Avisos antes de vencer» y
// «Textos»). Ninguno dice cuánto cuesta ni cómo se abona. Las fechas son las del servidor.
import type { MiSuscripcion } from '@mi-bodega/cliente';

import { diaYMes } from '../ventas/textos';

/** De «2027-02-06», «6 de febrero». */
const sinAnio = (dia: string) => diaYMes(new Date(dia));
/** De «2027-02-06», «6 de febrero de 2027». */
const conAnio = (dia: string) => `${sinAnio(dia)} de ${dia.slice(0, 4)}`;

const NOMBRES: Record<MiSuscripcion['plan'], string> = { basico: 'Básico', negocio: 'Negocio' };

export const PROBAR_DE_NUEVO = 'Probar de nuevo';

// ---------------------------------------------------------------- donde se apaga algo

export const NO_SE_ANOTA = 'En «Solo ver» no se puede anotar.';
/** En «Inicio», con una venta a medias. */
export const TERMINA_ESTA_VENTA =
  'Termina esta venta. Después no se podrá empezar otra: tu bodega está en «Solo ver».';

// ---------------------------------------------------------------- la tarjeta de «Inicio» y «Escanear»

export const EN_SOLO_VER = 'Tu bodega está en «Solo ver»';
export const VER_MI_PLAN = 'Ver mi plan';
/** Tocó «Probar de nuevo» y sigue. */
export const TODAVIA_NO_ESTA_ACTIVO = 'Todavía no está activo.';
export const CONECTATE_PARA_SABER = 'Para saber si ya se activó, conéctate a internet.';
/** A quien no es el dueño. */
export const AVISALE_AL_DUENO = 'Por ahora no se puede vender ni anotar. Avísale al dueño.';

const LO_QUE_SE_PUEDE =
  'Puedes ver todo lo tuyo, pero no vender ni anotar. Tus datos siguen guardados.';

/** Al dueño. Solo lleva la fecha si se sabe que ya pasó: un plan de antes de vencer no la dice. */
export function tuPlanTermino(plan: MiSuscripcion | null): string {
  const seSabe = plan?.estado === 'solo_ver' || plan?.estado === 'gracia';
  return `Tu plan terminó${seSabe ? ` el ${sinAnio(plan.ultimo_dia)}` : ''}. ${LO_QUE_SE_PUEDE}`;
}

// ---------------------------------------------------------------- el aviso de «Inicio»

const AVISA_DESDE = 5;
const TOCA = 'Toca para ver tu plan.';

/** Uno a la vez, el primero que se cumpla; `null`: ninguno. */
export function avisoDelPlan(plan: MiSuscripcion): string | null {
  const { estado, quedan } = plan;
  if (estado === 'solo_ver') return null;
  if (estado === 'gracia') {
    const hasta = plan.vende_hasta_hoy
      ? 'Hoy es el último día para vender.'
      : `Puedes vender hasta el ${sinAnio(plan.vende_hasta)}.`;
    return `Tu plan terminó. ${hasta} ${TOCA}`;
  }
  const dia = sinAnio(plan.ultimo_dia);
  if (plan.cambio_hoy) return `Listo. Tu plan es ${NOMBRES[plan.plan]}, hasta el ${dia}.`;
  if (quedan == null || quedan > AVISA_DESDE) return null;
  const cuando = quedan === 0 ? 'hoy' : quedan === 1 ? 'mañana' : `el ${dia}`;
  return `Tu ${estado === 'prueba' ? 'prueba gratis' : 'plan'} termina ${cuando}. ${TOCA}`;
}

// ---------------------------------------------------------------- «Mi plan» y su fila en «Ajustes»

export const MI_PLAN = 'Mi plan';

/** La fila de «Ajustes». `null`: no se sabe. */
export const detalleDelPlan = (plan: MiSuscripcion | null) =>
  plan
    ? `${NOMBRES[plan.plan]}, hasta el ${sinAnio(plan.ultimo_dia)}`
    : 'Mira hasta cuándo lo tienes';

export const nombreDelPlan = ({ plan }: MiSuscripcion) => `Plan ${NOMBRES[plan]}`;

export const ETIQUETAS: Record<MiSuscripcion['estado'], string> = {
  prueba: 'En prueba',
  activa: 'Activo',
  gracia: 'Terminó',
  solo_ver: 'Solo ver',
};

export function hastaCuando({ estado, ultimo_dia, vende_hasta }: MiSuscripcion): string {
  const dia = conAnio(ultimo_dia);
  switch (estado) {
    case 'prueba':
      return `Tu prueba gratis termina el ${dia}.`;
    case 'activa':
      return `Lo tienes hasta el ${dia}.`;
    case 'gracia':
      return `Terminó el ${dia}. Puedes seguir vendiendo hasta el ${conAnio(vende_hasta)}.`;
    case 'solo_ver':
      return `Terminó el ${dia}. ${LO_QUE_SE_PUEDE}`;
  }
}

export const QUE_INCLUYE = 'Qué incluye';
const EN_LOS_DOS = 'Ventas, stock, fiados, gastos, resumen y etiquetas';
/** Una línea por cosa. */
export const INCLUYE: Record<MiSuscripcion['plan'], string[]> = {
  basico: [
    'Un celular a la vez. Si entras en otro, este se cierra.',
    'Sin vendedores. Los que tenías quedan sin acceso.',
    EN_LOS_DOS,
  ],
  negocio: ['Hasta 5 celulares a la vez', 'Hasta 10 vendedores', EN_LOS_DOS],
};
/** Según el que tiene. */
export const EL_OTRO_PLAN: Record<MiSuscripcion['plan'], string> = {
  basico: 'También hay plan Negocio: hasta 5 celulares a la vez.',
  negocio: 'También hay plan Básico: un celular a la vez.',
};

export const PARA_SEGUIR = 'Para seguir o cambiar de plan';
export const HABLA_CON_QUIEN_ALQUILA =
  'Habla con quien te alquila la app. Cuando lo active, tu celular se entera solo.';
export const ESCRIBIR_POR_WHATSAPP = 'Escribir por WhatsApp';
/** Con esto se abre WhatsApp. */
export const MENSAJE_DE_WHATSAPP = 'Hola. Quiero hablar de mi plan de Mi Bodega.';
export const PARA_VER_TU_PLAN = 'Necesitas internet para ver tu plan.';
