import { barRuns, encodeBars } from './bars';
import { formatMoney } from './money';
import type { Unit } from '../data/db';

export type LabelFormat = 'a4' | 'carta' | 'rollo';

export interface LabelItem {
  code: string;
  name: string;
  price: number;
  unit: Unit;
  copies: number;
}

interface Layout {
  label: string;
  page: [number, number];
  cell: [number, number];
  cols: number;
  rows: number;
  gapX: number;
  /** Ancho de la barra más fina, en mm (0.33 es el tamaño normal de un EAN). */
  module: number;
}

export const LAYOUTS: Record<LabelFormat, Layout> = {
  a4: { label: 'Hoja A4', page: [210, 297], cell: [63.5, 33.9], cols: 3, rows: 8, gapX: 2.5, module: 0.33 },
  carta: { label: 'Hoja carta', page: [215.9, 279.4], cell: [63.5, 33.9], cols: 3, rows: 7, gapX: 2.5, module: 0.33 },
  // 0.375 mm son 3 puntos exactos en una impresora térmica de 203 dpi.
  rollo: { label: 'Etiquetera 50×25', page: [50, 25], cell: [50, 25], cols: 1, rows: 1, gapX: 0, module: 0.375 },
};

/** Las fuentes estándar del PDF solo cubren el alfabeto latino (tildes y ñ incluidas). */
const latin = (text: string) => text.replace(/[^\x20-\x7e\u00a0-\u00ff]/g, '').trim();

export async function buildLabelsPdf(items: LabelItem[], format: LabelFormat, showPrice: boolean): Promise<Blob> {
  // Se carga solo al imprimir: es la parte más pesada de la app.
  const { jsPDF } = await import('jspdf');
  const { page, cell, cols, rows, gapX, module } = LAYOUTS[format];
  const [w, h] = cell;
  const doc = new jsPDF({ unit: 'mm', format: page, orientation: page[0] > page[1] ? 'landscape' : 'portrait' });
  const left = (page[0] - cols * w - (cols - 1) * gapX) / 2;
  const top = (page[1] - rows * h) / 2;
  const small = format === 'rollo';

  const fit = (text: string, maxWidth: number) => {
    let out = text;
    while (out && doc.getTextWidth(out) > maxWidth) out = out.slice(0, -1);
    return out === text ? out : `${out.slice(0, -1).trimEnd()}…`.replace('…', '...');
  };

  const all = items.flatMap((item) => Array.from({ length: item.copies }, () => item));
  all.forEach((item, i) => {
    const slot = i % (cols * rows);
    if (i > 0 && slot === 0) doc.addPage(page, page[0] > page[1] ? 'landscape' : 'portrait');
    const x = left + (slot % cols) * (w + gapX);
    const y = top + Math.floor(slot / cols) * h;
    const center = x + w / 2;
    let cursor = y + (small ? 3.6 : 6);

    doc.setFont('helvetica', 'bold').setFontSize(small ? 8 : 9);
    doc.text(fit(latin(item.name), w - 6), center, cursor, { align: 'center' });
    if (showPrice) {
      cursor += small ? 4.6 : 6;
      doc.setFontSize(small ? 11 : 14);
      doc.text(latin(formatMoney(item.price) + (item.unit === 'kg' ? ' /kg' : '')), center, cursor, { align: 'center' });
    }

    const bits = encodeBars(item.code);
    // Códigos largos se angostan para dejar siempre margen blanco a los lados.
    const size = Math.min(module, (w - 2) / (bits.length + 20));
    const barsTop = cursor + 1.6;
    const barsHeight = y + h - (small ? 3.6 : 6) - barsTop;
    const barsLeft = center - (bits.length * size) / 2;
    doc.setFillColor(0, 0, 0);
    for (const [start, width] of barRuns(bits)) doc.rect(barsLeft + start * size, barsTop, width * size, barsHeight, 'F');
    doc.setFont('helvetica', 'normal').setFontSize(small ? 7 : 8);
    doc.text(item.code, center, y + h - (small ? 1 : 3), { align: 'center' });
  });
  return doc.output('blob');
}
