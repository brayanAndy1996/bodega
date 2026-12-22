import { prepareZXingModule, readBarcodes } from 'zxing-wasm/reader';
import wasmUrl from 'zxing-wasm/reader/zxing_reader.wasm?url';
import { normalizeCode } from './codes';

let loading: Promise<unknown> | null = null;

/** El lector viaja dentro de la app (no se baja de otro sitio), así funciona sin internet. */
export function loadReader(): Promise<unknown> {
  loading ??= prepareZXingModule({
    overrides: { locateFile: (path: string, prefix: string) => (path.endsWith('.wasm') ? wasmUrl : prefix + path) },
    fireImmediately: true,
  }).catch((e) => {
    loading = null;
    throw e;
  });
  return loading;
}

const MAX_WIDTH = 960;

/** Lee un código en la parte del video que se ve en pantalla. */
export async function readFrame(video: HTMLVideoElement, canvas: HTMLCanvasElement): Promise<string | null> {
  const { videoWidth, videoHeight, clientWidth, clientHeight } = video;
  if (!videoWidth || !clientWidth || video.readyState < 2) return null;
  // Con object-fit: cover, el recuadro muestra solo el centro del video.
  const fit = Math.max(clientWidth / videoWidth, clientHeight / videoHeight);
  const width = Math.min(videoWidth, clientWidth / fit);
  const height = Math.min(videoHeight, clientHeight / fit);
  const scale = Math.min(1, MAX_WIDTH / width);
  canvas.width = Math.round(width * scale);
  canvas.height = Math.round(height * scale);
  const ctx = canvas.getContext('2d', { willReadFrequently: true })!;
  ctx.drawImage(video, (videoWidth - width) / 2, (videoHeight - height) / 2, width, height, 0, 0, canvas.width, canvas.height);
  const [result] = await readBarcodes(ctx.getImageData(0, 0, canvas.width, canvas.height), {
    formats: ['EAN13', 'EAN8', 'UPCA', 'UPCE', 'Code128'],
    maxNumberOfSymbols: 1,
    tryInvert: false,
  });
  return result?.text ? normalizeCode(result.text) : null;
}

export function cameraErrorMessage(error: unknown): string {
  if (!window.isSecureContext) return 'La cámara solo funciona si la app se abre con una dirección https.';
  const name = error instanceof DOMException ? error.name : '';
  if (name === 'NotAllowedError') {
    return 'La app no tiene permiso para usar la cámara. Actívalo en los ajustes del navegador (candado junto a la dirección) y vuelve a intentar.';
  }
  if (name === 'NotFoundError' || name === 'OverconstrainedError') return 'No se encontró una cámara en este equipo.';
  if (name === 'NotReadableError') return 'Otra app está usando la cámara. Ciérrala y vuelve a intentar.';
  return 'No se pudo abrir la cámara.';
}
