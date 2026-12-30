// Apoyo de las pruebas de «Olvidé mi PIN» y «Crear mi PIN nuevo» (spec 021). No es una prueba. Quien lo
// use declara los `jest.mock` de `expo-secure-store` y `expo-crypto`, y usa relojes simulados
// (`jest.useFakeTimers()` e `irA(EL_23)` antes de tocar el servidor).
//
// Las rutas son las de `plan.md`: `/pin-olvidado` y `/crear-pin`. A «Mi número ya tiene cuenta» se llega
// siempre desde «Registro», porque `plan.md` no fija su dirección.
//
// Para el lector de pantalla: la opción de «Ingreso» es una casilla (`checkbox`) cuyo nombre empieza en
// «Cerrar mi cuenta en los otros celulares» y que dice si está marcada (`checked`).
import { screen, waitFor } from 'expo-router/testing-library';
import type { TestInstance } from 'test-renderer';

import { recibido } from '../../tests/expo-sqlite';
import { diceEnOrden } from '../../ventas/tests/anular';
import { arrancar, boton, marcada, pulsar, seLee } from '../../ventas/tests/pantallas';
import {
  aLaVista,
  almacen,
  almacenado,
  avanzar,
  campo,
  escribir,
  error,
  expuestoEnAlgunLado,
  llenarRegistro,
  type instalarServidor,
  MENSAJE,
  registrado,
  tocar,
} from './apoyo';
import { EL_23 } from './celulares';

type Servidor = ReturnType<typeof instalarServidor>;

/** contrato/valores.md, «En la app», letra por letra. */
export const TEXTO_021 = {
  olvidaste: '¿Olvidaste tu PIN?',
  olvide: 'Olvidé mi PIN',
  escribenos: 'Escríbenos por WhatsApp desde el celular con el que te registraste.',
  escribele:
    'Escríbele por WhatsApp a quien te alquila la app, desde el celular con el que te registraste.',
  teEnviaremos: 'Ahí te enviaremos un código de 12 números.',
  conEse: 'Con ese código creas tu PIN nuevo.',
  escribir: 'Escribir por WhatsApp',
  tengoCodigo: 'Ya tengo mi código',
  perdisteElChip:
    '¿Perdiste el chip? Pide a tu operador el mismo número. Por seguridad, solo enviamos el código a ese número.',
  noSePierden: 'Tus ventas por enviar no se pierden. No borres la app.',
  sinInternet: 'Necesitas internet para pedir tu código.',
  yoNo: 'Yo no creé esa cuenta',
  yaTiene: 'Mi número ya tiene cuenta',
  siEsTuya: 'Si la cuenta es tuya, entra con tu PIN.',
  siEsDeOtro:
    'Si otra persona usó tu número, escríbenos por WhatsApp desde ese celular. Lo revisamos y te avisamos cuando quede libre.',
  siEsDeOtroSinContacto:
    'Si otra persona usó tu número, escríbele por WhatsApp a quien te alquila la app, desde ese celular. Lo revisa y te avisa cuando quede libre.',
  tengoCuenta: 'Ya tengo cuenta',
  mensajeOlvide: 'Hola. Olvidé mi PIN de Mi Bodega.',
  mensajeAjena: 'Hola. Mi número ya tiene una cuenta en Mi Bodega y yo no la creé.',
  noSeAbrio: 'Tu celular no pudo abrir WhatsApp. Escríbenos al 900 000 009.',
  crear: 'Crear mi PIN nuevo',
  celular: 'Tu celular',
  // Desde la 023: a un vendedor se lo da su dueño.
  codigo: 'El código que te dieron',
  pin: 'Tu PIN nuevo',
  repite: 'Repite tu PIN nuevo',
  pegar: 'Puedes pegar el mensaje entero.',
  noUses: 'No uses 123456, tu número ni números repetidos.',
  nota: 'Se cerrará tu cuenta en tus otros celulares. Nunca te llamaremos para pedirte este código.',
  boton: 'Crear mi PIN',
  distintos: 'Los dos PIN nuevos no son iguales.',
  docenumeros: 'El código tiene 12 números.',
  crearSinInternet: 'Necesitas internet para crear tu PIN.',
  pedirOtro: 'Pedir otro código',
  sinRespuesta:
    'No hay conexión con el servidor. Prueba de nuevo. Si dice que el código no sirve, tu PIN ya cambió: entra con el nuevo.',
  yaVale: 'Listo. Ya vale tu PIN nuevo.',
  restablecio: (cuando: string) =>
    `Listo. Ya vale tu PIN nuevo. El administrador lo restableció ${cuando}`,
  cerramosUno: 'Cerramos 1 celular. ¿Perdiste uno? Cambia también tu PIN.',
  cerramos: (cuantos: number) =>
    `Cerramos ${cuantos} celulares. ¿Perdiste uno? Cambia también tu PIN.`,
  cambiar: 'Cambiar mi PIN',
  cerrarOtros: 'Cerrar mi cuenta en los otros celulares',
  marcalo:
    'Márcalo si perdiste un celular o te sacan apenas entras. Los demás tendrán que entrar otra vez con su PIN.',
};
const T = TEXTO_021;

