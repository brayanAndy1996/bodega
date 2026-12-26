// «Celulares con tu cuenta» (spec 013, CA-18, CA-19, CA-20 y CA-25; contrato/valores.md, «Textos en la
// app»; docs/diseno 18e y 32). Las medidas están en `medidas-celulares.test.tsx`.
import { act, screen } from 'expo-router/testing-library';
import { BackHandler } from 'react-native';

import { cerrarApp } from '../productos/tests/catalogo';
import { colorDe, nombreLeido, ROJO } from '../productos/tests/stock';
import tokens from '../../../docs/diseno/tokens.json';
import { desdeAbajo } from '../ventas/tests/alturas';
import { diceEnOrden, hayBoton, noDice, toqueSeco } from '../ventas/tests/anular';
import { boton, botones, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { apagado, conSenal } from '../ventas/tests/sin-senal';
import { irA } from '../ventas/tests/ventas';
import {
  aLaVista,
  avanzar,
  avisos,
  conEspacioComun,
  error,
  expuestoEnAlgunLado,
  fallas,
  MENSAJE,
  ocupados,
  prepararCelular,
  tocable,
  TOKEN,
} from './tests/apoyo';
import { EL_23, ESTE, LLENA, MOTO, REDMI, SOLO_DEL_SERVIDOR, TRES } from './tests/celulares';
import {
  alVolverArriba,
  cerrarA,
  enCelulares,
  horasPartidas,
  preguntando,
  seCierran,
  TEXTO_013 as T,
} from './tests/pantallas-celulares';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
});
afterEach(async () => {
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const R = 'Redmi 23053RN02A';
const cierres = () => servidor.de('cerrar_celular').map((p) => p.ruta.split('/').pop());
/** Cómo se oye cada cosa de la pantalla que tiene su propio nombre. */
const seOye = () => aLaVista().map(nombreLeido);

describe('CA-18 · la lista', () => {
  it('se llega desde Ajustes, y «Volver» regresa', async () => {
    const app = await enCelulares(servidor, TRES, '/ajustes');
    await seLee(T.titulo, T.mira);
    diceEnOrden('Cambiar mi PIN', T.titulo, 'Salir');
    await pulsar(T.titulo);
    expect(app.getPathname()).toBe('/celulares');
    await seLee(T.abiertos(3));
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/ajustes');
  });

  it('con tres: cuántos hay y, de cada uno, cuándo se usó y cuándo entró', async () => {
    await enCelulares(servidor);
    diceEnOrden(
      T.titulo, T.abiertos(3),
      'Samsung SM-A145M', T.este,
      R, 'Se usó ayer, 6:15 p. m.', 'Entró el 2 de diciembre',
      'Motorola moto g54', 'Se usó ayer, 1:30 p. m.', 'Entró ayer',
    );
    noDice(T.cierraUno, T.unoALaVez);
    expect(horasPartidas()).toEqual([]);
  });

  it('este va primero, en verde y sin botón; los demás, con el suyo en rojo', async () => {
    await enCelulares(servidor, [MOTO, REDMI, ESTE]);
    expect(seCierran()).toEqual([R, 'Motorola moto g54']);
    expect(colorDe(T.este)).toBe(tokens.color.verde);
    expect(hayBoton(cerrarA('Samsung SM-A145M'))).toBe(false);
  });

  it('el lector de pantalla oye cada fila entera', async () => {
    await enCelulares(servidor);
    expect(seOye()).toContain('Redmi 23053RN02A, se usó ayer, 6:15 p. m.');
    expect(seOye()).toContain('Motorola moto g54, se usó ayer, 1:30 p. m.');
    expect(seOye().some((n) => /^Samsung SM-A145M, este celular/i.test(n))).toBe(true);
  });

  it('llena: para entrar en otro hay que cerrar uno; el que no dice su modelo, «Celular sin nombre»', async () => {
    await enCelulares(servidor, LLENA);
    diceEnOrden(
      T.abiertos(5), T.cierraUno, 'OPPO A17', 'Celular sin nombre',
      'Se usó el 20 de diciembre, 4:40 p. m.', 'Entró el 8 de noviembre',
    );
    expect(horasPartidas()).toEqual([]);
    expect(seCierran()).toEqual([R, 'Motorola moto g54', 'OPPO A17', 'Celular sin nombre']);
  });

  it('solo este: nada que cerrar', async () => {
    await enCelulares(servidor, [ESTE]);
    diceEnOrden(T.abiertos(1), 'Samsung SM-A145M', T.este);
    expect(seCierran()).toEqual([]);
  });

  it('con tope de 1: que al entrar en otro este se cierra, y ninguna cuenta', async () => {
    servidor.tope = 1;
    await enCelulares(servidor, [ESTE]);
    diceEnOrden(T.unoALaVez, 'Samsung SM-A145M', T.este);
    expect(leido()).not.toMatch(/de \d celulares abiertos/);
    expect(seCierran()).toEqual([]);
  });

  it('un nombre larguísimo ocupa hasta dos renglones y se cierra igual', async () => {
    const modelo = 'M'.repeat(40);
    await enCelulares(servidor, [ESTE, { ...REDMI, modelo }]);
    const renglones = aLaVista().filter(
      (e) => e.type === 'Text' && e.children.length === 1 && e.children[0] === modelo,
    );
    expect(renglones.map((e) => e.props.numberOfLines as unknown)).toEqual([2]);
    await preguntando(modelo);
    await pulsar(T.si);
    await seLee(T.quedo(modelo));
  });

  it('CA-25 · quien viene de la app anterior sigue adentro y sale como «Celular sin nombre»', async () => {
    servidor.celulares = [{ ...ESTE, modelo: null }, REDMI];
    // Con el `catalogo.db` y el `ventas.db` que dejaba una app anterior.
    const app = await conSenal(servidor, EL_23, { conexion: { contacto: EL_23 - 60_000 } });
    expect(app.getPathname()).toBe('/inicio');
    await pulsar('Ajustes');
    await pulsar(T.titulo);
    await seLee(T.abiertos(2));
    diceEnOrden('Celular sin nombre', T.este, R);
    expect(servidor.de('ingresar')).toEqual([]);
  });
});

describe('CA-19 · cerrar uno', () => {
  it('pregunta antes, con el nombre y lo que va a pasar, y «No» no cierra nada', async () => {
    await enCelulares(servidor);
    await pulsar(cerrarA(R));
    await seLee(T.pregunta(R));
    diceEnOrden(T.pregunta(R), T.dejara, T.siLeFaltan, T.si, T.no);
    expect(colorDe(T.si)).toBe(ROJO);
    // «No» va abajo.
    expect(desdeAbajo(await boton(T.no)).hasta).toBeLessThanOrEqual(
      desdeAbajo(await boton(T.si)).desde,
    );
    await avanzar(700);
    await pulsar(T.no);
    noDice(T.pregunta(R));
    expect(cierres()).toEqual([]);
    expect(seCierran()).toEqual([R, 'Motorola moto g54']);
  });

  it('el botón «atrás» del celular quita la pregunta y no la pantalla; mientras cierra, espera', async () => {
    const oyentes: Parameters<typeof BackHandler.addEventListener>[1][] = [];
    jest.spyOn(BackHandler, 'addEventListener').mockImplementation((_, oyente) => {
      oyentes.push(oyente);
      return { remove: () => void oyentes.splice(oyentes.indexOf(oyente), 1) };
    });
    // Contesta quien se puso al final; `false` es que la app lo dejaría pasar y se saldría.
    const atras = () => act(() => [...oyentes].reverse().some((oyente) => oyente({} as never)));
    const app = await enCelulares(servidor);
    await preguntando(R);
    expect(await atras()).toBe(true);
    await avanzar(300);
    noDice(T.pregunta(R));
    expect(app.getPathname()).toBe('/celulares');

    await preguntando(R);
    const soltar = servidor.retener('cerrar_celular');
    await pulsar(T.si);
    await seLee(T.cerrando);
    expect(await atras()).toBe(true);
    await seLee(T.pregunta(R), T.cerrando);
    soltar('normal');
    await avanzar(300);
    await seLee(T.quedo(R));
    expect(cierres()).toEqual([REDMI.id]);
  });

  it('en Android, el lector tampoco alcanza lo que está detrás de la pregunta', async () => {
    await enCelulares(servidor);
    const oculto = () => {
      const detras = { includeHiddenElements: true };
      let algo = screen.getByLabelText(cerrarA('Motorola moto g54'), detras).parent;
      while (algo && algo.props.importantForAccessibility !== 'no-hide-descendants') {
        algo = algo.parent;
      }
      return algo !== null;
    };
    expect(oculto()).toBe(false);
    await preguntando(R);
    expect(oculto()).toBe(true);
    await pulsar(T.no);
    expect(oculto()).toBe(false);
  });

  it('CA-23 · si cerraron este y el celular no puede borrar la sesión, la pregunta se va y se ve por qué', async () => {
    await enCelulares(servidor);
    fallas.borrar.add('sesion');
    await preguntando(R);
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await pulsar(T.si);
    await avanzar(1000);
    noDice(T.pregunta(R), T.cerrando);
    await seLee(MENSAJE.noPudoCerrar);
  });

  it('dos toques en el mismo punto no cierran: «Sí, cerrar» espera 600 milisegundos', async () => {
    await enCelulares(servidor);
    await toqueSeco(await boton(cerrarA(R)));
    await toqueSeco(await boton(T.si));
    await avanzar(580);
    await toqueSeco(await boton(T.si));
    await avanzar(10);
    expect(cierres()).toEqual([]);
    noDice(T.cerrando);
    await avanzar(50);
    await pulsar(T.si);
    expect(cierres()).toEqual([REDMI.id]);
  });

  it('la espera empieza otra vez en cada pregunta', async () => {
    await enCelulares(servidor);
    await preguntando(R);
    await pulsar(T.no);
    await toqueSeco(await boton(cerrarA('Motorola moto g54')));
    await toqueSeco(await boton(T.si));
    await avanzar(300);
    expect(cierres()).toEqual([]);
  });

  it('dos toques en «Sí, cerrar» envían un pedido; mientras, «Cerrando…»', async () => {
    await enCelulares(servidor);
    await preguntando(R);
    const soltar = servidor.retener('cerrar_celular');
    const si = await boton(T.si);
    await toqueSeco(si);
    await toqueSeco(si);
    await avanzar(300);
    await seLee(T.cerrando);
    expect(ocupados()).toContain(T.cerrando);
    expect(cierres()).toEqual([REDMI.id]);
    soltar('normal');
    await avanzar(300);
    await seLee(T.quedo(R));
    expect(cierres()).toEqual([REDMI.id]);
  });

  it('al terminar la fila se va, sale el aviso y ofrece cambiar el PIN', async () => {
    const app = await enCelulares(servidor);
    await preguntando(R);
    const pedidas = servidor.de('ver_celulares').length;
    await pulsar(T.si);
    await seLee(T.quedo(R));
    noDice(T.pregunta(R));
    diceEnOrden(T.quedo(R), T.loPerdiste, 'Cambiar mi PIN', T.abiertos(2), 'Samsung SM-A145M');
    expect(seCierran()).toEqual(['Motorola moto g54']);
    // Vale la lista de la respuesta.
    expect(servidor.de('ver_celulares')).toHaveLength(pedidas);
    await pulsar('Cambiar mi PIN');
    expect(app.getPathname()).toBe('/cambiar-pin');
  });

  it('el aviso dice cuál fue el último que se cerró', async () => {
    await enCelulares(servidor);
    await preguntando(R);
    await pulsar(T.si);
    await seLee(T.quedo(R));
    await preguntando('Motorola moto g54');
    await pulsar(T.si);
    await seLee(T.quedo('Motorola moto g54'), T.abiertos(1));
    noDice(T.quedo(R));
    expect(servidor.celulares).toEqual([ESTE]);
  });

  it.each(['sin_conexion', 'se_pierde'] as const)(
    'sin respuesta (%s) se dice encima de «Sí, cerrar», y repetir sirve',
    async (como) => {
      await enCelulares(servidor);
      await preguntando(R);
      servidor.responder('cerrar_celular', como);
      await pulsar(T.si);
      await seLee(T.sinRespuesta);
      diceEnOrden(T.pregunta(R), T.sinRespuesta, T.si, T.no);
      expect(avisos()).toEqual([T.sinRespuesta]);
      await pulsar(T.si);
      await seLee(T.quedo(R));
      noDice(T.sinRespuesta);
      expect(servidor.celulares).toEqual([ESTE, MOTO]);
    },
  );

  it.each([
    [403, 'solo_dueno', MENSAJE.soloDueno],
    [503, 'no_disponible', MENSAJE.noDisponible],
  ])('con %i, el mensaje del servidor encima de «Sí, cerrar»', async (status, codigo, mensaje) => {
    await enCelulares(servidor);
    await preguntando(R);
    servidor.responder('cerrar_celular', error(status, codigo, mensaje));
    await pulsar(T.si);
    await seLee(mensaje);
    diceEnOrden(T.pregunta(R), mensaje, T.si);
    // Al decir que no y preguntar por otro, ya no está.
    await pulsar(T.no);
    await preguntando('Motorola moto g54');
    noDice(mensaje);
  });

  it('con 404 la pregunta se va, el mensaje sale arriba de la lista y esta se pide otra vez', async () => {
    await enCelulares(servidor);
    await preguntando(R);
    // Ese ya salió, y mientras tanto entró otro.
    servidor.celulares = [ESTE, MOTO];
    servidor.responder('cerrar_celular', error(404, 'celular_no_existe', MENSAJE.celularNoExiste));
    await pulsar(T.si);
    await seLee(MENSAJE.celularNoExiste, T.abiertos(2));
    noDice(T.pregunta(R));
    diceEnOrden(MENSAJE.celularNoExiste, 'Samsung SM-A145M');
    expect(colorDe(MENSAJE.celularNoExiste)).toBe(ROJO);
    expect(seCierran()).toEqual(['Motorola moto g54']);
  });

  it('CA-23 · si cerraron este mientras preguntaba, va a «Ingreso» con el mensaje del servidor', async () => {
    const app = await enCelulares(servidor);
    await preguntando(R);
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await pulsar(T.si);
    await seLee(SOLO_DEL_SERVIDOR);
    expect(app.getPathname()).toBe('/ingreso');
    expect(servidor.celulares).toEqual([REDMI, MOTO]);
  });
});

describe('CA-27 · lo que sale arriba se ve aunque se haya desplazado', () => {
  it.each<[string, string, () => void]>([
    ['el visto de recién cerrado', T.quedo('Celular sin nombre'), () => {}],
    [
      'el mensaje del 404',
      MENSAJE.celularNoExiste,
      () =>
        servidor.responder(
          'cerrar_celular',
          error(404, 'celular_no_existe', MENSAJE.celularNoExiste),
        ),
    ],
  ])('%s', async (_, texto, preparar) => {
    const arriba = alVolverArriba();
    await enCelulares(servidor, LLENA);
    await preguntando('Celular sin nombre');
    preparar();
    arriba.limpiar();
    await pulsar(T.si);
    await seLee(texto);
    await avanzar(500);
    const [aviso] = aLaVista().filter(
      (e) => e.type === 'Text' && conEspacioComun(nombreLeido(e)) === texto,
    );
    expect(arriba.siSeVe(aviso!)).toBe(true);
  });
});

describe('CA-20 · sin internet', () => {
  it('la fila de Ajustes está apagada y dice por qué; se enciende sola', async () => {
    servidor.cortado = true;
    const app = await enCelulares(servidor, TRES, '/ajustes');
    await tocable(T.titulo);
    expect(apagado(T.titulo)).toBe(true);
    diceEnOrden(T.titulo, T.necesita);
    noDice(T.mira);
    await pulsar(T.titulo);
    expect(app.getPathname()).toBe('/ajustes');
    servidor.cortado = false;
    await avanzar(31_000);
    expect(apagado(T.titulo)).toBe(false);
    await seLee(T.mira);
    noDice(T.necesita);
    await pulsar(T.titulo);
    expect(app.getPathname()).toBe('/celulares');
  });

  it('con la lista a la vista los botones se apagan y dice por qué; vuelven solos', async () => {
    await enCelulares(servidor);
    servidor.cortado = true;
    await avanzar(31_000);
    await seLee(T.paraCerrar, T.abiertos(3));
    diceEnOrden(T.paraCerrar, 'Samsung SM-A145M', T.este, R);
    expect(seCierran().map((nombre) => apagado(cerrarA(nombre)))).toEqual([true, true]);
    await pulsar(cerrarA(R));
    noDice(T.pregunta(R));
    servidor.cortado = false;
    await avanzar(31_000);
    noDice(T.paraCerrar);
    expect(seCierran().map((nombre) => apagado(cerrarA(nombre)))).toEqual([false, false]);
    await preguntando(R);
  });

  it('sin la lista dice que la necesita, y al volver se pide sola', async () => {
    servidor.cortado = true;
    await enCelulares(servidor);
    await seLee(T.titulo, T.paraVer);
    expect(leido()).not.toMatch(/celulares abiertos/);
    servidor.cortado = false;
    await avanzar(31_000);
    await seLee(T.abiertos(3));
    noDice(T.paraVer);
  });
});

describe('CA-18 · la lista que no llega', () => {
  it('mientras carga no dice que falló ni inventa una cuenta; se puede volver', async () => {
    servidor.responder('ver_celulares', 'colgado');
    await enCelulares(servidor);
    await seLee(T.titulo);
    expect(leido()).not.toMatch(/celulares abiertos|No hay conexión|Necesitas internet/);
    expect(avisos()).toEqual([]);
    await tocable('Volver');
  });

  it.each([
    ['sin respuesta', 'sin_conexion' as const, MENSAJE.sinConexion],
    ['con un 503', error(503, 'no_disponible', MENSAJE.noDisponible), MENSAJE.noDisponible],
  ])('%s: el mensaje y «Probar de nuevo», que la trae', async (_, respuesta, mensaje) => {
    servidor.responder('ver_celulares', respuesta);
    await enCelulares(servidor);
    await seLee(mensaje);
    expect(botones(/^Cerrar /)).toEqual([]);
    await pulsar('Probar de nuevo');
    await seLee(T.abiertos(3));
    noDice(mensaje);
    expect(hayBoton('Probar de nuevo')).toBe(false);
  });
});
