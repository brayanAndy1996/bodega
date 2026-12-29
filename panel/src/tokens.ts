import tokens from '../../docs/diseno/tokens.json';

const { color, circulos, degradado, letra, radio, espacio, tactil } = tokens;

function lineal({ angulo, colores, posiciones }: (typeof degradado)['fondo']): string {
  const paradas = colores.map((c, i) => `${c} ${(posiciones[i] ?? 0) * 100}%`);
  return `linear-gradient(${angulo}deg, ${paradas.join(', ')})`;
}

/** Pasa los tokens del diseño aprobado a variables de CSS. */
export function aplicarTokens(elemento: HTMLElement): void {
  const variables: Record<string, string> = {
    '--tinta': color.tinta,
    '--tinta-suave': color.tintaSuave,
    '--verde': color.verde,
    '--verde-suave': color.verdeSuave,
    '--rojo': color.rojo,
    '--rojo-suave': color.rojoSuave,
    '--ambar': color.ambar,
    '--ambar-suave': color.ambarSuave,
    // Las etiquetas «En prueba» y «Activa», con los colores de los círculos.
    '--prueba-suave': circulos[1]?.[0] ?? color.verdeSuave,
    '--prueba': circulos[1]?.[1] ?? color.tinta,
    '--activa': circulos[3]?.[1] ?? color.verde,
    '--blanco': color.blanco,
    '--tarjeta': color.tarjeta,
    '--tarjeta-borde': color.tarjetaBorde,
    '--fondo': lineal(degradado.fondo),
    '--fondo-boton': lineal(degradado.boton),
    '--fondo-destacado': lineal(degradado.destacado),
    '--sombra-boton': degradado.boton.colores[1] ?? color.verdeOscuro,
    '--letra': `${letra.familia}, system-ui, sans-serif`,
    '--subtitulo': `${letra.tamanos.subtitulo}px`,
    '--detalle': `${letra.tamanos.detalle}px`,
    '--encabezado': `${letra.tamanos.encabezado}px`,
    '--radio-tarjeta': `${radio.tarjeta}px`,
    '--radio-boton': `${radio.boton}px`,
    '--radio-ventana': `${radio.ventana}px`,
    '--margen': `${espacio.margen}px`,
    '--entre': `${espacio.entre}px`,
    '--interno': `${espacio.interno}px`,
    '--boton': `${tactil.boton}px`,
  };
  for (const [nombre, valor] of Object.entries(variables)) {
    elemento.style.setProperty(nombre, valor);
  }
}
