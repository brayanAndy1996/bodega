// Abrir WhatsApp con el texto puesto (spec 012). Lo envía siempre la persona.
import { Linking } from 'react-native';

/** Sin celular, WhatsApp pregunta a quién. */
export const enlaceDeWhatsapp = (celular: string | null, texto: string): string =>
  `https://wa.me/${celular ? `51${celular}` : ''}?text=${encodeURIComponent(texto)}`;

/**
 * El del código de un vendedor (spec 023): abre la app y no `wa.me`, que sin WhatsApp dejaría el código en el
 * historial del navegador.
 */
export const enlaceDirecto = (celular: string | null, texto: string): string =>
  `whatsapp://send?${celular ? `phone=51${celular}&` : ''}text=${encodeURIComponent(texto)}`;

/** Nunca lanza ni escribe el error: el de Android trae el enlace entero, con el celular y el texto. */
export async function abrirWhatsapp(
  celular: string | null,
  texto: string,
  enlace = enlaceDeWhatsapp,
): Promise<'abierto' | 'fallo'> {
  try {
    await Linking.openURL(enlace(celular, texto));
    return 'abierto';
  } catch {
    return 'fallo';
  }
}

export const abrirWhatsappDirecto = (celular: string | null, texto: string) =>
  abrirWhatsapp(celular, texto, enlaceDirecto);
