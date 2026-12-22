/**
 * Decide cuándo una lectura de la cámara cuenta como «un producto pasado».
 *
 * La cámara lee el mismo código muchas veces por segundo. Un código se acepta
 * cuando se lee igual dos veces seguidas (descarta lecturas borrosas) y no se
 * vuelve a aceptar hasta que deja de verse un momento, como en la caja del
 * supermercado.
 */
export function createScanGate({ confirmations = 2, rearmMs = 1000 } = {}) {
  const lastSeen = new Map<string, number>();
  let candidate = '';
  let streak = 0;

  return (code: string | null, now: number): string | null => {
    if (!code) return null;
    const seen = lastSeen.get(code);
    if (seen !== undefined && now - seen < rearmMs) {
      lastSeen.set(code, now);
      return null;
    }
    streak = code === candidate ? streak + 1 : 1;
    candidate = code;
    if (streak < confirmations) return null;
    lastSeen.set(code, now);
    candidate = '';
    streak = 0;
    return code;
  };
}
