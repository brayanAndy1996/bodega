// Lo que se dice al imprimir, igual en todas las pantallas (spec 028; plan.md, «Si no sale» y
// «Pantallas»).
import { escribirSoles, type Centimos } from '../calculo';
import type { Tiquetera } from './elegida';
import type { Falla } from './nativo';

export const NO_SE_PUDO = 'No se pudo imprimir.';
/** Al final de cada falla de una venta, salvo en una no aceptada. */
export const YA_GUARDADA = 'Tu venta ya está guardada.';
export const ENVIADO = 'Enviado a tu tiquetera. Si no salió, revisa el papel.';
export const NO_SE_GUARDO = 'Tu celular no pudo guardarlo. Toca otra vez.';

export const nombreDeAparato = (nombre: string) => nombre.trim() || 'Sin nombre';

/** Después de «No se pudo imprimir.». `nombre`: el de la tiquetera elegida. */
export function queRevisar(falla: Falla, nombre: string): string {
  switch (falla) {
    case 'apagado':
      return 'Prende el Bluetooth de tu celular.';
    case 'sin_permiso':
      return 'La app necesita tu permiso para usar la tiquetera.';
    case 'olvidada':
      return `Tu celular ya no conoce a «${nombreDeAparato(nombre)}». Conéctala otra vez en el Bluetooth.`;
    case 'no_conecta':
      return 'Revisa que la tiquetera esté prendida y cerca, y que otro celular no la esté usando.';
    case 'se_corto':
      return 'Se cortó a la mitad. Revisa que esté prendida, cerca y con papel. Al imprimir otra vez sale completo.';
  }
}

/** El botón que lo arregla, o `null` si no hay nada que tocar en el celular. */
export function botonPara(falla: Falla): 'Abrir el Bluetooth' | 'Dar permiso' | null {
  if (falla === 'sin_permiso') return 'Dar permiso';
  return falla === 'apagado' || falla === 'olvidada' ? 'Abrir el Bluetooth' : null;
}

/** La fila de Ajustes. */
export const enAjustes = (tiquetera: Tiquetera | null) =>
  tiquetera
    ? `${nombreDeAparato(tiquetera.nombre)} · papel ${tiquetera.ancho === 32 ? 'angosto' : 'ancho'}`
    : 'Conecta una para imprimir tus ventas';

/** La nota de «Inicio» por un papel que falló y nadie vio. */
export const noSalio = (total: Centimos) =>
  `No salió el papel de la venta de ${escribirSoles(total)}. Toca para verla.`;
