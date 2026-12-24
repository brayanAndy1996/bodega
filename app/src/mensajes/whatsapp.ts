// Abrir WhatsApp con el texto puesto (spec 012). Lo envía siempre la persona.
import { Linking } from 'react-native';

/** Sin celular, WhatsApp pregunta a quién. */
export const enlaceDeWhatsapp = (celular: string | null, texto: string): string =>
  `https://wa.me/${celular ? `51${celular}` : ''}?text=${encodeURIComponent(texto)}`;

/** Nunca lanza ni escribe el error: el de Android trae el enlace entero, con el celular y el texto. */
export async function abrirWhatsapp(
  celular: string | null,
  texto: string,
): Promise<'abierto' | 'fallo'> {
  try {
    await Linking.openURL(enlaceDeWhatsapp(celular, texto));
    return 'abierto';
  } catch {
    return 'fallo';
  }
}
