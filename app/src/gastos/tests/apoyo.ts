// Apoyo de las pruebas de gastos y compras (specs 016 y 023). No es una prueba. Quien lo use declara los `jest.mock` de
// `expo-secure-store` y `expo-crypto`, y usa relojes simulados. Todos los nombres y montos son
// inventados.
//
// Lo que estas pruebas dan por hecho, además de los textos de contrato/valores.md:
// - «Gastos y compras» se abre en `/gastos`; «Gastos» y «Compras» son pestañas.
// - Tocar una compra abre la hoja «Compra», diga o no lo que se pagó: desde ahí se anula.
// - Las flechas del mes se llaman «Mes anterior» y «Mes siguiente»; las del día, en «Anotar gasto»,
//   «Un día antes» y «Un día después»; la «X» de la hoja, «Cerrar».
import type { Compra } from '@mi-bodega/cliente';
import { fireEvent } from 'expo-router/testing-library';

import { avanzar, campo, escribir, type instalarServidor, uuid } from '../../acceso/tests/apoyo';
import type { GastoDelServidor } from '../../acceso/tests/gastos';
import { GASEOSA, nombreLeido, PAN, PAPA } from '../../productos/tests/stock';
import { abrirCon } from '../../resumen/tests/apoyo';
import { boton, botones, HOY, opcion } from '../../ventas/tests/pantallas';

type Servidor = ReturnType<typeof instalarServidor>;

/** contrato/valores.md, «Textos en la app», letra por letra. */
export const T = {
  noRestados: 'No están restados de tu ganancia ni de tu efectivo.',
  ver: 'Ver gastos',
  noAnotaste: 'No anotaste gastos.',
  anotarUno: 'Anotar un gasto',
  titulo: 'Gastos y compras',
  anotar: 'Anotar gasto',
  necesita: 'Necesita internet',
  probar: 'Probar de nuevo',
  paraVerGastos: 'Para ver tus gastos necesitas internet.',
  paraVerCompras: 'Para ver tus compras necesitas internet.',
  puedeFaltar: 'Sin internet. Puede faltar lo último que anotaste.',
  llegoMas: 'Una compra se anota en su producto, con «Llegó más».',
  enQue: '¿En qué gastaste?',
  cuanto: '¿Cuánto?',
  cuando: '¿Cuándo fue?',
  paraTocar: ['Luz', 'Agua', 'Internet', 'Alquiler', 'Pasajes', 'Bolsas'],
  sinConcepto: 'Escribe en qué gastaste.',
  sinMonto: 'Escribe cuánto gastaste.',
  montoCero: 'Debe ser de S/ 0.01 o más.',
  montoAlto: 'Lo más que puedes anotar es S/ 99999.99.',
  sinRespuesta:
    'No hay conexión con el servidor. Toca el botón otra vez: no se anota dos veces.',
  pregunta: '¿Quitar este gasto?',
  dejaDeSumar: 'Deja de sumar en tus gastos. Si te equivocas, anótalo otra vez.',
  si: 'Sí, quitar',
  no: 'No',
  sinRespuestaAlQuitar:
    'No hay conexión con el servidor. Toca «Sí, quitar» otra vez.',
  quitaste: 'Quitaste el gasto.',
};

export const gasto = (
  n: number,
  fecha: string,
  concepto: string,
  monto: number,
  quitado = false,
): GastoDelServidor => ({ id: uuid(300_000 + n), concepto, monto, fecha, quitado });

/** contrato/valores.md, «Los gastos de la bodega», en el orden en que se anotaron. */
export const losGastos = (): GastoDelServidor[] => [
  gasto(1, '2026-11-30', 'Agua', 4130),
  gasto(2, '2026-12-01', 'Alquiler', 35000),
  gasto(3, '2026-12-15', 'Luz', 8640),
  gasto(4, '2026-12-20', 'Pasajes al mercado', 1450),
  gasto(5, '2026-12-21', 'Luz, mal escrito', 864, true),
  gasto(6, '2026-12-22', 'Bolsas', 1200),
];

const compra = (
  n: number,
  dia: string,
  nombre: string,
  cantidad: number,
  pagado: number | null,
  proveedor: string | null,
  se_vende_por: 'unidad' | 'kilo' = 'unidad',
): Compra => ({
  id: uuid(400_000 + n),
  producto_id: uuid(100_020 + n),
  nombre,
  se_vende_por,
  cantidad,
  pagado,
  proveedor,
  dia,
});

/** contrato/valores.md, «Las compras de la bodega», de la más nueva a la más antigua. */
export const lasCompras = (): Compra[] => [
  compra(1, '2026-12-22', 'Pan francés', 50, 1000, 'Panadería San Juan'),
  compra(2, '2026-12-22', 'Leche Gloria 400 g', 10, 4200, 'Distribuidora de ejemplo'),
  compra(3, '2026-12-19', 'Papa amarilla', 20000, 4500, null, 'kilo'),
  compra(4, '2026-12-18', 'Jabón', 12, null, 'Distribuidora de ejemplo'),
];

