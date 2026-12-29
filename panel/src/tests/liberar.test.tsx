// CA-17 y CA-21 (spec 021): los dos botones nuevos de «Bodega», «¿Liberar…?» y una bodega sin dueño
// (contrato/valores.md, «En el panel»; docs/diseno 41b y 46).
import { beforeEach, describe, expect, it } from 'vitest';

import {
  abrir,
  abrirFormulario,
  atras,
  avisa,
  boton,
  casilla,
  conBodegas,
  dice,
  entrar,
  estaEnBodegas,
  estaEnIngreso,
  fila,
  hayBoton,
  llenarActivacion,
  medir,
  noSeLee,
  pagina,
  pagos,
  pasar,
  prepararPanel,
  seApago,
  seLee,
  SEGUNDO,
  servidor,
  seUsaConTeclado,
  TAMANOS,
  tecladoEn,
  tocar,
  tocarDosVeces,
  verBodega,
} from './apoyo';
import { idDePago, MENSAJE, NANDU, ROSITA } from './datos';
import { error } from './servidor';

prepararPanel();

const PREGUNTA = '¿Liberar 900 000 001?';
const EXPLICA =
  'Hazlo solo si te escribieron desde ese número y dicen que no crearon esta bodega. Quien la usa ya no podrá entrar. Sus datos se guardan, pero nadie los verá. No se puede deshacer.';
const ME_ESCRIBIERON = 'Me escribieron desde 900 000 001';
const DUDA = 'No sabemos si se liberó. Toca «Sí, liberar» otra vez.';
const LISTO = 'Listo. 900 000 001 ya puede crear su bodega.';
const SIN_DUENO = 'Sin celular: su número se liberó.';
const LOS_TRES = ['Activar o ampliar', 'Olvidó su PIN', 'Liberar número'];

const libre = () => servidor.bodega(ROSITA.id).bodega.celular === null;

async function enBodega(nombre = ROSITA.nombre) {
  await abrir();
  await entrar();
  await verBodega(nombre);
}
async function preguntando() {
  await enBodega();
  await tocar(boton('Liberar número'));
}
async function porLiberar() {
  await preguntando();
  await tocar(casilla(ME_ESCRIBIERON));
}
/** La bodega liberada: sin número, y sin nada que hacer con ella. */
function estaSinDueno() {
  seLee('Bodega Rosita', SIN_DUENO, 'Negocio', 'Registrada el 22/12/2026', 'Pagos anotados');
  for (const nombre of LOS_TRES) expect(hayBoton(nombre), nombre).toBe(false);
  noSeLee(PREGUNTA, '900 000 001 · Negocio');
}

describe.each(TAMANOS)('CA-17 y CA-21 · a $ancho × $alto', (tamano) => {
  beforeEach(() => medir(tamano));

  it('sin pagos están los tres botones, en ese orden', async () => {
    await enBodega();
    const botones = [...document.querySelectorAll('button')].map((b) => dice(b));
    expect(botones.filter((nombre) => LOS_TRES.includes(nombre))).toEqual(LOS_TRES);
    seUsaConTeclado();
  });

  it('la pregunta, y «Sí, liberar» se enciende solo al marcar', async () => {
    await preguntando();
    seLee(PREGUNTA, EXPLICA);
    expect(casilla(ME_ESCRIBIERON).checked).toBe(false);
    seApago('Sí, liberar');
    await tocar(boton('Sí, liberar'));
    expect(servidor.de('liberar')).toEqual([]);
    await tocar(casilla(ME_ESCRIBIERON));
    expect((boton('Sí, liberar') as HTMLButtonElement).disabled).toBe(false);
    await tocar(casilla(ME_ESCRIBIERON));
    seApago('Sí, liberar');
    seUsaConTeclado();
  });

  it('«Sí, liberar»: lo dice, el teclado queda en el aviso, y la bodega queda sin dueño', async () => {
    await porLiberar();
    await tocar(boton('Sí, liberar'));
    expect(servidor.de('liberar')).toHaveLength(1);
    avisa(LISTO);
    tecladoEn(LISTO);
    estaSinDueno();
    seLee('Todavía no hay pagos.');
    // El número solo queda en el aviso.
    expect(pagina().split('900 000 001')).toHaveLength(2);
  });

  it('en «Bodegas» su fila dice «Sin celular»', async () => {
    conBodegas([{ ...ROSITA, celular: null }, NANDU]);
    await abrir();
    await entrar();
    await tocar(boton('Todas'));
    expect(dice(fila('Bodega Rosita'))).toMatch(/Sin celular.*Negocio.*Prueba hasta el 06\/01\/2027/);
    expect(dice(fila(NANDU.nombre))).not.toContain('Sin celular');
    expect(dice(fila(NANDU.nombre))).toContain('900 000 002');
    await tocar(fila('Bodega Rosita'));
    estaSinDueno();
  });
});

