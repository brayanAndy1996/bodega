/** Cuánto tiempo sin leer un código hace falta para que vuelva a contar. */
const RETIRADO_MS = 1000;

/** La cámara repite cada código muchas veces por segundo: dice si esta lectura cuenta. */
export function crearLector(ahora: () => number): (codigo: string) => boolean {
  const ultimas = new Map<string, number>();
  return (codigo) => {
    const hora = ahora();
    const ultima = ultimas.get(codigo);
    ultimas.set(codigo, hora);
    // El reloj del celular también salta para atrás.
    return ultima === undefined || Math.abs(hora - ultima) >= RETIRADO_MS;
  };
}
