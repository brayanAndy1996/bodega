// Cuántas etiquetas de cada producto (spec 018; contrato/valores.md, «Topes de etiquetas»).

/** Sumando todas, por vez. */
export const TOPE = 200;

/** Lo que queda en la casilla: solo cifras, hasta 200. `null`: se pasa, y sigue lo que estaba. */
export function alEscribir(texto: string): string | null {
  const cifras = texto.replace(/[^0-9]/g, '').replace(/^0+(?=[0-9])/, '');
  return Number(cifras) > TOPE ? null : cifras;
}

/** Vacía vale 0. */
export const valorDe = (casilla: string | undefined) => Number(casilla ?? '');

/** Los productos con alguna, en el orden en que se ven: así salen en el PDF. */
export function pedidas(ids: string[], casillas: Record<string, string>) {
  return ids
    .map((id) => ({ producto_id: id, cuantas: valorDe(casillas[id]) }))
    .filter(({ cuantas }) => cuantas > 0);
}