describe('CA-17 · cuándo está «Liberar número»', () => {
  it('con un pago, no; «Olvidó su PIN» sí', async () => {
    servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(1));
    await enBodega();
    expect(pagos()).toHaveLength(1);
    expect(hayBoton('Liberar número')).toBe(false);
    expect(hayBoton('Olvidó su PIN')).toBe(true);
  });

  it('con uno deshecho, tampoco', async () => {
    servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(1));
    servidor.deshacerDesdeOtraPestana(ROSITA.id);
    await enBodega();
    seLee('Deshecho');
    expect(hayBoton('Liberar número')).toBe(false);
    expect(hayBoton('Olvidó su PIN')).toBe(true);
  });

  it('se va al anotar el primero', async () => {
    await abrirFormulario();
    await llenarActivacion('Básico', 1, '30');
    await tocar(boton('Sí, activar'));
    seLee('Listo. Pagado hasta el 06/02/2027.');
    expect(hayBoton('Liberar número')).toBe(false);
    expect(hayBoton('Olvidó su PIN')).toBe(true);
  });
});

describe('CA-21 · la pregunta de liberar', () => {
  it('«No» no libera nada, y lo marcado no queda', async () => {
    await porLiberar();
    await tocar(boton('No'));
    noSeLee(PREGUNTA);
    expect(servidor.de('liberar')).toEqual([]);
    seLee('900 000 001 · Negocio');
    await tocar(boton('Liberar número'));
    expect(casilla(ME_ESCRIBIERON).checked).toBe(false);
    seApago('Sí, liberar');
  });

  it('al abrirse, el teclado no está en «Sí, liberar»', async () => {
    await preguntando();
    const enfocado = document.activeElement!;
    expect(enfocado.closest('dialog, [role=alertdialog], [role=dialog]')).toBeTruthy();
    expect(dice(enfocado as HTMLElement)).not.toBe('Sí, liberar');
  });

  it('dos toques seguidos son un pedido', async () => {
    await porLiberar();
    await tocarDosVeces(boton('Sí, liberar'));
    expect(servidor.de('liberar')).toHaveLength(1);
    estaSinDueno();
  });

  it.each([
    ['se liberó y la respuesta se perdió', 'se_pierde'],
    ['no llegó al servidor', 'no_llega'],
    ['no contesta nunca', 'cuelga'],
    [
      'contesta otra cosa',
      () => new Response('{"bodega":null}', { headers: { 'content-type': 'application/json' } }),
    ],
  ] as const)('sin respuesta (%s): lo dice, y se toca otra vez', async (_, falla) => {
    await porLiberar();
    servidor.fallar('liberar', falla);
    await tocar(boton('Sí, liberar'));
    await pasar(11 * SEGUNDO);
    avisa(DUDA);
    noSeLee('Listo.');
    expect(servidor.de('liberar')).toHaveLength(1);
    servidor.arreglar('liberar');
    await tocar(boton('Sí, liberar'));
    expect(servidor.de('liberar')).toHaveLength(2);
    avisa(LISTO);
    noSeLee(DUDA);
    estaSinDueno();
  });

  it('con la duda, «No» trae la bodega de ahora: ahí se ve si se liberó', async () => {
    await porLiberar();
    servidor.fallar('liberar', 'se_pierde');
    await tocar(boton('Sí, liberar'));
    avisa(DUDA);
    await tocar(boton('No'));
    expect(libre()).toBe(true);
    estaSinDueno();
  });

  it('si en otra pestaña anotaron un pago: no se libera, lo dice y trae la de ahora', async () => {
    await porLiberar();
    servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(1));
    await tocar(boton('Sí, liberar'));
    avisa(MENSAJE.bodega_activada);
    expect(libre()).toBe(false);
    noSeLee(PREGUNTA, DUDA, 'Listo.');
    expect(pagos()).toHaveLength(1);
    expect(hayBoton('Liberar número')).toBe(false);
  });

  // El mismo código de error que en «Olvidó su PIN», con otro mensaje: vale el del servidor.
  const VEINTE = 'Hoy se liberaron 20 números. Por seguridad, hay que esperar.';
  it.each([
    [18_000, '5 horas'],
    [86_400, '24 horas'],
    [7500, '3 horas'],
    [7000, '117 minutos'],
    [30, '1 minuto'],
  ])('con 20 liberados hoy y una espera de %i segundos: el mensaje y, debajo, «%s»', async (segundos, cuanto) => {
    await porLiberar();
    servidor.contestar(
      'liberar',
      error(429, 'demasiados_codigos', { mensaje: VEINTE, espera_segundos: segundos }),
    );
    await tocar(boton('Sí, liberar'));
    // Se lee en la pregunta, que sigue abierta.
    seLee(PREGUNTA);
    avisa(VEINTE);
    expect(pagina()).toMatch(new RegExp(`${VEINTE} ?Prueba otra vez en ${cuanto}\\.`));
    noSeLee(DUDA, 'Listo.');
    expect(libre()).toBe(false);
    await tocar(boton('No'));
    noSeLee(PREGUNTA, VEINTE, 'Prueba otra vez en');
    seLee('900 000 001 · Negocio');
  });

  it('si el 429 no dice cuánto falta, solo el mensaje', async () => {
    await porLiberar();
    servidor.contestar('liberar', error(429, 'demasiados_codigos', { mensaje: VEINTE }));
    await tocar(boton('Sí, liberar'));
    seLee(PREGUNTA);
    avisa(VEINTE);
    noSeLee('Prueba otra vez en', 'NaN', 'undefined');
  });

  it('una que ya no está dice el mensaje', async () => {
    await porLiberar();
    servidor.contestar('liberar', error(404, 'bodega_no_existe'));
    await tocar(boton('Sí, liberar'));
    seLee(MENSAJE.bodega_no_existe);
    noSeLee('Listo.');
  });

  it('con la sesión cerrada en otro lado va a «Ingreso»', async () => {
    await porLiberar();
    servidor.cerrarSesiones();
    await tocar(boton('Sí, liberar'));
    avisa(MENSAJE.sesion_cerrada);
    estaEnIngreso();
    expect(libre()).toBe(false);
  });

  it('la respuesta que llega tarde no saca de la lista, y ahí se ve liberada', async () => {
    await porLiberar();
    const tarde = servidor.retener('liberar');
    await tocar(boton('Sí, liberar'));
    await atras();
    estaEnBodegas();
    tarde.soltar();
    await pasar();
    estaEnBodegas();
    noSeLee('Listo.', PREGUNTA);
    await tocar(boton('Solo ver'));
    await tocar(boton('Todas'));
    expect(dice(fila('Bodega Rosita'))).toContain('Sin celular');
  });
});

describe('CA-17 · activar una que se liberó mientras tanto', () => {
  it('no se anota el pago: lo dice, y trae la bodega de ahora', async () => {
    await abrirFormulario();
    await llenarActivacion('Básico', 1, '30');
    servidor.liberarDesdeOtraPestana(ROSITA.id);
    await tocar(boton('Sí, activar'));
    avisa(MENSAJE.bodega_sin_dueno);
    // Como todo 409 (020): se cierra el formulario.
    noSeLee('¿Qué plan?', 'Listo.');
    estaSinDueno();
    expect(servidor.pagosDe(ROSITA.id)).toHaveLength(0);
  });
});
