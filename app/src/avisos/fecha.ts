// La fecha de vencimiento escrita en tres casillas (spec 017, contrato/valores.md, «Fecha escrita»).

export const AVISO_DE_FECHA = {
  faltaElMes: 'Escribe el mes y el año. Si no dice el día, déjalo vacío.',
  formaDelAnio: 'Escribe el año así: 2027',
  anio: 'Revisa el año.',
  mes: 'El mes va del 1 al 12.',
  dia: 'Ese día no existe. Revísalo.',
};

const dosCifras = (n: number) => String(n).padStart(2, '0');
const numero = (texto: string) => (/^[0-9]{1,2}$/.test(texto) ? Number(texto) : null);

/** `fecha`: «2026-12-24», o `null` si las tres están vacías. Sin día, el último del mes. */
export function leerFecha(
  dia: string,
  mes: string,
  anio: string,
): { fecha: string | null } | { aviso: string } {
  const [d, m, a] = [dia.trim(), mes.trim(), anio.trim()];
  if (!d && !m && !a) return { fecha: null };
  if (!m) return { aviso: AVISO_DE_FECHA.faltaElMes };

  // «20» solo es un año a medio escribir.
  if (a === '20' || !/^([0-9]{2}|[0-9]{4})$/.test(a)) return { aviso: AVISO_DE_FECHA.formaDelAnio };
  const elAnio = Number(a.length === 2 ? `20${a}` : a);
  if (elAnio < 2020 || elAnio > 2099) return { aviso: AVISO_DE_FECHA.anio };

  const elMes = numero(m);
  if (elMes === null || elMes < 1 || elMes > 12) return { aviso: AVISO_DE_FECHA.mes };

  // El día 0 del mes siguiente es el último de este.
  const ultimo = new Date(Date.UTC(elAnio, elMes, 0)).getUTCDate();
  const elDia = d ? numero(d) : ultimo;
  if (elDia === null || elDia < 1 || elDia > ultimo) return { aviso: AVISO_DE_FECHA.dia };

  return { fecha: `${elAnio}-${dosCifras(elMes)}-${dosCifras(elDia)}` };
}

/** Lo que va en las casillas al editar. */
export function casillasDe(vence: string | null | undefined) {
  const [anio = '', mes = '', dia = ''] = vence?.split('-') ?? [];
  return { dia, mes, anio };
}
