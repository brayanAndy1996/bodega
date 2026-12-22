let audio: AudioContext | null = null;

/** iOS solo deja sonar después de un toque: llamar al abrir la cámara. */
export function unlockSound() {
  try {
    audio ??= new AudioContext();
    void audio.resume();
  } catch {
    // Sin sonido la app funciona igual.
  }
}

function tone(frequency: number, ms: number) {
  if (audio?.state !== 'running') return;
  const osc = audio.createOscillator();
  const gain = audio.createGain();
  const end = audio.currentTime + ms / 1000;
  osc.type = 'square';
  osc.frequency.value = frequency;
  gain.gain.setValueAtTime(0.12, audio.currentTime);
  gain.gain.exponentialRampToValueAtTime(0.001, end);
  osc.connect(gain).connect(audio.destination);
  osc.start();
  osc.stop(end);
}

export function signal(ok: boolean) {
  tone(ok ? 1900 : 320, ok ? 110 : 260);
  navigator.vibrate?.(ok ? 60 : [80, 60, 80]);
}
