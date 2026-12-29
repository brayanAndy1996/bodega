// CA-17, CA-20 y CA-21 (spec 021): «Olvidó su PIN» (contrato/valores.md, «En el panel» y «El mensaje»;
// docs/diseno 45). El código vive solo en su pantalla. Que nada se salga ni se parta se mira en V1, con un
// navegador de verdad: aquí la página no tiene medidas.
import { screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { mensajeDelPanel } from '../../../app/src/acceso/tests/mensaje-del-panel';
import {
  abrir,
  adelante,
  atras,
  avisa,
  boton,
  casilla,
  conBodegas,
  entrar,
  estaEnBodegas,
  estaEnIngreso,
  fila,
  hayBoton,
  medir,
  MINUTO,
  noSeLee,
  pagina,
  pasar,
  prepararPanel,
  seApago,
  seLee,
  SEGUNDO,
  servidor,
  seUsaConTeclado,
  sigueEnElPanel,
  sinCodigoALaVista,
  TAMANOS,
  tocar,
  tocarDosVeces,
  verBodega,
} from './apoyo';
import { MENSAJE, NANDU, ROSITA, SOL } from './datos';
import { error } from './servidor';

prepararPanel();

const COMPROBE = 'Ya comprobé las dos cosas';
const DUDA = 'No sabemos si se creó. Toca «Crear código» otra vez: el de antes dejará de servir.';
const A_MANO = 'Cópialo a mano, del recuadro.';
const DEL_CODIGO = ['Código para', 'Copiar mensaje', 'Abrir su WhatsApp', 'Sirve una vez.'];
const CODIGO = '1234 5678 9012';

afterEach(() => {
  Reflect.deleteProperty(navigator, 'clipboard');
});
/** El portapapeles de la computadora; sin `escribe`, uno que funciona. */
function conPortapapeles(escribe: (texto: string) => Promise<void> = () => Promise.resolve()) {
  const writeText = vi.fn(escribe);
  Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText } });
  return () => writeText.mock.calls.map(([texto]) => texto);
}

async function enOlvido(nombre = ROSITA.nombre) {
  await abrir();
  await entrar();
  await verBodega(nombre);
  await tocar(boton('Olvidó su PIN'));
}
async function conCodigo(nombre = ROSITA.nombre) {
  await enOlvido(nombre);
  await tocar(casilla(COMPROBE));
  await tocar(boton('Crear código'));
}
/** Como estaba antes de tocar «Olvidó su PIN». */
function estaEnLaBodega() {
  seLee('Pagos anotados', 'Registrada el 22/12/2026');
  expect(hayBoton('Olvidó su PIN')).toBe(true);
  noSeLee(...DEL_CODIGO, COMPROBE);
  sinCodigoALaVista();
}

describe.each(TAMANOS)('CA-17 y CA-21 · a $ancho × $alto', (tamano) => {
  beforeEach(() => medir(tamano));

  it('qué comprobar, y «Crear código» se enciende solo al marcarlo', async () => {
    await enOlvido();
    expect(screen.getByRole('heading', { name: 'Olvidó su PIN' })).toBeTruthy();
    seLee(
      'Bodega Rosita',
      '900 000 001 · Registrada el 22/12/2026',
      'Antes de crear el código, comprueba que es el dueño:',
      'Te escribió por WhatsApp desde 900 000 001. Si fue desde otro número, no sigas.',
      'Te dijo el nombre de su bodega y más o menos cuándo la registró.',
      'Su PIN y sus celulares siguen igual hasta que use el código. Si le creas otro, el anterior deja de servir.',
      '¿Dice que no creó esta bodega? No le des un código: vería datos de otra persona. Usa «Liberar número».',
    );
    noSeLee(...DEL_CODIGO);
    const comprobe = screen.getByRole<HTMLInputElement>('checkbox', { name: COMPROBE });
    expect(comprobe.checked).toBe(false);
    seApago('Crear código');
    await tocar(boton('Crear código'));
    expect(servidor.de('crear_codigo')).toEqual([]);
    await tocar(comprobe);
    expect(comprobe.checked).toBe(true);
    expect((boton('Crear código') as HTMLButtonElement).disabled).toBe(false);
    await tocar(comprobe);
    seApago('Crear código');
    seUsaConTeclado();
  });

  it('el código, hasta cuándo sirve, el mensaje y los tres botones', async () => {
    await conCodigo();
    expect(servidor.de('crear_codigo')).toHaveLength(1);
    avisa(CODIGO);
    seLee(
      'Código para 900 000 001',
      'Vence el 29/12/2026, 10:40. Sirve una vez.',
      'Pega el mensaje en ese chat y en ningún otro. Al salir de aquí no se vuelve a mostrar.',
    );
    expect(hayBoton('Copiar mensaje')).toBe(true);
    expect(hayBoton('Listo')).toBe(true);
    noSeLee(COMPROBE, 'Copiado', A_MANO, DUDA);
    expect(hayBoton('Crear código')).toBe(false);
    // El mensaje se lee entero en un recuadro.
    const junto = (texto: string) => texto.replace(/\s/g, '');
    expect(junto(pagina())).toContain(junto(mensajeDelPanel()));
    seUsaConTeclado();
  });

  it('«Cancelar» vuelve a la bodega sin crear nada', async () => {
    await enOlvido();
    await tocar(casilla(COMPROBE));
    await tocar(boton('Cancelar'));
    estaEnLaBodega();
    expect(servidor.de('crear_codigo')).toEqual([]);
    // Lo marcado no queda para la próxima.
    await tocar(boton('Olvidó su PIN'));
    expect(casilla(COMPROBE).checked).toBe(false);
    seApago('Crear código');
  });
});

