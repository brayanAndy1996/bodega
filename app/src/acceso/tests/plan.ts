// Lo que el servidor simulado de `apoyo.ts` sabe del plan (spec 022; contrato/valores.md, «Errores», «Qué se
// puede en «Solo ver»» y «`MiSuscripcion`»). No es una prueba y no importa nada de la app.
//
// El simulado no calcula fechas: la prueba pone la fila que quiere, escrita a mano. Son las de la tabla de
// valores.md y las de las imágenes (6 de febrero), y ninguna depende del reloj del celular.
import type { MiSuscripcion } from '@mi-bodega/cliente';

import type { CualOperacion } from './apoyo';

/** contrato/valores.md, «Errores», letra por letra. */
export const MENSAJE_PLAN = {
  soloVer:
    'Tu bodega está en «Solo ver»: puedes mirar todo, pero no anotar nada nuevo.',
  ventasEnEspera:
    'Hay muchas ventas por entrar. Siguen guardadas en este celular y entrarán cuando se active el plan.',
  tardeEnSoloVer:
    'Esta venta se hizo más de 3 días después de que tu bodega quedó en «Solo ver». Anótala en tu cuaderno. Si se activa tu plan, toca «Probar otra vez».',
};

/** Las 14 de «No entra», y las dos de compras de la 023: 403 `solo_ver`. */
export const ANOTAN: CualOperacion[] = [
  'guardar_producto',
  'guardar_producto_dueno',
  'poner_foto',
  'quitar_foto',
  'recibir_mercaderia',
  'recibir_mercaderia_dueno',
  'corregir_stock',
  'crear_cliente',
  'corregir_cliente',
  'registrar_pago',
  'anular_pago',
  'anular_venta',
  'anotar_gasto',
  'quitar_gasto',
  'completar_compra',
  'anular_compra',
];

/** Lejos de vencer: no sale ningún aviso. Es lo que ven las pruebas que no son de la 022. */
export const AL_DIA: MiSuscripcion = {
  plan: 'negocio',
  estado: 'activa',
  ultimo_dia: '2027-06-30',
  vende_hasta: '2027-07-05',
  quedan: 180,
  vende_hasta_hoy: false,
  celulares: 5,
  cambio_hoy: false,
};
/** Pagada hasta el 6 de febrero: le quedan 5 días. */
export const TERMINA_PRONTO: MiSuscripcion = {
  ...AL_DIA,
  ultimo_dia: '2027-02-06',
  vende_hasta: '2027-02-11',
  quedan: 5,
};
/** En prueba hasta el 6 de enero: le quedan 5 días. */
export const EN_PRUEBA: MiSuscripcion = {
  ...AL_DIA,
  estado: 'prueba',
  ultimo_dia: '2027-01-06',
  vende_hasta: '2027-01-11',
  quedan: 5,
};
export const EN_GRACIA: MiSuscripcion = { ...TERMINA_PRONTO, estado: 'gracia', quedan: null };
export const VENCIDA: MiSuscripcion = { ...EN_GRACIA, estado: 'solo_ver' };
/** La que el administrador acaba de activar: Básico, hasta el 6 de febrero. */
export const RECIEN_BASICO: MiSuscripcion = {
  ...TERMINA_PRONTO,
  plan: 'basico',
  quedan: 28,
  celulares: 1,
  cambio_hoy: true,
};
