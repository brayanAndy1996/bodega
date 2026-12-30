// Apoyo de las pruebas de vendedores (spec 023, CA-5 y CA-15 a CA-18). No es una prueba. Quien lo use declara
// los `jest.mock` de `expo-secure-store` y `expo-crypto`, y usa relojes simulados (`jest.useFakeTimers()` e
// `irA(EL_28)` antes de tocar el servidor).
//
// Lo que estas pruebas dan por hecho, además de los textos de contrato/valores.md:
// - Las rutas: `/vendedores`, `/vendedores/nuevo` y `/vendedores/{id}`. Al código se llega solo creándolo.
// - Cada vendedor de la lista es un botón o enlace que se oye empezando en «María, ».
// - Las casillas se llaman como se leen: «Su nombre», «Su celular», «Tu PIN» y «Escribe tu PIN».
//
// El servidor: `acceso/tests/vendedores.ts`. Nombres, celulares y códigos inventados.
import type { Rol, Vendedor } from '@mi-bodega/cliente';
import { Linking } from 'react-native';

import {
  almacen,
  avanzar,
  campo,
  conEspacioComun,
  escribir,
  expuestoEnAlgunLado,
  guardarSesion,
  type instalarServidor,
  type Pedido,
} from '../../acceso/tests/apoyo';
import { enCasillas, huellasDe } from '../../acceso/tests/pin-olvidado';
import { EL_28, LOS_VENDEDORES as LOS_TRES, MARIA } from '../../acceso/tests/vendedores';
import { rastrosDe } from '../../clientes/tests/clientes';
import { escapar } from '../../productos/tests/pantallas';
import { textos } from '../../productos/tests/stock';
import { arrancar, boton, botones, pulsar, seLee } from '../../ventas/tests/pantallas';

export type Servidor = ReturnType<typeof instalarServidor>;

/** contrato/valores.md, «Textos», letra por letra. */
export const T = {
  // «Ajustes»
  titulo: 'Vendedores',
  conAcceso: (cuantos: number) => `${cuantos} con acceso`,
  dales: 'Dales acceso sin mostrar tus ganancias',
  necesita: 'Necesita internet',
  // «Vendedores»
  vendedores: (cuantos: number) => `${cuantos} ${cuantos === 1 ? 'vendedor' : 'vendedores'}`,
  hasta5: 'Hasta 5 celulares a la vez, contando el tuyo.',
  ninguno: 'Todavía no tienes vendedores.',
  venderan: 'Venderán con su celular y no verán tus costos, ganancias ni gastos.',
  nadieConAcceso: 'Ningún vendedor tiene acceso ahora.',
  agregar: 'Agregar vendedor',
  uso: 'Usó la app hoy, 10:40 a. m.',
  tieneAcceso: 'Tiene acceso',
  falta: 'Falta que cree su PIN.',
  venceManana: 'Falta que cree su PIN. Su código vence mañana, 10:40 a. m.',
  vencio: 'Falta que cree su PIN. Su código venció.',
  sinAcceso: 'Sin acceso',
  yaNo: 'Ya no puede entrar.',
  basico: 'Tu plan Básico no incluye vendedores. Con el plan Negocio puedes tener hasta 10.',
  noSeAnota: 'En «Solo ver» no se puede anotar.',
  paraVer: 'Necesitas internet para ver tus vendedores.',
  probar: 'Probar de nuevo',
  // «Agregar vendedor»
  nombre: 'Su nombre',
  celular: 'Su celular',
  pin: 'Tu PIN',
  teLoPedimos: 'Te lo pedimos para que nadie dé acceso sin ti.',
  crearCodigo: 'Crear su código',
  yaEsDe: (nombre: string) => `Ese número ya es de ${nombre}.`,
  noSabemos: 'No sabemos si se guardó. Toca «Crear su código» otra vez: no se repite.',
  // El código
  codigoPara: (nombre: string) => `Código para ${nombre}`,
  codigo: '1234 5678 9012',
  vence: 'Vence el 29/12/2026, 10:40. Sirve una vez.',
  conEl: 'Con él crea su propio PIN en su celular.',
  mientras: 'Mientras no lo use, vale su PIN de antes.',
  enviar: 'Enviar por WhatsApp',
  listo: 'Listo',
  alSalir: 'Al salir de aquí no se vuelve a mostrar. Si lo pierde, crea otro.',
  noSeAbrio: 'Tu celular no pudo abrir WhatsApp. Díctale el código.',
  // «María»
  crearOtro: 'Crear un código para su PIN',
  quitar: 'Quitarle el acceso',
  volverADar: 'Volver a darle acceso',
  escribeTuPin: 'Escribe tu PIN',
  noSabemosDelCodigo: 'No sabemos si se creó el código. Toca otra vez: te damos otro.',
  noEsta: 'Ese vendedor no está en tu bodega.',
  // La pregunta
  pregunta: (nombre: string) => `¿Quitarle el acceso a ${nombre}?`,
  quePasa:
    'Su celular se cierra apenas tenga internet. Lo que ya vendió se queda en tus cuentas, y lo que le falte enviar entrará para que lo revises.',
  si: 'Sí, quitar',
  no: 'No',
  quitando: 'Quitando…',
  yaNoEntra: (nombre: string) => `${nombre} ya no puede entrar.`,
  sabeTuPin: '¿Sabe tu PIN? Cámbialo.',
  cambiar: 'Cambiar mi PIN',
  sinRespuestaAlQuitar: 'No hay conexión con el servidor. Toca «Sí, quitar» otra vez.',
  // Otras pantallas
  tengoUnCodigo: 'Tengo un código',
  eresVendedor:
    '¿Eres vendedor? Pídele un código al dueño: lo crea en «Ajustes», «Vendedores».',
  yaVale: 'Listo. Ya vale tu PIN.',
  paraRecordarle: 'Para recordarle, pídele al dueño que agregue su celular.',
  hasta10: 'Hasta 10 vendedores',
  sinVendedores: 'Sin vendedores. Los que tenías quedan sin acceso.',
};

