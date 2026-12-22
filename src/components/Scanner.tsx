import { useEffect, useRef, useState, type ReactNode } from 'react';
import { createScanGate } from '../lib/scan-gate';
import { cameraErrorMessage, loadReader, readFrame } from '../lib/scanner';
import { Icon } from './Icon';
import { Sheet } from './ui';

const FRAME_PAUSE_MS = 70;

/** Vista de la cámara que avisa cada código leído mientras esté montada. */
export function Scanner({ onCode, paused = false, children }: {
  onCode: (code: string) => void;
  paused?: boolean;
  children?: ReactNode;
}) {
  const videoRef = useRef<HTMLVideoElement>(null);
  const trackRef = useRef<MediaStreamTrack | null>(null);
  const latest = useRef({ onCode, paused });
  latest.current = { onCode, paused };
  const [attempt, setAttempt] = useState(0);
  const [status, setStatus] = useState<'abriendo' | 'lista' | { error: string }>('abriendo');
  const [torch, setTorch] = useState<boolean | null>(null);

  useEffect(() => {
    let alive = true;
    let stream: MediaStream | null = null;
    let timer = 0;
    const video = videoRef.current!;
    const canvas = document.createElement('canvas');
    const gate = createScanGate();

    const tick = async () => {
      if (!alive) return;
      try {
        // En pausa se sigue leyendo sin avisar: así el producto que quedó
        // delante de la cámara no se vuelve a marcar al reanudar.
        const code = gate(await readFrame(video, canvas), performance.now());
        if (code && alive && !latest.current.paused) latest.current.onCode(code);
      } catch (e) {
        console.error(e); // Un cuadro malo no detiene el lector.
      }
      if (alive) timer = window.setTimeout(tick, FRAME_PAUSE_MS);
    };

    const open = async () => {
      try {
        if (!navigator.mediaDevices?.getUserMedia) throw new Error('sin cámara');
        const reader = loadReader();
        reader.catch(() => {}); // Se atiende abajo; evita un aviso si antes falla la cámara.
        const opened = await navigator.mediaDevices.getUserMedia({
          audio: false,
          video: { facingMode: { ideal: 'environment' }, width: { ideal: 1280 }, height: { ideal: 720 } },
        });
        if (!alive) return opened.getTracks().forEach((t) => t.stop());
        stream = opened;
        const track = opened.getVideoTracks()[0];
        trackRef.current = track;
        // «torch» (linterna) todavía no está en los tipos de TypeScript.
        const abilities = track.getCapabilities?.() as { torch?: boolean } | undefined;
        setTorch(abilities?.torch ? false : null);
        video.srcObject = opened;
        await video.play();
        await reader;
        if (!alive) return;
        setStatus('lista');
        void tick();
      } catch (e) {
        if (alive) setStatus({ error: cameraErrorMessage(e) });
      }
    };

    const close = () => {
      alive = false;
      clearTimeout(timer);
      stream?.getTracks().forEach((t) => t.stop());
      trackRef.current = null;
    };

    // Al salir de la app se suelta la cámara; al volver se abre de nuevo.
    const onVisibility = () => {
      if (document.hidden) close();
      else if (!alive) setAttempt((n) => n + 1);
    };
    document.addEventListener('visibilitychange', onVisibility);
    setStatus('abriendo');
    void open();
    return () => {
      document.removeEventListener('visibilitychange', onVisibility);
      close();
    };
  }, [attempt]);

  const toggleTorch = async () => {
    const on = !torch;
    try {
      await trackRef.current?.applyConstraints({ advanced: [{ torch: on } as MediaTrackConstraintSet] });
      setTorch(on);
    } catch {
      setTorch(null);
    }
  };

  const error = typeof status === 'object' ? status.error : null;
  return (
    <div className="scanner">
      <video ref={videoRef} muted playsInline hidden={error !== null} />
      {error ? (
        <div className="scanner-error" role="alert">
          <p>{error}</p>
          <button className="btn small" onClick={() => setAttempt((n) => n + 1)}>Intentar otra vez</button>
        </div>
      ) : (
        <>
          <div className="scanner-guide" aria-hidden="true" />
          <p className="scanner-status" role="status">{status === 'lista' ? 'Apunta al código de barras' : 'Abriendo cámara…'}</p>
          {torch !== null && (
            <button className="scanner-torch" onClick={toggleTorch} aria-pressed={torch} aria-label="Linterna"><Icon name="light" /></button>
          )}
        </>
      )}
      {children}
    </div>
  );
}

/** Cámara en una ventana para leer un solo código. */
export function ScanSheet({ title, onCode, onClose }: { title: string; onCode: (code: string) => void; onClose: () => void }) {
  const done = useRef(false);
  return (
    <Sheet title={title} onClose={onClose}>
      <Scanner onCode={(code) => {
        if (done.current) return;
        done.current = true;
        onCode(code);
      }} />
    </Sheet>
  );
}
