// El módulo de Android que manda el papel por Bluetooth, y su permiso (spec 028; plan.md, «El
// módulo»). En Expo Go no está: `nativo` es `null` y la app vende igual.
import { requireOptionalNativeModule } from 'expo';
import { PermissionsAndroid, Platform } from 'react-native';

/** Por qué no salió el papel (plan.md, «Si no sale»). */
export type Falla = 'apagado' | 'sin_permiso' | 'olvidada' | 'no_conecta' | 'se_corto';

/** Un aparato que ya está unido al Bluetooth del celular. */
export type Unida = { direccion: string; nombre: string; impresora: boolean };

export type Nativo = {
  bluetooth(): 'prendido' | 'apagado' | 'no_hay';
  /** `null`: falta el permiso. */
  unidas(): Promise<Unida[] | null>;
  /** Conecta, manda todo, espera el reposo y suelta la tiquetera. */
  enviar(
    direccion: string,
    bytes: Uint8Array,
    plazoMs: number,
    reposoMs: number,
  ): Promise<'enviado' | Falla>;
};

export const nativo = requireOptionalNativeModule<Nativo>('Tiquetera');

/** Primero lo que dice ser impresora. */
export const impresorasPrimero = (unidas: Unida[]): Unida[] => [
  ...unidas.filter(({ impresora }) => impresora),
  ...unidas.filter(({ impresora }) => !impresora),
];

const ANDROID_12 = 31;

/** «Dispositivos cercanos». En Android 11 o menos no hace falta pedir nada. */
export async function pedirPermiso(): Promise<'si' | 'no' | 'nunca'> {
  if (Number(Platform.Version) < ANDROID_12) return 'si';
  const { PERMISSIONS, RESULTS } = PermissionsAndroid;
  try {
    const contesta = await PermissionsAndroid.request(PERMISSIONS.BLUETOOTH_CONNECT);
    if (contesta === RESULTS.GRANTED) return 'si';
    return contesta === RESULTS.NEVER_ASK_AGAIN ? 'nunca' : 'no';
  } catch {
    return 'no';
  }
}