/** El PIN del dueño, el código como viaja y como se lee. */
export const PIN = '480216';
export const CODIGO = '123456789012';

/** valores.md, «El mensaje», escrito a mano. `null`: el nombre lleva algún número, y no se dice. */
export const mensajeAlVendedor = (
  nombre: string | null = 'María',
  codigo = '1234 5678 9012',
  vence = '29/12/2026, 10:40',
) =>
  [
    `Hola${nombre === null ? '' : `, ${nombre}`}. Este es tu código para entrar a Mi Bodega:`,
    codigo,
    `Vence el ${vence} y sirve una vez.`,
    'Abre la app, toca «Tengo un código» y crea tu PIN.',
    'No se lo des a nadie.',
  ].join('\n');

export { LOS_TRES };

// ---------------------------------------------------------------- llegar

type ComoDueno = {
  ruta?: string;
  vendedores?: Vendedor[];
  /** `null`: guardada sin decirlo, como hasta la 022. */
  rol?: Rol | null;
};

/** Con la sesión del dueño y esos vendedores, abre en esa ruta a las 10:40 del 28 de diciembre. */
export async function abrirComoDueno(
  servidor: Servidor,
  { ruta = '/vendedores', vendedores = LOS_TRES, rol = 'dueno' }: ComoDueno = {},
) {
  guardarSesion(rol ?? undefined);
  servidor.vendedores = vendedores;
  const app = await arrancar(EL_28, ruta);
  await avanzar(500);
  return app;
}

export const filaDe = (nombre: string) => new RegExp(`^${escapar(nombre)}, `);

export async function llenarVendedor({
  nombre = 'María',
  celular = '900 000 002',
  pin = PIN,
}: { nombre?: string; celular?: string; pin?: string } = {}) {
  await escribir(T.nombre, nombre);
  await escribir(T.celular, celular);
  await escribir(T.pin, pin);
}

/** En «Agregar vendedor», desde la lista. */
export async function agregando(servidor: Servidor, vendedores: Vendedor[] = []) {
  const app = await abrirComoDueno(servidor, { vendedores });
  await pulsar(T.agregar);
  await campo(T.nombre);
  return app;
}

/** Se agregó a María y se ve su código. */
export async function conElCodigo(servidor: Servidor, vendedores: Vendedor[] = []) {
  const app = await agregando(servidor, vendedores);
  await llenarVendedor();
  await pulsar(T.crearCodigo);
  await avanzar(500);
  await seLee(T.codigoPara('María'));
  return app;
}

