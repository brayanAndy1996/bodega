// Ataques al panel (spec 020, A1): lo que llega tarde, «Atrás» en el peor momento, dos pestañas, y lo que
// el navegador guarda por su cuenta.
import { fireEvent } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import {
  abrir,
  abrirFormulario,
  adelante,
  atras,
  boton,
  casilla,
  entrar,
  estaEnBodegas,
  estaEnIngreso,
  fila,
  hayBoton,
  llenarActivacion,
  noSeLee,
  pagos,
  pasar,
  prepararPanel,
  seLee,
  SEGUNDO,
  servidor,
  tocar,
  verBodega,
} from './apoyo';
import { idDePago, MENSAJE, NANDU, ROSITA } from './datos';

prepararPanel();

describe('lo que el navegador guarda por su cuenta', () => {
  it('un nombre o un celular buscado no queda en sus sugerencias', async () => {
    await abrir();
    await entrar();
    expect(casilla('Busca por nombre o celular').autocomplete).toBe('off');
  });
});

describe('«Atrás» mientras se guarda un pago', () => {
  it.each(['se guarda y contesta tarde', 'no contesta nunca'])('%s: un solo pago', async (caso) => {
    await abrirFormulario();
    await llenarActivacion('Básico', 1, '30');
    const tarde = servidor.retener('activar');
    await tocar(boton('Sí, activar'));
    await atras();
    estaEnBodegas();
    if (caso === 'no contesta nunca') await pasar(11 * SEGUNDO);
    else tarde.soltar();
    await pasar();
    // La respuesta no saca de la lista.
    estaEnBodegas();
    noSeLee('Pagos anotados', '¿Qué plan?');
    tarde.soltar();
    await adelante();
    // Si vuelve, es para mirar: no queda un formulario listo para cobrar otra vez.
    expect(hayBoton('Sí, activar')).toBe(false);
    if (!hayBoton('Volver')) await tocar(fila(ROSITA.nombre));
    seLee('Pagado hasta el 06/02/2027');
    expect(pagos()).toHaveLength(1);
    expect(servidor.de('activar')).toHaveLength(1);
  });

  it('y «Salir»: lo que llega tarde no se ve en la sesión siguiente', async () => {
    await abrirFormulario();
    await llenarActivacion('Básico', 1, '30');
    const tarde = servidor.retener('activar');
    await tocar(boton('Sí, activar'));
    tarde.yaNo();
    await atras();
    await tocar(boton('Salir'));
    estaEnIngreso();
    await entrar();
    tarde.soltar();
    await pasar();
    estaEnBodegas();
    noSeLee('Listo.', 'Pagos anotados');
  });
});

describe('dos pestañas', () => {
  it('lo que se pidió antes no tapa a lo que se guardó después', async () => {
    await abrir();
    await entrar();
    await verBodega(ROSITA.nombre);
    await tocar(boton('Activar o ampliar'));
    await llenarActivacion('Negocio', 1, '30');
    // Otra pestaña la activó; la de ahora se pide, y tarda.
    servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(1));
    const tarde = servidor.retener('ver');
    await tocar(boton('Sí, activar'));
    seLee(MENSAJE.bodega_cambiada);
    tarde.yaNo();
    // Con la vieja a la vista no se puede cobrar encima.
    if (hayBoton('Activar o ampliar')) {
      await tocar(boton('Activar o ampliar'));
      if (hayBoton('Sí, activar')) {
        await llenarActivacion('Negocio', 1, '30');
        await tocar(boton('Sí, activar'));
      }
    }
    tarde.soltar();
    await pasar();
    seLee('Pagado hasta el 06/02/2027');
    expect(servidor.pagosDe(ROSITA.id)).toHaveLength(1);
    expect(pagos()).toHaveLength(1);
  });

  it('una bodega que tarda no se queda con el pago de otra', async () => {
    await abrir();
    await entrar();
    const tarde = servidor.retener('ver');
    await verBodega(ROSITA.nombre);
    tarde.yaNo();
    await atras();
    await tocar(boton('Todas'));
    await tocar(fila(NANDU.nombre));
    await tocar(boton('Activar o ampliar'));
    await llenarActivacion('Básico', 1, '30');
    tarde.soltar();
    await pasar();
    seLee(NANDU.nombre);
    await tocar(boton('Sí, activar'));
    expect(servidor.pagosDe(ROSITA.id)).toHaveLength(0);
    expect(servidor.pagosDe(NANDU.id)).toHaveLength(1);
  });
});

describe('la pregunta de deshacer', () => {
  it('si el navegador la cierra mientras se guarda, la respuesta no deja la pantalla cargando', async () => {
    servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(1));
    await abrir();
    await entrar();
    await verBodega(ROSITA.nombre);
    await tocar(boton('Deshacer'));
    const tarde = servidor.retener('deshacer');
    await tocar(boton('Sí, deshacer'));
    // Con «Esc» o «Atrás» dos veces seguidas, Chrome la cierra sin preguntar.
    const hoja = document.querySelector('dialog')!;
    hoja.open = false;
    fireEvent(hoja, new Event('close'));
    await pasar();
    seLee(ROSITA.nombre);
    tarde.soltar();
    await pasar(11 * SEGUNDO);
    seLee(ROSITA.nombre, 'Deshecho');
    noSeLee('Cargando…');
  });
});