export const CELULAR = '900000001';
export const CONTACTO = '900000009';
export const CODIGO = '123456789012';
export const CODIGO_AGRUPADO = '1234 5678 9012';
export const PIN_NUEVO = '135790';
/** Las 10:40 a. m. del 23 de diciembre en Lima, 5 minutos antes de `EL_23`. */
export const CREADO = Date.parse('2026-12-23T15:40:00Z');

export const enlaceWhatsapp = (texto: string) =>
  `https://wa.me/51900000009?text=${encodeURIComponent(texto)}`;

// ---------------------------------------------------------------- llegar

export async function enOlvide(ruta = '/pin-olvidado') {
  const app = await arrancar(EL_23, ruta);
  await avanzar(500);
  await seLee(T.olvide);
  return app;
}

/** «Crear mi PIN nuevo», como llega quien pidió su código. */
export async function enCrear() {
  const app = await enOlvide();
  await pulsar(T.tengoCodigo);
  await campo(T.codigo);
  return app;
}

export async function llenarCrear({
  celular = CELULAR,
  codigo = CODIGO_AGRUPADO,
  pin = PIN_NUEVO,
  repetido = pin,
}: { celular?: string; codigo?: string; pin?: string; repetido?: string } = {}) {
  await escribir(T.celular, celular);
  await escribir(T.codigo, codigo);
  await escribir(T.pin, pin);
  await escribir(T.repite, repetido);
}

/** Con ese código creado a las 10:40, lleno y enviado. */
export async function crearElPin(servidor: Servidor, creado = CREADO) {
  servidor.crearCodigo(CELULAR, CODIGO, creado);
  const app = await enCrear();
  await llenarCrear();
  await pulsar(T.boton);
  await avanzar(1000);
  return app;
}

/** De «Registro», con un celular que ya tiene cuenta, a «Mi número ya tiene cuenta». */
export async function enYaTiene(servidor: Servidor) {
  servidor.responder(
    'registrar_bodega',
    error(409, 'celular_registrado', MENSAJE.celularRegistrado),
  );
  const app = await arrancar(EL_23, '/registro');
  await llenarRegistro({ nombre: 'Bodega inventada', celular: CELULAR, pin: PIN_NUEVO });
  await pulsar('Crear mi bodega');
  await seLee(MENSAJE.celularRegistrado);
  await pulsar(T.yoNo);
  await avanzar(500);
  await seLee(T.yaTiene);
  return app;
}

/** Con la sesión guardada, el servidor la cierra: «Ingreso» con ese mensaje. */
export async function loSacaron(servidor: Servidor, mensaje = MENSAJE.cerradoPorElDueno) {
  const app = await arrancar(EL_23, '/inicio');
  await tocarAjustes();
  servidor.cerrarEste(mensaje);
  await avanzar(60_000);
  expect(app.getPathname()).toBe('/ingreso');
  await seLee(mensaje);
  return app;
}
const tocarAjustes = () => boton('Ajustes');

