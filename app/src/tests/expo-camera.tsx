// `expo-camera` para Jest: una cámara que «lee» lo que la prueba le pone delante y, desde la 019, toma
// fotos.
import { act } from '@testing-library/react-native';
import { type Ref, useEffect, useImperativeHandle, useState } from 'react';
import { View } from 'react-native';

type Leido = { type: string; data: string };
type Propiedades = {
  onBarcodeScanned?: (leido: Leido) => void;
  onMountError?: (error: { message: string }) => void;
  enableTorch?: boolean;
  barcodeScannerSettings?: { barcodeTypes: string[] };
  onCameraReady?: () => void;
  ref?: Ref<Camara>;
};
type OpcionesDeFoto = { pictureRef?: boolean };
type Camara = { takePictureAsync: (opciones?: OpcionesDeFoto) => Promise<FotoTomada> };
/** El `PictureRef` de verdad: la imagen en la memoria, sin ningún archivo. */
export type FotoTomada = { width: number; height: number; n: number; release: () => void };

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

/**
 * Las fotos que se toman (019): `mide`, de cuánto salen; `falla`, la cámara no puede; `opciones`, lo
 * que pidió la app cada vez. La primera es la número 101, la segunda la 102…
 */
const DE_FABRICA = { mide: { width: 3000, height: 4000 }, falla: false };
export const tomadas: { opciones: OpcionesDeFoto[]; mide: { width: number; height: number }; falla: boolean } =
  { opciones: [], ...DE_FABRICA };
export const olvidarTomadas = () => Object.assign(tomadas, DE_FABRICA, { opciones: [] });

function takePictureAsync(opciones: OpcionesDeFoto = {}): Promise<FotoTomada> {
  tomadas.opciones.push(opciones);
  if (tomadas.falla) return Promise.reject(new Error('Failed to capture image'));
  const n = 100 + tomadas.opciones.length;
  return Promise.resolve({ ...tomadas.mide, n, release: () => {} });
}

export function CameraView(propiedades: Propiedades) {
  dibujos.camara += 1;
  useImperativeHandle(propiedades.ref, () => ({ takePictureAsync }), []);
  // Como la de verdad: avisa cuando ya puede tomar.
  useEffect(() => propiedades.onCameraReady?.(), []);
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
