import Constants from 'expo-constants';

/** `EXPO_PUBLIC_API_URL`, o el puerto 8080 de la computadora que sirve la app. */
export function direccionDelServidor(): string {
  const maquina = Constants.expoConfig?.hostUri?.split(':')[0] || 'localhost';
  const fija = process.env.EXPO_PUBLIC_API_URL as string | undefined;
  return fija || `http://${maquina}:8080`;
}