describe('CA-17 · crear el código', () => {
  it('mientras espera dice «Creando…», y dos toques son un pedido', async () => {
    await enOlvido();
    await tocar(casilla(COMPROBE));
    const tarde = servidor.retener('crear_codigo');
    await tocarDosVeces(boton('Crear código'));
    seApago('Creando…');
    expect(hayBoton('Crear código')).toBe(false);
    tarde.soltar();
    await pasar();
    expect(servidor.de('crear_codigo')).toHaveLength(1);
    seLee(CODIGO);
  });

  it('el vencimiento es el que da el servidor, en la hora de Lima', async () => {
    // Las 00:05 del 1 de enero en Lima.
    servidor.vence = Date.UTC(2027, 0, 1, 5, 5);
    const copiado = conPortapapeles();
    await conCodigo();
    seLee('Vence el 01/01/2027, 00:05. Sirve una vez.');
    await tocar(boton('Copiar mensaje'));
    expect(copiado()).toEqual([mensajeDelPanel(CODIGO, '01/01/2027, 00:05')]);
  });

  it('uno que empieza en cero se ve y se copia entero', async () => {
    servidor.codigos.push('999999999999', '888888888888');
    const copiado = conPortapapeles();
    await conCodigo();
    seLee('0012 3456 7890');
    await tocar(boton('Copiar mensaje'));
    expect(copiado()).toEqual([mensajeDelPanel('0012 3456 7890')]);
  });

  it('se puede crear en una bodega con pagos, en cualquier estado', async () => {
    await conCodigo(SOL.nombre);
    seLee('Código para 900 000 004', CODIGO);
  });

  it.each([
    ['se creó y la respuesta se perdió', 'se_pierde'],
    ['no llegó al servidor', 'no_llega'],
    [
      'contesta otra cosa',
      () => new Response('{"codigo":"1234"}', { status: 201, headers: { 'content-type': 'application/json' } }),
    ],
  ] as const)('sin respuesta (%s) lo dice, y otra vez crea uno nuevo', async (_, falla) => {
    await enOlvido();
    await tocar(casilla(COMPROBE));
    servidor.fallar('crear_codigo', falla);
    await tocar(boton('Crear código'));
    avisa(DUDA);
    noSeLee(...DEL_CODIGO);
    // Sola no se repite.
    await pasar(30 * SEGUNDO);
    expect(servidor.de('crear_codigo')).toHaveLength(1);
    servidor.arreglar('crear_codigo');
    await tocar(boton('Crear código'));
    noSeLee(DUDA);
    // Tras perderse el primero, vale el segundo.
    seLee(falla === 'se_pierde' ? '2222 3333 4444' : CODIGO);
    if (falla === 'se_pierde') noSeLee(CODIGO);
  });

  it('si no contesta nunca, lo dice a los 10 segundos', async () => {
    await enOlvido();
    await tocar(casilla(COMPROBE));
    servidor.fallar('crear_codigo', 'cuelga');
    await tocar(boton('Crear código'));
    await pasar(9 * SEGUNDO);
    seApago('Creando…');
    await pasar(2 * SEGUNDO);
    avisa(DUDA);
    expect((boton('Crear código') as HTMLButtonElement).disabled).toBe(false);
  });

  it('tras un 503 tampoco se sabe: lo dice, y se puede repetir', async () => {
    await enOlvido();
    await tocar(casilla(COMPROBE));
    servidor.contestar('crear_codigo', error(503, 'no_disponible'));
    await tocar(boton('Crear código'));
    avisa(DUDA);
    noSeLee(...DEL_CODIGO, 'Creando…', MENSAJE.no_disponible);
    servidor.arreglar('crear_codigo');
    await tocar(boton('Crear código'));
    seLee(CODIGO);
  });

  // Como en «Ingreso»: minutos y, desde 2 horas, horas; siempre hacia arriba.
  it.each([
    [18_000, '5 horas'],
    [86_400, '24 horas'],
    [7500, '3 horas'],
    [7000, '117 minutos'],
    [30, '1 minuto'],
  ])('con 20 códigos hoy y una espera de %i segundos: el mensaje y, debajo, «%s»', async (segundos, cuanto) => {
    await enOlvido();
    await tocar(casilla(COMPROBE));
    servidor.contestar('crear_codigo', error(429, 'demasiados_codigos', { espera_segundos: segundos }));
    await tocar(boton('Crear código'));
    avisa(MENSAJE.demasiados_codigos);
    expect(pagina()).toMatch(
      new RegExp(`${MENSAJE.demasiados_codigos} ?Prueba otra vez en ${cuanto}\\.`),
    );
    noSeLee(...DEL_CODIGO, DUDA);
  });

  it('si el 429 no dice cuánto falta, solo el mensaje; y al salir y volver ya no está', async () => {
    await enOlvido();
    await tocar(casilla(COMPROBE));
    servidor.contestar('crear_codigo', error(429, 'demasiados_codigos'));
    await tocar(boton('Crear código'));
    avisa(MENSAJE.demasiados_codigos);
    noSeLee('Prueba otra vez en', 'NaN', 'undefined');
    await tocar(boton('Cancelar'));
    await tocar(boton('Olvidó su PIN'));
    noSeLee(MENSAJE.demasiados_codigos);
  });

  it('si en otra pestaña liberaron el número: lo dice, y trae la bodega de ahora', async () => {
    await enOlvido();
    await tocar(casilla(COMPROBE));
    servidor.liberarDesdeOtraPestana(ROSITA.id);
    await tocar(boton('Crear código'));
    avisa(MENSAJE.bodega_sin_dueno);
    noSeLee(...DEL_CODIGO);
    if (hayBoton('Cancelar')) await tocar(boton('Cancelar'));
    seLee('Sin celular: su número se liberó.');
    expect(hayBoton('Olvidó su PIN')).toBe(false);
  });

  it('un nombre que intenta ejecutarse se lee tal cual', async () => {
    const nombre = '<img src=x onerror=alert(1)>';
    conBodegas([{ ...ROSITA, nombre }]);
    await enOlvido(nombre);
    seLee(nombre, COMPROBE);
    expect(document.querySelectorAll('img[src=x], [onerror]')).toHaveLength(0);
  });
});

