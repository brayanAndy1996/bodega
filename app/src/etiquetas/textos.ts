// Lo que dicen las etiquetas y los nombres automáticos (spec 018; contrato/valores.md, «Textos en la
// app»).
import type { TamanoEtiquetas } from '@mi-bodega/cliente';

import { TOPE } from './cuantas';

export const TITULO = 'Etiquetas';
export const INTRO =
  'Elige cuántas quieres. Se crea un PDF para imprimir en casa o en una librería.';
export const TAMANOS: { tamano: TamanoEtiquetas; nombre: string; nota: string }[] = [
  { tamano: 'a4', nombre: 'Hoja A4', nota: 'Entran 44 en cada hoja. Recorta por las líneas.' },
  { tamano: 'carta', nombre: 'Carta', nota: 'Entran 40 en cada hoja. Recorta por las líneas.' },
  { tamano: 'etiquetera', nombre: 'Etiquetera', nota: 'Para rollo de etiquetas de 50 × 25 mm.' },
];
export const nombreDeTamano = (tamano: TamanoEtiquetas) =>
  TAMANOS.find((uno) => uno.tamano === tamano)!.nombre;

export const PROPIOS = 'Códigos creados por la app';
export const ESTE = 'Este producto';
export const QUITAR = 'Quitar una';
export const AGREGAR = 'Agregar una';
export const cuantasDe = (nombre: string) => `Cuántas etiquetas de ${nombre}`;

export function crear(total: number): string {
  if (total === 0) return 'Crear etiquetas';
  return total === 1 ? 'Crear 1 etiqueta' : `Crear ${total} etiquetas`;
}
export const CREANDO = 'Creando…';
export const MAS_DEL_TOPE = `Puedes hacer hasta ${TOPE} por vez. Baja alguna.`;
export const LISTO =
  'Listo. Si no lo enviaste, toca el botón otra vez. Al imprimir, elige «Tamaño real».';
export const SIN_INTERNET = 'Necesitas internet para crear etiquetas.';
export const SIN_RESPUESTA = 'No hay conexión con el servidor. Toca el botón otra vez.';
export const SIN_ESPACIO = 'Tu celular no pudo guardar el PDF. Revisa que tenga espacio.';
export const SIN_MODULO =
  'Esta app no puede compartir el PDF. Instala otra vez «Mi Bodega» con su archivo nuevo.';
export const SIN_CODIGOS = 'Todavía no hay códigos creados por la app.';
export const SIN_CODIGOS_DETALLE = 'Registra un producto sin código y la app le pone uno.';

export const BUSCANDO = 'Buscando el nombre…';
export const NO_ENCONTRADO = 'No encontramos el nombre. Escríbelo.';
export const FUENTE = 'Open Food Facts';
export const ANTES_DE_LA_FUENTE = 'Lo encontramos en ';
export const DESPUES_DE_LA_FUENTE = '. Revísalo y corrígelo si hace falta.';
export const enlaceDelProducto = (codigo: string) =>
  `https://world.openfoodfacts.org/product/${codigo}`;

export const NOMBRES = 'Nombres automáticos';
export const NOMBRES_DETALLE = 'Los busca en internet por su código';
export const TAMANO = 'Tamaño de etiquetas';
export const NO_SE_GUARDO = 'Tu celular no pudo guardarlo. Toca otra vez.';
export const VIENEN_DE = 'Los nombres automáticos vienen de';
export const CON_LA_LICENCIA = ', con la licencia\u00a0';
export const LICENCIA = 'ODbL';
export const ENLACE_DE_FUENTE = 'https://world.openfoodfacts.org';
export const ENLACE_DE_LICENCIA = 'https://opendatacommons.org/licenses/odbl/1-0/';
