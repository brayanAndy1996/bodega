// CA-20: recargar, «Salir», un 401 y 30 minutos quietos llevan a «Ingreso», y nada muestra después una
// bodega. En cada prueba, además, `apoyo` mira que el navegador no guarde nada.
import { fireEvent } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import {
  abrir,
  abrirFormulario,
  adelante,
  atras,
  avisa,
  boton,
  buscar,
  casilla,
  entrar,
  escribir,
  estaEnBodegas,
  estaEnIngreso,
  llenarActivacion,
  MINUTO,
  noSeLee,
  pasar,
  prepararPanel,
  seLee,
  SEGUNDO,
  servidor,
  sigueEnElPanel,
  tocar,
  verBodega,
} from './apoyo';
import { idDePago, MENSAJE, NANDU, ROSITA, SOL } from './datos';
import { error, respuesta } from './servidor';

prepararPanel();

/** Ni antes ni después, con el historial de un lado al otro. */
async function nadaVuelve() {
  estaEnIngreso();
  const pedidos = servidor.pedidos.length;
  for (const mover of [atras, atras, atras, adelante, adelante, adelante, adelante]) {
    await mover();
    estaEnIngreso();
  }
  await pasar(MINUTO);
  estaEnIngreso();
  const nuevos = servidor.pedidos.slice(pedidos).filter(({ operacion }) => operacion !== 'salud');
  expect(nuevos).toEqual([]);
}

const PANTALLAS: [string, () => Promise<void>][] = [
  ['Bodegas', async () => {}],
  ['Bodega', () => verBodega(ROSITA.nombre)],
  [
    'Activar',
    async () => {
      await verBodega(ROSITA.nombre);
      await tocar(boton('Activar o ampliar'));
      await llenarActivacion('Básico', 1, '30');
    },
  ],
  [
    'la pregunta de deshacer',
    async () => {
      servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(1));
      await verBodega(ROSITA.nombre);
      await tocar(boton('Deshacer'));
    },
  ],
];

describe('CA-20 · recargar', () => {
  it.each(PANTALLAS)('en %s lleva a «Ingreso»', async (_, ir) => {
    await abrir();
    await entrar();
    await ir();
    await abrir();
    await nadaVuelve();
  });

  it('después se entra otra vez, con otro token', async () => {
    await abrir();
    await entrar();
    await abrir();
    await entrar();
    estaEnBodegas();
    await tocar(boton('Todas'));
    expect(servidor.tokens).toHaveLength(2);
    expect(servidor.pedidos.at(-1)!.autorizacion).toBe(`Bearer ${servidor.tokens[1]}`);
  });
});

describe('CA-20 · «Salir»', () => {
  it('cierra la sesión en el servidor, y «Atrás» no muestra nada', async () => {
    await abrir();
    await entrar();
    await verBodega(ROSITA.nombre);
    await tocar(boton('Volver'));
    await buscar('minimarket');
    await tocar(boton('Salir'));
    expect(servidor.de('salir').map(({ autorizacion }) => autorizacion)).toEqual([
      `Bearer ${servidor.tokens[0]}`,
    ]);
    await nadaVuelve();
  });

  it.each(['no_llega', 'cuelga'] as const)('aunque el servidor falle (%s)', async (falla) => {
    await abrir();
    await entrar();
    servidor.fallar('salir', falla);
    await tocar(boton('Salir'));
    await pasar(11 * SEGUNDO);
    await nadaVuelve();
  });

  it('lo que llega después no muestra una bodega', async () => {
    await abrir();
    await entrar();
    const tarde = servidor.retener('buscar');
    await tocar(boton('Todas'));
    await tocar(boton('Salir'));
    tarde.soltar();
    await pasar();
    await nadaVuelve();
  });

  it('lo que llega tarde de una sesión no se ve en la siguiente, ni la cierra', async () => {
    await abrir();
    await entrar();
    const tarde = servidor.retener('buscar');
    await buscar('minimarket');
    tarde.yaNo();
    await tocar(boton('Salir'));
    await entrar();
    seLee(NANDU.nombre, SOL.nombre);
    tarde.soltar();
    await pasar();
    // Con solo lo de la búsqueda vieja, la otra ya no estaría.
    seLee(NANDU.nombre, SOL.nombre);
    expect(casilla('Busca por nombre o celular').value).toBe('');
  });

  it('un 401 tarde de la sesión anterior no cierra la nueva', async () => {
    await abrir();
    await entrar();
    let soltar = () => {};
    const tarde = new Promise<Response>((listo) => {
      soltar = () => listo(respuesta(error(401, 'sesion_cerrada')));
    });
    const directo = globalThis.fetch;
    vi.stubGlobal('fetch', async (...pedido: Parameters<typeof fetch>) => {
      const llega = await directo(...pedido);
      return llega.url === '' && servidor.pedidos.at(-1)?.operacion === 'buscar' ? tarde : llega;
    });
    await tocar(boton('Todas'));
    vi.stubGlobal('fetch', directo);
    await tocar(boton('Salir'));
    await entrar();
    estaEnBodegas();
    soltar();
    await pasar();
    estaEnBodegas();
    seLee(NANDU.nombre);
  });
});