describe('CA-17 · copiar el mensaje y abrir su WhatsApp', () => {
  it('copia el mensaje exacto al tocar, y no antes', async () => {
    const copiado = conPortapapeles();
    await conCodigo();
    expect(copiado()).toEqual([]);
    await tocar(boton('Copiar mensaje'));
    expect(copiado()).toEqual([mensajeDelPanel()]);
    seLee('Copiado');
    noSeLee(A_MANO);
    // El código sigue a la vista, por si hace falta otra vez.
    seLee(CODIGO);
  });

  it('no dice «Copiado» hasta que se copió', async () => {
    let listo = () => {};
    conPortapapeles(() => new Promise((copiar) => (listo = copiar)));
    await conCodigo();
    await tocar(boton('Copiar mensaje'));
    noSeLee('Copiado');
    listo();
    await pasar();
    seLee('Copiado');
  });

  it.each<[string, () => unknown]>([
    ['el navegador no deja', () => conPortapapeles(() => Promise.reject(new Error('NotAllowed')))],
    ['no hay portapapeles', () => {}],
  ])('si %s, dice que se copie a mano', async (_, preparar) => {
    preparar();
    await conCodigo();
    await tocar(boton('Copiar mensaje'));
    avisa(A_MANO);
    noSeLee('Copiado');
    seLee(CODIGO);
  });

  it('a mano sale lo mismo: el código del recuadro lleva espacios comunes', async () => {
    await conCodigo();
    const recuadros = [...document.querySelectorAll('*')].filter((e) =>
      ((e as HTMLTextAreaElement).value ?? e.textContent ?? '').includes('No se lo des a nadie.'),
    );
    const recuadro = recuadros.at(-1)!;
    // Si va por renglones, cada uno en su elemento, el del código está al lado.
    const texto = (e: Element) => (e as HTMLTextAreaElement).value ?? e.textContent ?? '';
    const todo = texto(recuadro).includes('Hola.') ? recuadro : recuadro.parentElement!;
    expect(texto(todo)).toContain('Hola. Este es tu código');
    expect(texto(todo)).toContain(CODIGO);
  });

  it('el enlace va al número del servidor, en otra pestaña y sin el código', async () => {
    await conCodigo();
    const enlace = screen.getByRole<HTMLAnchorElement>('link', { name: 'Abrir su WhatsApp' });
    expect(enlace.getAttribute('href')).toBe('https://wa.me/51900000001');
    expect(enlace.target).toBe('_blank');
    expect(enlace.rel.split(' ').sort()).toEqual(['noopener', 'noreferrer']);
  });
});

