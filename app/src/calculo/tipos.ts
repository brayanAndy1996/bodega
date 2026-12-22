/** El dinero va en céntimos enteros y el peso en gramos enteros. */
export type Centimos = number & { readonly __marcaCentimos: true };
export type Gramos = number & { readonly __marcaGramos: true };

export function centimos(valor: number): Centimos {
  return entero(valor, 'céntimos') as Centimos;
}

export function gramos(valor: number): Gramos {
  return entero(valor, 'gramos') as Gramos;
}

/** Entero de 0 en adelante que `number` representa sin perder exactitud. */
export function entero(valor: number, nombre: string): number {
  if (!Number.isSafeInteger(valor) || valor < 0) {
    throw new RangeError(`${nombre}: se esperaba un entero de 0 en adelante y llegó ${valor}`);
  }
  return valor;
}