export async function entrarCon(pin = '480216') {
  await escribir('Tu celular', CELULAR);
  await escribir('Tu PIN', pin);
  await tocar('Ingresar');
  await avanzar(1000);
}

// ---------------------------------------------------------------- leer

export const PASOS_CON_CONTACTO = [T.olvide, T.escribenos, T.teEnviaremos, T.conEse];
export const PASOS_SIN_CONTACTO = [T.olvide, T.escribele, T.teEnviaremos, T.conEse];

/** Los pasos en su orden, y debajo lo del chip y las ventas. */
export function sonLosPasos(pasos: string[]) {
  const [titulo, ...numerados] = pasos;
  diceEnOrden(titulo!, ...numerados.flatMap((paso, i) => [`${i + 1}.`, paso]));
  diceEnOrden(T.tengoCodigo, T.perdisteElChip, T.noSePierden);
}

const OPCION = new RegExp(`^${T.cerrarOtros}`);
export const opcionesDeCerrar = () => screen.queryAllByRole('checkbox', { name: OPCION });
export const opcionDeCerrar = () =>
  waitFor(() => {
    const halladas = opcionesDeCerrar();
    if (halladas.length !== 1) {
      throw new Error(`Se ven ${halladas.length} casillas «${T.cerrarOtros}», no 1`);
    }
    return halladas[0]!;
  });
/** Si está marcada, y que lo diga siempre: también apagada. */
export async function estaMarcada(): Promise<boolean> {
  const { props } = await opcionDeCerrar();
  const estado = (props.accessibilityState ?? {}) as { checked?: unknown };
  expect(typeof (estado.checked ?? props['aria-checked'])).toBe('boolean');
  return marcada({ props } as TestInstance);
}

/** Lo que se ve en esa casilla; vacía, `''`. */
export async function valorDe(casilla: string): Promise<string> {
  const { value } = (await campo(casilla)).props as { value?: string };
  return value ?? '';
}

const sinEspacios = (texto: string) => texto.replace(/[\s-]/g, '');

/** En qué casillas está, también en las pantallas de atrás. */
export const enCasillas = (secreto: string) =>
  (screen.root?.queryAll(({ type }) => type === 'TextInput') ?? [])
    .filter((e) =>
      [e.props.value, e.props.defaultValue].some((v) =>
        sinEspacios(String(v ?? '')).includes(secreto),
      ),
    )
    .map((e) => `casilla «${String(e.props.accessibilityLabel)}»`);

type App = { getPathnameWithParams(): string; getRouterState(): unknown };

/** Lo que deja huella: el almacén, los archivos, la dirección, el historial y la consola. */
export function huellasDe(app: App, secreto: string): string[] {
  const lugares: [string, string[]][] = [
    ['almacén', [...almacenado, ...almacen.values()]],
    ['archivos', recibido],
    ['consola', registrado()],
    ['dirección', [decodeURIComponent(app.getPathnameWithParams())]],
    ['historial', [JSON.stringify(app.getRouterState())]],
  ];
  return lugares.flatMap(([lugar, textos]) =>
    textos.filter((t) => sinEspacios(t).includes(secreto)).map((t) => `${lugar}: ${t}`),
  );
}

/** Ni guardado ni a la vista ni en una casilla. */
export const dondeEsta = (app: App, secreto: string): string[] => [
  ...huellasDe(app, secreto),
  ...expuestoEnAlgunLado(secreto),
  ...enCasillas(secreto),
];

/** El título, marcado como título para el lector de pantalla. */
export const tituloEs = (titulo: string) =>
  expect(
    aLaVista().filter((e) => e.props.accessibilityRole === 'header' || e.props.role === 'heading')
      .length > 0 && screen.queryAllByRole('header', { name: titulo }).length,
  ).toBe(1);
