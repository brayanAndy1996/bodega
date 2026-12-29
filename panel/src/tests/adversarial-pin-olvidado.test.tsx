// Ataques al panel (spec 021, A1): el código cuando el navegador guarda la página entera, dónde queda el
// teclado, y la pregunta de liberar que el navegador cierra a mitad del pedido.
import { act, fireEvent, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import {
  abrir,
  boton,
  casilla,
  entrar,
  hayBoton,
  noSeLee,
  pasar,
  prepararPanel,
  seLee,
  servidor,
  sinCodigoALaVista,
  tecladoEn,
  tocar,
  verBodega,
} from './apoyo';
import { MENSAJE, ROSITA } from './datos';

prepararPanel();

async function enOlvido() {
  await abrir();
  await entrar();
  await verBodega(ROSITA.nombre);
  await tocar(boton('Olvidó su PIN'));
  await tocar(casilla('Ya comprobé las dos cosas'));
}

/** El navegador guarda la página como estaba, o la muestra otra vez, sin cargarla de nuevo. */
async function guardada(evento: 'pagehide' | 'pageshow') {
  act(() => {
    window.dispatchEvent(new PageTransitionEvent(evento, { persisted: true }));
  });
  await pasar();
}

describe('CA-20 · ir a otra página en la misma pestaña', () => {
  // Visto en Chromium con `npm run panel`: «Atrás» trae la página guardada, con el código a la vista.
  it('«Atrás» no trae de vuelta el código', async () => {
    await enOlvido();
    await tocar(boton('Crear código'));
    seLee('1234 5678 9012');
    await guardada('pagehide');
    await guardada('pageshow');
    sinCodigoALaVista();
    noSeLee('Código para', 'Copiar mensaje');
  });
});

describe('el teclado', () => {
  it('queda en el código: otro «Enter» no lo cierra ni lo copia', async () => {
    await enOlvido();
    await tocar(boton('Crear código'));
    tecladoEn('Código para');
    expect(document.activeElement!.matches('button, a')).toBe(false);
  });

  it('al salir, y si ya no tiene dueño, queda en la bodega', async () => {
    await enOlvido();
    servidor.liberarDesdeOtraPestana(ROSITA.id);
    await tocar(boton('Crear código'));
    seLee(MENSAJE.bodega_sin_dueno);
    expect(document.activeElement).toBe(screen.getByRole('heading', { name: ROSITA.nombre }));
  });
});

describe('liberar', () => {
  it('el navegador cierra la pregunta mientras se guarda: la ficha dice cómo quedó', async () => {
    await abrir();
    await entrar();
    await verBodega(ROSITA.nombre);
    await tocar(boton('Liberar número'));
    await tocar(screen.getByRole('checkbox'));
    const tarde = servidor.retener('liberar');
    await tocar(boton('Sí, liberar'));
    const hoja = document.querySelector('dialog')!;
    hoja.close();
    fireEvent(hoja, new Event('close'));
    await pasar();
    expect(document.querySelector('dialog')).toBeNull();
    tarde.soltar();
    await pasar();
    // Lo que llega tarde no abre nada. Si todavía ofrece liberar, repetirlo no hace daño.
    noSeLee('Guardando…');
    if (hayBoton('Liberar número')) {
      await tocar(boton('Liberar número'));
      await tocar(screen.getByRole('checkbox'));
      await tocar(boton('Sí, liberar'));
    }
    seLee('Sin celular: su número se liberó.');
    expect(hayBoton('Olvidó su PIN')).toBe(false);
  });
});
