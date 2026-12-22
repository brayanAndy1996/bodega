import type { Centimos } from './tipos';

/** `450` se escribe «S/ 4.50». */
export function escribirSoles(monto: Centimos): string {
  const resto = monto % 100;
  return `S/ ${(monto - resto) / 100}.${String(resto).padStart(2, '0')}`;
}
