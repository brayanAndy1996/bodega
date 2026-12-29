// «Escape» en las preguntas del panel, deshacer un pago y liberar un número (spec 021; `Hoja.tsx`): es como
// «No», y mientras se guarda no la cierra.
import { fireEvent } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import {
  abrir,
  avisa,
  boton,
  casilla,
  entrar,
  hayBoton,
  noSeLee,
  pasar,
  prepararPanel,
  seApago,
  seLee,
  servidor,
  tocar,
  verBodega,
} from './apoyo';
import { DESHECHO_LISTO, idDePago, ROSITA } from './datos';

prepararPanel();

/** Lo que hace un navegador: avisa con `cancel` y, si nadie lo detiene, cierra y avisa con `close`. */
async function escape() {
  const hoja = document.querySelector('dialog')!;
  expect(hoja.open).toBe(true);
  fireEvent.keyDown(document.activeElement ?? hoja, { key: 'Escape' });
  const sigue = fireEvent(hoja, new Event('cancel', { cancelable: true }));
  if (sigue && hoja.isConnected) {
    hoja.open = false;
    fireEvent(hoja, new Event('close'));
  }
  await pasar();
}

const PREGUNTAS = [
  {
    cual: 'deshacer',
    preparar: () => servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(1)),
    abre: 'Deshacer',
    marcar: async () => {},
    si: 'Sí, deshacer',
    pregunta: '¿Deshacer este pago?',
    listo: DESHECHO_LISTO,
    quedo: 'Deshecho',
  },
  {
    cual: 'liberar',
    preparar: () => {},
    abre: 'Liberar número',
    marcar: () => tocar(casilla('Me escribieron desde 900 000 001')),
    si: 'Sí, liberar',
    pregunta: '¿Liberar 900 000 001?',
    listo: 'Listo. 900 000 001 ya puede crear su bodega.',
    quedo: 'Sin celular: su número se liberó.',
  },
] as const;

describe.each(PREGUNTAS)(
  '«Escape» en la pregunta de $cual',
  ({ cual, preparar, abre, marcar, si, pregunta, listo, quedo }) => {
    async function preguntando() {
      preparar();
      await abrir();
      await entrar();
      await verBodega(ROSITA.nombre);
      await tocar(boton(abre));
      await marcar();
      seLee(pregunta);
    }

    it('la cierra sin hacer nada, y se puede abrir otra vez', async () => {
      await preguntando();
      await escape();
      noSeLee(pregunta);
      seLee(ROSITA.nombre);
      expect(servidor.de(cual)).toEqual([]);
      await tocar(boton(abre));
      seLee(pregunta);
    });

    it('mientras se guarda no la cierra, y lo que llega se dice', async () => {
      await preguntando();
      const tarde = servidor.retener(cual);
      await tocar(boton(si));
      await escape();
      seLee(pregunta);
      expect(document.querySelector('dialog')!.open).toBe(true);
      seApago('Guardando…');
      tarde.soltar();
      await pasar();
      avisa(listo);
      noSeLee(pregunta);
    });

    it('si no se sabe si se hizo, la cierra y trae la bodega de ahora', async () => {
      await preguntando();
      servidor.fallar(cual, 'se_pierde');
      await tocar(boton(si));
      const vistas = servidor.de('ver').length;
      await escape();
      noSeLee(pregunta);
      expect(servidor.de('ver').length).toBeGreaterThan(vistas);
      seLee(quedo);
      expect(hayBoton(abre)).toBe(false);
    });
  },
);
