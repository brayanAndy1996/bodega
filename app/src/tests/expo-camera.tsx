// `expo-camera` para Jest: una cámara que «lee» lo que la prueba le pone delante.
import { act } from '@testing-library/react-native';
import { useEffect, useState } from 'react';
import { View } from 'react-native';

type Leido = { type: string; data: string };
type Propiedades = {
  onBarcodeScanned?: (leido: Leido) => void;
  onMountError?: (error: { message: string }) => void;
  enableTorch?: boolean;
  barcodeScannerSettings?: { barcodeTypes: string[] };
};

type Permiso = { granted: boolean; canAskAgain: boolean; status: string };
const PERMISOS = {
  dado: { granted: true, canAskAgain: true, status: 'granted' },
  sin_preguntar: { granted: false, canAskAgain: true, status: 'undetermined' },
  negado: { granted: false, canAskAgain: true, status: 'denied' },
  negado_siempre: { granted: false, canAskAgain: false, status: 'denied' },
} satisfies Record<string, Permiso>;
type Cual = keyof typeof PERMISOS;

/** El permiso del celular, y lo que contesta la persona cuando se le pregunta. */
export const permiso: { actual: Cual; respuesta: Cual; pedidos: number } = {
  actual: 'dado',
  respuesta: 'dado',
  pedidos: 0,
};

/** Las propiedades de la cámara a la vista, o `null` si no hay ninguna encendida. */
export const camara: { actual: Propiedades | null } = { actual: null };
/** Cuántas veces se dibujó la cámara (spec 006): al escanear se repinta solo lo que cambia. */
export const dibujos = { camara: 0 };

export function CameraView(propiedades: Propiedades) {
  dibujos.camara += 1;
  useEffect(() => {
    camara.actual = propiedades;
  });
  useEffect(
    () => () => {
      camara.actual = null;
    },
    [],
  );
  return <View testID="camara" />;
}

export function useCameraPermissions() {
  const [estado, setEstado] = useState<Permiso>(PERMISOS[permiso.actual]);
  const leer = () => {
    setEstado(PERMISOS[permiso.actual]);
    return Promise.resolve(PERMISOS[permiso.actual]);
  };
  const pedir = () => {
    permiso.pedidos += 1;
    permiso.actual = permiso.respuesta;
    return leer();
  };
  return [estado, pedir, leer] as const;
}

/** La cámara ve ese código `veces` seguidas. No hace nada si no lo está buscando. */
export const enfocar = (data: string, type = 'ean13', veces = 1) =>
  act(() => {
    for (let i = 0; i < veces; i += 1) camara.actual?.onBarcodeScanned?.({ type, data });
  });
