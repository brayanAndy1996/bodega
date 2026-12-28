// Apoyo de las pruebas de «Etiquetas» (spec 018). No es una prueba. Los textos van letra por letra
// como en contrato/valores.md, «Textos en la app»: no se importan de la app.
import type { Producto } from '@mi-bodega/cliente';
import { fireEvent, screen } from 'expo-router/testing-library';

import { avanzar, campo, type instalarServidor, tocar } from '../../acceso/tests/apoyo';
import { conControl, unProducto } from '../../productos/tests/datos';
import { abrirLista } from '../../productos/tests/pantallas';

export const T = {
  intro: 'Elige cuántas quieres. Se crea un PDF para imprimir en casa o en una librería.',
  a4: 'Entran 44 en cada hoja. Recorta por las líneas.',
  carta: 'Entran 40 en cada hoja. Recorta por las líneas.',
  etiquetera: 'Para rollo de etiquetas de 50 × 25 mm.',
  propios: 'Códigos creados por la app',
  este: 'Este producto',
  crearNada: 'Crear etiquetas',
  mas: 'Puedes hacer hasta 200 por vez. Baja alguna.',
  creando: 'Creando…',
  listo: 'Listo. Si no lo enviaste, toca el botón otra vez. Al imprimir, elige «Tamaño real».',
  sinInternet: 'Necesitas internet para crear etiquetas.',
  sinRespuesta: 'No hay conexión con el servidor. Toca el botón otra vez.',
  sinEspacio: 'Tu celular no pudo guardar el PDF. Revisa que tenga espacio.',
  sinModulo:
    'Esta app no puede compartir el PDF. Instala otra vez «Mi Bodega» con su archivo nuevo.',
  sinCodigos: 'Todavía no hay códigos creados por la app.',
  sinCodigosDetalle: 'Registra un producto sin código y la app le pone uno.',
  noSeGuardo: 'Tu celular no pudo guardarlo. Toca otra vez.',
};

export const PAN = unProducto(1, {
  nombre: 'Pan francés',
  codigo: conControl('200000000001'),
  precio: 30,
});
export const ARROZ = unProducto(2, {
  nombre: 'Arroz a granel',
  codigo: conControl('200000000002'),
  se_vende_por: 'kilo',
  precio: 350,
});
export const HUEVO = unProducto(3, {
  nombre: 'Huevo suelto',
  codigo: conControl('200000000003'),
  precio: 50,
});
/** De fábrica: no va en la lista. */
export const FABRICA = unProducto(4, {
  nombre: 'Leche inventada',
  codigo: conControl('775999000000'),
  precio: 450,
});
export const BODEGUITA = [PAN, ARROZ, HUEVO, FABRICA];

type Servidor = ReturnType<typeof instalarServidor>;

export const casillaDe = (p: Producto) => `Cuántas etiquetas de ${p.nombre}`;

export async function abrirEtiquetas(servidor: Servidor, lista: Producto[] = BODEGUITA) {
  const app = await abrirLista(servidor, lista);
  await tocar('Etiquetas');
  await avanzar(300);
  return app;
}

export async function poner(p: Producto, texto: string) {
  await fireEvent.changeText(await campo(casillaDe(p)), texto);
}

export const cuantas = async (p: Producto) => (await campo(casillaDe(p))).props.value as string;

/** «Quitar una» o «Agregar una» de ese producto: el lector dice de cuál con la pista. */
export function paso(cual: 'Quitar una' | 'Agregar una', p: Producto) {
  const [boton, ...otros] = screen
    .getAllByRole('button', { name: cual })
    .filter((b) => b.props.accessibilityHint === p.nombre);
  if (!boton || otros.length) throw new Error(`No hay un solo «${cual}» de ${p.nombre}`);
  return boton;
}

export const apagado = (e: { props: Record<string, unknown> }) =>
  Boolean(
    (e.props.accessibilityState as { disabled?: boolean } | undefined)?.disabled ||
      e.props['aria-disabled'],
  );

/** El botón grande de abajo, por su texto. */
export const botonDeCrear = (texto: string) => screen.getByRole('button', { name: texto });

export async function crear(texto: string) {
  await fireEvent.press(botonDeCrear(texto));
  await avanzar(300);
}

export const pedidosDeEtiquetas = (servidor: Servidor) => servidor.de('crear_etiquetas');
export const cuerpoDe = (servidor: Servidor, n = 0) =>
  JSON.parse(pedidosDeEtiquetas(servidor)[n]!.texto) as unknown;
export const linea = (p: Producto, n: number) => ({ producto_id: p.id, cuantas: n });