describe('CA-20 · un 401', () => {
  const ACCIONES: [string, () => Promise<void>, () => Promise<void>][] = [
    ['al filtrar', async () => {}, () => tocar(boton('Todas'))],
    ['al abrir una bodega', () => tocar(boton('Todas')), () => verBodega(ROSITA.nombre)],
    ['al activar', PANTALLAS[2]![1], () => tocar(boton('Sí, activar'))],
    ['al deshacer', PANTALLAS[3]![1], () => tocar(boton('Sí, deshacer'))],
    ['al salir', async () => {}, () => tocar(boton('Salir'))],
  ];

  it.each(ACCIONES)('%s lleva a «Ingreso»', async (cual, antes, tocarla) => {
    await abrir();
    await entrar();
    await antes();
    servidor.cerrarSesiones();
    await tocarla();
    if (cual !== 'al salir') avisa(MENSAJE.sesion_cerrada);
    noSeLee('No sabemos si se guardó');
    await nadaVuelve();
    await entrar();
    estaEnBodegas();
    noSeLee(MENSAJE.sesion_cerrada);
  });

  it('en «Ver más»', async () => {
    servidor.porPagina = 2;
    await abrir();
    await entrar();
    servidor.cerrarSesiones();
    await tocar(boton('Ver más'));
    await nadaVuelve();
  });
});

describe('CA-20 · 30 minutos quietos', () => {
  it.each(PANTALLAS)('en %s, aunque no haya internet', async (_, ir) => {
    await abrir();
    await entrar();
    await ir();
    servidor.caer();
    await pasar(30 * MINUTO - 5 * SEGUNDO);
    expect(document.body.textContent).toMatch(/Bodega Rosita|Bodega Ñandú/);
    await pasar(6 * SEGUNDO);
    await nadaVuelve();
  });

  it('sin ningún pedido en medio: el panel no se mantiene abierto solo', async () => {
    await abrir();
    await entrar();
    const pedidos = servidor.pedidos.length;
    await pasar(29 * MINUTO);
    expect(servidor.pedidos.length).toBe(pedidos);
  });

  it('se cuentan desde lo último que se tocó', async () => {
    await abrir();
    await entrar();
    await pasar(20 * MINUTO);
    await tocar(boton('Todas'));
    await pasar(29 * MINUTO);
    seLee(ROSITA.nombre);
    await pasar(MINUTO + SEGUNDO);
    await nadaVuelve();
  });

  it('escribir también es tocar', async () => {
    await abrirFormulario();
    await pasar(20 * MINUTO);
    escribir(casilla('¿Cuánto te pagó?'), '30');
    await pasar(20 * MINUTO);
    expect(casilla('¿Cuánto te pagó?').value).toBe('30');
    await pasar(11 * MINUTO);
    await nadaVuelve();
  });

  // Con la computadora suspendida, los temporizadores se detienen y la hora sigue.
  it('también si la computadora estuvo suspendida', async () => {
    await abrir();
    await entrar();
    vi.setSystemTime(Date.now() + 31 * MINUTO);
    fireEvent(document, new Event('visibilitychange'));
    fireEvent.focus(window);
    await pasar(MINUTO);
    await nadaVuelve();
  });

  // La hora la puede cambiar cualquiera, o la propia computadora al ponerse en hora.
  it.each([
    ['se atrasa dos horas', 0, -120 * MINUTO],
    ['estaba 20 minutos adelantada al tocar, y vuelve', 20 * MINUTO, -20 * MINUTO],
  ])('se cierra a tiempo aunque la hora cambie: %s', async (_, alTocar, despues) => {
    await abrir();
    await entrar();
    vi.setSystemTime(Date.now() + alTocar);
    await tocar(boton('Todas'));
    await pasar(5 * MINUTO);
    vi.setSystemTime(Date.now() + despues);
    await pasar(24 * MINUTO);
    seLee(ROSITA.nombre);
    await pasar(MINUTO + SEGUNDO);
    await nadaVuelve();
  });

  it('y lo primero que se toca al volver no la revive', async () => {
    await abrir();
    await entrar();
    vi.setSystemTime(Date.now() + 31 * MINUTO);
    await tocar(boton('Todas'));
    await pasar(MINUTO);
    await nadaVuelve();
  });

  it('una sesión nueva tiene sus 30 minutos enteros', async () => {
    await abrir();
    await entrar();
    await pasar(20 * MINUTO);
    await tocar(boton('Salir'));
    await entrar();
    await pasar(20 * MINUTO);
    estaEnBodegas();
    await pasar(11 * MINUTO);
    await nadaVuelve();
  });
});

describe('CA-20 · «Atrás» del navegador', () => {
  it('de una bodega va a la lista, no fuera del panel', async () => {
    await abrir();
    await entrar();
    await verBodega(ROSITA.nombre);
    seLee('Registrada el 22/12/2026');
    await atras();
    sigueEnElPanel();
    estaEnBodegas();
    noSeLee('Registrada el');
  });

  it('del formulario también va a la lista, sin anotar nada', async () => {
    await abrirFormulario();
    await llenarActivacion('Básico', 1, '30');
    await atras();
    sigueEnElPanel();
    noSeLee('¿Cuánto te pagó?', 'Panel de Mi Bodega');
    estaEnBodegas();
    expect(servidor.de('activar')).toEqual([]);
  });

  it('y una bodega que llega tarde no saca de la lista', async () => {
    await abrir();
    await entrar();
    const tarde = servidor.retener('ver');
    await verBodega(ROSITA.nombre);
    await atras();
    sigueEnElPanel();
    estaEnBodegas();
    tarde.soltar();
    await pasar();
    estaEnBodegas();
    noSeLee('Registrada el');
  });
});