/** 023, contrato/valores.md, «Textos», desde «Compras», letra por letra. */
export const C = {
  falta: 'Falta lo que pagaste. Toca para escribirlo.',
  laAnoto: 'La anotó María',
  titulo: 'Compra',
  cuanto: '¿Cuánto pagaste por todo?',
  aQuien: '¿A quién le compraste? (opcional)',
  vale: 'Vale para lo que vendas desde ahora. Lo ya vendido no cambia.',
  guardar: 'Guardar',
  sinRespuestaAlGuardar: 'No hay conexión con el servidor. Toca «Guardar» otra vez.',
  verProducto: 'Ver el producto',
  anular: 'Anular compra',
  pregunta: '¿Anular esta compra?',
  quePasa:
    'Se restan del stock, salvo que alguien lo haya contado después. El costo vuelve al de antes. No cambian el precio ni lo ya vendido, y no se puede deshacer.',
  si: 'Sí, anular',
  no: 'No',
  anulando: 'Anulando…',
  hay: (cuanto: string) =>
    `Listo. Ahora la app dice que hay ${cuanto}. Si no es así, corrígelo en el producto.`,
  sinRestar:
    'Listo. El stock no cambió: lo contaron después, o ahora se vende de otra forma. Si la anotas otra vez, se va a sumar: después corrige cuánto hay.',
  sinRespuesta: 'No hay conexión con el servidor. Toca «Sí, anular» otra vez.',
};

/** Las de la 016 con las 6 gaseosas que anotó María, cada una de un producto que está en la bodega. */
export const lasComprasDe023 = (leche: string): Compra[] => {
  const [pan, leches, papa, jabon] = lasCompras();
  return [
    { ...pan!, producto_id: PAN.id },
    { ...leches!, producto_id: leche },
    {
      ...compra(5, '2026-12-20', 'Gaseosa 500 ml', 6, null, null),
      producto_id: GASEOSA.id,
      anoto: 'María',
    },
    { ...papa!, producto_id: PAPA.id },
    jabon!,
  ];
};

/** Con la sesión guardada, en «Gastos y compras». */
export const abrirGastos = (servidor: Servidor, ahora = HOY) =>
  abrirCon(servidor, '/gastos', ahora);

/** Toca y deja pasar `ms`. */
export async function tocarY(nombre: RegExp | string, ms = 300) {
  await fireEvent.press(await boton(nombre));
  await avanzar(ms);
}

export async function lado(cual: 'Gastos' | 'Compras') {
  await fireEvent.press(await opcion(new RegExp(`^${cual}$`)));
  await avanzar(300);
}

/** El botón de anotar: el de la pantalla o, con la hoja abierta, el de la hoja. */
export const ANOTAR = /^Anotar gasto( de S\/ .*)?$/;

export const nombreDelBoton = async () => nombreLeido(await boton(ANOTAR));

export async function abrirHoja() {
  await tocarY(ANOTAR, 400);
  await campo(T.cuanto);
}

export async function llenar(concepto: string, monto: string) {
  await escribir(T.enQue, concepto);
  await escribir(T.cuanto, monto);
}

export const enviar = () => tocarY(ANOTAR);

/** Los nombres para el lector de las filas de gastos, de arriba abajo. */
export const filasDeGasto = () => botones(/^Quitar /).map(nombreLeido);

export const apagado = (e: { props: Record<string, unknown> }) =>
  Boolean(
    (e.props.accessibilityState as { disabled?: boolean } | undefined)?.disabled ??
      e.props['aria-disabled'],
  );

/** Abre la pregunta desde su fila y deja pasar los 600 ms en los que «Sí, quitar» no responde. */
export async function preguntar(concepto: string) {
  await tocarY(new RegExp(`^Quitar ${concepto},`), 700);
}

/** `[método y ruta, cuerpo tal como salió]` de cada pedido de esa operación. */
export const enviados = (
  servidor: Servidor,
  operacion: 'anotar_gasto' | 'quitar_gasto' | 'completar_compra' | 'anular_compra',
) =>
  servidor.de(operacion).map((p) => [`${p.metodo} ${p.ruta}`, p.texto]);

/** `[mes, despues_de]` de cada pedido de la lista. */
export const paginas = (servidor: Servidor, operacion: 'ver_gastos' | 'ver_compras') =>
  servidor.de(operacion).map((p) => {
    const { searchParams } = new URL(p.url);
    return [searchParams.get('mes'), searchParams.get('despues_de')];
  });

/** En «Compras», abre la hoja de esa. */
export async function abrirCompra(nombre: RegExp) {
  await tocarY(nombre, 400);
  await boton(C.anular);
}

/** Desde la hoja, la pregunta; y deja pasar los 600 ms en los que «Sí, anular» no responde. */
export const preguntarSiAnula = () => tocarY(C.anular, 700);