/** En la pantalla de esa persona, desde la lista. */
export async function enPersona(
  servidor: Servidor,
  vendedor: Vendedor = MARIA,
  vendedores: Vendedor[] = LOS_TRES,
) {
  const app = await abrirComoDueno(servidor, { vendedores });
  await pulsar(filaDe(vendedor.nombre));
  await campo(T.escribeTuPin);
  await avanzar(300);
  return app;
}

/** Con la pregunta de quitarle el acceso a la vista. */
export async function preguntando(servidor: Servidor, vendedores?: Vendedor[]) {
  const app = await enPersona(servidor, MARIA, vendedores);
  await pulsar(T.quitar);
  await seLee(T.pregunta('María'));
  await avanzar(700);
  return app;
}

/** La pantalla del vendedor, con su sesión: así la deja la app al entrar. */
export async function abrirComoVendedor(servidor: Servidor, ruta = '/inicio', ahora = EL_28) {
  guardarSesion('vendedor');
  servidor.vendedores ??= LOS_TRES;
  servidor.esVendedor = true;
  const app = await arrancar(ahora, ruta);
  await avanzar(1000);
  return app;
}

// ---------------------------------------------------------------- leer

/** Los nombres de la lista, de arriba abajo. */
export const quienes = () =>
  botones(/^(María|Maximiliano|Rosa|Ana)\b.*, /).map(
    (b) => conEspacioComun(String(b.props['aria-label'] ?? b.props.accessibilityLabel ?? '')).split(',')[0],
  );

/** Lo que se lee dentro de esa fila de la lista, seguido. */
export async function enLaFila(nombre: string): Promise<string> {
  const fila = await boton(filaDe(nombre));
  const contenido = (e: typeof fila): string =>
    e.children.map((h) => (typeof h === 'string' ? h : ` ${contenido(h)} `)).join('');
  return contenido(fila).replace(/\s+/g, ' ').trim();
}

/** Los textos de la pantalla de encima, uno por uno. */
export const textosSueltos = () => textos().map((t) => t.replace(/\s+/g, ' ').trim());

type App = Parameters<typeof huellasDe>[0];
/** Dónde está ese secreto fuera de la pantalla: guardado, en la dirección, en el historial o en la consola. */
export const guardadoEn = (app: App, secreto: string): string[] => [
  ...huellasDe(app, secreto),
  // En los archivos, también lo borrado que sigue en sus bytes.
  ...rastrosDe(secreto, secreto.replace(/(....)(?=.)/g, '$1 ')),
];
/** Lo mismo, y además a la vista o en una casilla, también de las pantallas de atrás. */
export const dondeQueda = (app: App, secreto: string): string[] => [
  ...guardadoEn(app, secreto),
  ...expuestoEnAlgunLado(secreto),
  ...enCasillas(secreto),
];

/** Las claves del almacén seguro que llevan eso. */
export const clavesCon = (secreto: string) =>
  [...almacen].filter(([, valor]) => valor.includes(secreto)).map(([clave]) => clave);

/** Los `todas` de cada «Salir» que se envió, con su token: `[token, 'si' | null]`. */
export const salidas = (servidor: Servidor) =>
  servidor
    .de('salir')
    .map((p: Pedido) => [
      p.autorizacion?.replace('Bearer ', ''),
      new URL(p.url).searchParams.get('todas'),
    ]);

// ---------------------------------------------------------------- WhatsApp

/** Lo que se le pide abrir al celular; «mal»: no puede. Se deshace con `jest.restoreAllMocks()`. */
export function alAbrir() {
  const espia = jest.spyOn(Linking, 'openURL').mockReset().mockResolvedValue(undefined);
  return {
    mal: () =>
      void espia.mockImplementation((url) => Promise.reject(new Error(`No se pudo: ${url}`))),
    /** A quién y qué dice cada enlace, en orden. Un `+` no vale por un espacio. */
    enviados: () =>
      espia.mock.calls.map(([enlace]) => {
        const [antes, consulta = ''] = enlace.split('?');
        const datos = new Map(
          consulta.split('&').map((par) => {
            const [clave = '', valor = ''] = par.split('=');
            return [clave, decodeURIComponent(valor)];
          }),
        );
        return { antes, phone: datos.get('phone'), text: datos.get('text') };
      }),
  };
}
