import { centimos, type Centimos } from './tipos';

/** `450` se escribe «S/ 4.50», con un espacio que no corta la línea. */
export function escribirSoles(monto: Centimos): string {
  const resto = monto % 100;
  return `S/\u00a0${(monto - resto) / 100}.${String(resto).padStart(2, '0')}`;
}

/** El precio que escribe la persona, o por qué no sirve. Se arma juntando cifras, sin decimales. */
export function leerSoles(texto: string): Centimos | 'vacio' | 'forma' | 'cero' | 'alto' {
  const escrito = texto.trim().replace(/^s\/\s*/i, '');
  if (!escrito) return 'vacio';
  const partes = /^([0-9]+)(?:[.,]([0-9]{0,2}))?$/.exec(escrito);
  if (!partes) return 'forma';
  const [, soles = '', resto = ''] = partes;
  const enteros = soles.replace(/^0+/, '');
  if (enteros.length > 5) return 'alto';
  const monto = Number(enteros + resto.padEnd(2, '0'));
  return monto === 0 ? 'cero' : centimos(monto);
}
