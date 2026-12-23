import { centimos, entero, gramos, type Centimos, type Gramos } from './tipos';

/** Regla 2: gramos × precio por kilo ÷ 1000, redondeado al céntimo. */
export function porPeso(peso: Gramos, precioKilo: Centimos): Centimos {
  return centimos(dividirRedondeando(peso * precioKilo, 1000));
}

/** Regla 3: gramos = monto ÷ precio por kilo, redondeado al gramo, mínimo 1 g. */
export function porMonto(monto: Centimos, precioKilo: Centimos): Gramos {
  if (monto === 0) throw new RangeError('Con un monto de 0 no hay gramos');
  return gramos(Math.max(1, dividirRedondeando(monto * 1000, precioKilo)));
}

/** Regla 5: el total en efectivo baja a la decena de céntimos. */
export function redondeoEfectivo(montoExacto: Centimos): Centimos {
  return centimos(montoExacto - (montoExacto % 10));
}

// Al entero más cercano y la mitad exacta sube. Con cociente y resto: sin decimales.
export function dividirRedondeando(dividendo: number, divisor: number): number {
  entero(dividendo, 'dividendo');
  if (divisor === 0) {
    throw new RangeError('No se puede dividir entre 0');
  }
  const resto = dividendo % divisor;
  const cociente = (dividendo - resto) / divisor;
  return resto * 2 >= divisor ? cociente + 1 : cociente;
}
