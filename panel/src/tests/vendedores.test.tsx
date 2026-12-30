// CA-15 (spec 023) · «Activar» y «Deshacer»: si la bodega pasa a Básico, dicen que sus vendedores se quedan sin
// acceso, después de lo de los celulares (contrato/valores.md, «Textos», «Panel»). El panel no sabe cuántos tiene.
import { beforeEach, describe, expect, it } from 'vitest';

import {
  abrir,
  abrirFormulario,
  boton,
  entrar,
  llenarActivacion,
  medir,
  noSeLee,
  opcion,
  pagina,
  prepararPanel,
  seLee,
  servidor,
  TAMANOS,
  tocar,
  verBodega,
} from './apoyo';
import { ESQUINA, FECHAS, idDePago, pago, ROSITA, SE_CERRARA, SOL } from './datos';

const SIN_ACCESO = 'Si tiene vendedores, quedarán sin acceso.';

prepararPanel();

/** Las dos, una vez cada una y en ese orden. */
function diceLasDos() {
  seLee(SE_CERRARA, SIN_ACCESO);
  const [antes = '', ...despues] = pagina().split(SIN_ACCESO);
  expect(antes).toContain(SE_CERRARA);
  expect(despues).toHaveLength(1);
}

describe.each(TAMANOS)('CA-15 · a $ancho × $alto', (tamano) => {
  beforeEach(() => medir(tamano));

  describe('Activar', () => {
    it.each([ROSITA, ESQUINA])('$nombre pasa de Negocio a Básico: lo dice; al volver a Negocio, no', async ({ nombre }) => {
      await abrirFormulario(nombre);
      noSeLee(SIN_ACCESO);
      await llenarActivacion('Básico', 1, '30.00');
      diceLasDos();
      await tocar(opcion(/^Negocio/));
      noSeLee(SIN_ACCESO);
    });

    it('la que ya está en Básico no lo dice, ni al pasar a Negocio', async () => {
      await abrirFormulario(SOL.nombre);
      await llenarActivacion('Básico', 2, '30');
      seLee('Quedará en plan Básico');
      noSeLee(SIN_ACCESO);
      await tocar(opcion(/^Negocio/));
      noSeLee(SIN_ACCESO);
    });
  });

  // Lo de antes, lo de ahora, y si la bodega pasa a Básico.
  it.each([
    ['basico', 'negocio', true],
    ['basico', 'basico', false],
    ['negocio', 'negocio', false],
    ['negocio', 'basico', false],
  ] as const)('Deshacer a «%s» desde «%s»', async (antes, ahora, pasa) => {
    servidor.contestar('ver', {
      status: 200,
      cuerpo: {
        bodega: { ...ROSITA, plan: ahora, estado: 'activa', ultimo_dia: '2027-03-06' },
        si_activas: FECHAS.slice(2, 14),
        activaciones: [pago(2, { plan: ahora }), pago(1, { plan: antes })],
        deshacer: { activacion_id: idDePago(2), plan: antes, estado: 'activa', ultimo_dia: '2027-02-06' },
      },
    });
    await abrir();
    await entrar();
    await verBodega(ROSITA.nombre);
    noSeLee(SIN_ACCESO);
    await tocar(boton('Deshacer'));
    seLee('¿Deshacer este pago?');
    if (pasa) diceLasDos();
    else noSeLee(SIN_ACCESO);
  });
});