// En cada prueba, además, `apoyo` mira que ningún código quede en la dirección, el historial, lo guardado, el
// título ni la consola.
describe('CA-20 · el código se va', () => {
  it('con «Listo», y no vuelve al abrir otra vez', async () => {
    await conCodigo();
    await tocar(boton('Listo'));
    estaEnLaBodega();
    await tocar(boton('Olvidó su PIN'));
    sinCodigoALaVista();
    noSeLee(...DEL_CODIGO);
    expect(casilla(COMPROBE).checked).toBe(false);
  });

  it('con «Atrás» y «Adelante»', async () => {
    await conCodigo();
    await atras();
    sigueEnElPanel();
    estaEnBodegas();
    sinCodigoALaVista();
    await adelante();
    sinCodigoALaVista();
    noSeLee(...DEL_CODIGO);
    if (!hayBoton('Volver')) await tocar(fila(ROSITA.nombre));
    sinCodigoALaVista();
  });

  it('al recargar', async () => {
    await conCodigo();
    await abrir();
    estaEnIngreso();
    sinCodigoALaVista();
    await atras();
    await adelante();
    sinCodigoALaVista();
    await entrar();
    await verBodega(ROSITA.nombre);
    estaEnLaBodega();
  });

  it.each([true, false])('a los 30 minutos, con internet: %s', async (hay) => {
    await conCodigo();
    if (!hay) servidor.caer();
    await pasar(30 * MINUTO - 5 * SEGUNDO);
    seLee(CODIGO);
    await pasar(6 * SEGUNDO);
    estaEnIngreso();
    sinCodigoALaVista();
    servidor.levantar();
    await entrar();
    await adelante();
    sinCodigoALaVista();
  });

  it('si la sesión se cerró en otro lado, al crearlo se va a «Ingreso»', async () => {
    await enOlvido();
    await tocar(casilla(COMPROBE));
    servidor.cerrarSesiones();
    await tocar(boton('Crear código'));
    avisa(MENSAJE.sesion_cerrada);
    estaEnIngreso();
  });

  it('el que llega tarde no se ve en la lista, ni en otra bodega', async () => {
    await enOlvido();
    await tocar(casilla(COMPROBE));
    const tarde = servidor.retener('crear_codigo');
    await tocar(boton('Crear código'));
    await atras();
    estaEnBodegas();
    await tocar(fila(NANDU.nombre));
    await tocar(boton('Olvidó su PIN'));
    tarde.soltar();
    await pasar();
    expect(servidor.codigos).toHaveLength(1);
    sinCodigoALaVista();
    seLee(NANDU.nombre);
    noSeLee(...DEL_CODIGO);
    seApago('Crear código');
  });

  it('ni en la sesión siguiente', async () => {
    await enOlvido();
    await tocar(casilla(COMPROBE));
    const tarde = servidor.retener('crear_codigo');
    await tocar(boton('Crear código'));
    await atras();
    await tocar(boton('Salir'));
    await entrar();
    await verBodega(ROSITA.nombre);
    tarde.soltar();
    await pasar();
    expect(servidor.codigos).toHaveLength(1);
    estaEnLaBodega();
  });
});
