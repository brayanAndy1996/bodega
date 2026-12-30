// Los mensajes que van a WhatsApp y lo que dicen sus pantallas (spec 012, contrato/valores.md).
// Aquí no se calcula ningún monto: se escriben los que llegan.
import { fechaEnPalabras } from '../avisos/textos';
import { centimos, escribirSoles, type Centimos } from '../calculo';
import type { VentaDePapel } from '../tiquetera/papel';
import { escribirFechaEntera, escribirRedondeo } from '../ventas/textos';
import type { Restringido } from './horario';

function renglonDePago({ pago, vuelto }: VentaDePapel): string {
  switch (pago.medio) {
    case 'efectivo':
      // Sin vuelto: pagó justo (0) o menos que el total del servidor (`null`).
      return vuelto
        ? `Pagó en efectivo ${escribirSoles(centimos(pago.paga_con))}. Vuelto: ${escribirSoles(vuelto)}`
        : 'Pagó en efectivo.';
    case 'yape_plin':
      return 'Pagó con Yape o Plin.';
    case 'tarjeta':
      return 'Pagó con tarjeta.';
    case 'fiado':
      return 'Fiado. Anotado en su cuenta.';
  }
}

/** El detalle de una venta. Ni el nombre del cliente, ni cuánto debe, ni un costo. */
export function mensajeDeVenta(venta: VentaDePapel): string {
  const lineas = venta.lineas.map(({ cuanto, nombre, importe }) => {
    const que = cuanto === null ? nombre : `${cuanto}${cuanto.endsWith('kg') ? ' de' : ''} ${nombre}`;
    return `${que}: ${escribirSoles(importe)}`;
  });
  return [
    venta.bodega,
    escribirFechaEntera(venta.hora),
    '',
    ...lineas,
    '',
    ...(venta.redondeo > 0
      ? [
          `Suma: ${escribirSoles(venta.montoExacto)}`,
          `Redondeo: ${escribirRedondeo(venta.redondeo)}`,
        ]
      : []),
    `*Total: ${escribirSoles(venta.total)}*`,
    renglonDePago(venta),
    '',
    '¡Gracias por su compra!',
    'No es boleta ni factura.',
  ].join('\n');
}

/** El recordatorio, sin el nombre del cliente. `deuda`: la que está en el servidor. */
export const mensajeDeDeuda = (bodega: string, deuda: Centimos): string =>
  [
    `Hola. Le saluda ${bodega}.`,
    `Le recordamos que tiene ${escribirSoles(deuda)} por pagar.`,
    'Si ya pagó, no tome en cuenta este mensaje. ¡Gracias!',
  ].join('\n');

const EN_LA_LISTA = 100;

/** Solo nombres: ni cantidades, ni precios, ni costos (spec 017). `hoy`: «2026-12-22». */
export function listaDeCompras(bodega: string, hoy: string, nombres: string[]): string {
  const mas = nombres.length - EN_LA_LISTA;
  return [
    bodega,
    `Lista de compras · ${fechaEnPalabras(hoy)}`,
    '',
    ...nombres.slice(0, EN_LA_LISTA).map((nombre) => `- ${nombre}`),
    ...(mas > 0 ? [`y ${mas} más`] : []),
  ].join('\n');
}

// ---------------------------------------------------------------- las pantallas

export const ENVIAR_DETALLE = 'Enviar detalle por WhatsApp';
export const RECORDAR = 'Recordar por WhatsApp';
export const SIN_INTERNET_EN_VENTA = 'WhatsApp y anular necesitan internet';
/** En «Solo ver»: «Anular venta» ya dice lo suyo. */
export const SOLO_WHATSAPP = 'WhatsApp necesita internet';

export const NO_SE_ABRIO = 'No se pudo abrir WhatsApp.';
export const QUE_REVISAR = 'Revisa que esté instalado en este celular.';

// Bajo el botón de «Cuenta».
export const SIN_CELULAR = 'Para recordarle, agrega su celular con el lápiz de arriba.';
/** A un vendedor, que no tiene lápiz. */
export const SIN_CELULAR_VENDEDOR = 'Para recordarle, pídele al dueño que agregue su celular.';
export const PAGO_EN_DUDA = 'Primero termina el pago que no sabemos si se anotó.';
export const faltaEnviar = (deuda: Centimos, porEnviar: Centimos) =>
  `El mensaje dirá ${escribirSoles(deuda)}: falta enviar ${escribirSoles(porEnviar)} que se llevó.`;

// La pregunta.
export const RECORDARLE_AHORA = '¿Recordarle ahora?';
export const MOTIVOS: Record<Restringido, string> = {
  feriado: 'Hoy es feriado.',
  sabado: 'Hoy es sábado.',
  domingo: 'Hoy es domingo.',
  noche: 'Ya pasaron las 8 de la noche.',
  madrugada: 'Todavía no son las 7 de la mañana.',
};
export const ES_RESTRINGIDO = 'Es un horario restringido para cobrar.';
export const MEJOR_CUANDO =
  'Mejor recuérdale de lunes a viernes, de 7 de la mañana a 8 de la noche, si no es feriado.';
export const AHORA = 'Recordarle ahora';
export const DESPUES = 'Mejor después';
