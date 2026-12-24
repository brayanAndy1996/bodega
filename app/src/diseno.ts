// Colores, letra, radios y espacios salen del diseño aprobado; aquí no se escriben a mano.
import tokens from '../../docs/diseno/tokens.json';

export const { color, degradado, radio, espacio, tactil } = tokens;
export const { tamanos } = tokens.letra;
/** Fondo y letra de cada círculo con la inicial de un cliente. */
export const circulos = tokens.circulos as [string, string][];

/** Cada peso de Poppins es una familia aparte en el celular. */
export const letra = {
  normal: 'Poppins_400Regular',
  media: 'Poppins_500Medium',
  semi: 'Poppins_600SemiBold',
  negrita: 'Poppins_700Bold',
} as const;

/** Un color `#rrggbb` de los tokens con transparencia, para las sombras. */
export function conAlfa(hex: string, alfa: number): string {
  const n = parseInt(hex.slice(1), 16);
  return `rgba(${n >> 16},${(n >> 8) & 255},${n & 255},${alfa})`;
}

/** Traduce un degradado de CSS (ángulo en grados) a las propiedades de LinearGradient. */
export function lineal(
  { angulo, colores, posiciones }: { angulo: number; colores: string[]; posiciones: number[] },
  ancho: number,
  alto: number,
) {
  const rad = (angulo * Math.PI) / 180;
  const x = Math.sin(rad);
  const y = -Math.cos(rad);
  const largo = Math.abs(ancho * x) + Math.abs(alto * y);
  const dx = (x * largo) / 2 / ancho;
  const dy = (y * largo) / 2 / alto;
  return {
    colors: colores as [string, string, ...string[]],
    locations: posiciones as [number, number, ...number[]],
    start: { x: 0.5 - dx, y: 0.5 - dy },
    end: { x: 0.5 + dx, y: 0.5 + dy },
  };
}
