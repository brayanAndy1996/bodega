// La marca y el modelo que dice el propio celular (spec 013; contrato/valores.md, «El modelo»). Sirven
// solo para reconocerlo en la lista; el servidor los limpia y los corta.
import { Platform } from 'react-native';

/** «Samsung SM-A145M», o `undefined` si el celular no lo sabe, como en la versión web. */
export function modeloDelCelular(): string | undefined {
  // Solo Android trae `Brand` y `Model`.
  const { Brand, Model } = (Platform.constants ?? {}) as { Brand?: unknown; Model?: unknown };
  const marca = typeof Brand === 'string' ? Brand : '';
  const modelo = typeof Model === 'string' ? Model : '';
  if (modelo.toLowerCase().startsWith(marca.toLowerCase())) return modelo || undefined;
  const conMayuscula = marca.charAt(0).toUpperCase() + marca.slice(1);
  return modelo ? `${conMayuscula} ${modelo}`.trim() : conMayuscula || undefined;
}
