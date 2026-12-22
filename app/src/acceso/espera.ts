// Cómo se dice la espera (valores.md de la 003).
import type { Resultado } from '@mi-bodega/cliente';

type Rechazo = Extract<Resultado<unknown>, { estado: 'rechazado' }>;

/** «Podrás probar otra vez en 15 minutos.»: minutos hacia arriba; desde 60, horas. */
export function cuandoProbar(segundos: number): string {
  const minutos = Math.ceil(segundos / 60);
  const [cuanto, unidad] =
    minutos < 60 ? [minutos, 'minuto'] : [Math.ceil(segundos / 3600), 'hora'];
  return `Podrás probar otra vez en ${cuanto} ${unidad}${cuanto === 1 ? '' : 's'}.`;
}

/** El texto del aviso. Los frenos por conexión muestran solo el mensaje. */
export function avisoDe({ codigo, mensaje, esperaSegundos }: Rechazo): string {
  return codigo === 'demasiados_intentos' && esperaSegundos
    ? `${mensaje} ${cuandoProbar(esperaSegundos)}`
    : mensaje;
}
