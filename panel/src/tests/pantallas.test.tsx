// CA-18: «Pantallas y textos», fila por fila, en el celular y en la computadora. Que nada se salga ni
// se parta se mira en V1, con un navegador de verdad: aquí la página no tiene medidas.
import { fireEvent } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';

import {
  abrir,
  abrirFormulario,
  apagado,
  avisa,
  boton,
  buscar,
  casilla,
  conBodegas,
  dentro,
  dice,
  entrar,
  escribir,
  esSecreto,
  estaEnBodegas,
  estaEnIngreso,
  fila,
  hayBoton,
  llenarActivacion,
  llenarIngreso,
  marcada,
  medir,
  MINUTO,
  noSeLee,
  opcion,
  otroCodigo,
  pagina,
  pagos,
  pasar,
  prepararPanel,
  seApago,
  seLee,
  servidor,
  seUsaConTeclado,
  TAMANOS,
  tecladoEn,
  tocar,
  tocarDosVeces,
  verBodega,
} from './apoyo';
import {
  CARMEN,
  DESHECHO_LISTO,
  ESQUINA,
  FECHAS,
  idDePago,
  LARGA,
  MENSAJE,
  MONTO_MAL,
  NANDU,
  pago,
  ROSITA,
  SE_CERRARA,
  SIN_CONEXION,
  SOL,
  USUARIO,
} from './datos';
import { error } from './servidor';

prepararPanel();

const filtro = (nombre: string) => boton(nombre).getAttribute('aria-pressed');

describe.each(TAMANOS)('CA-18 · a $ancho × $alto', (tamano) => {
  beforeEach(() => medir(tamano));

  describe('Ingreso', () => {
    it('título, casillas, botón y ayuda', async () => {
      await abrir();
      seLee(
        'Panel de Mi Bodega',
        'Está en la app de códigos de tu celular.',
        '¿Perdiste la contraseña o tu app de códigos? Se crean otras desde la computadora del servidor. El README dice cómo.',
      );
      expect(casilla('Usuario').autocomplete).toBe('username');
      expect(casilla('Contraseña').autocomplete).toBe('current-password');
      expect(casilla('Contraseña').type).toBe('password');
      expect(casilla('Código de 6 números').autocomplete).toBe('one-time-code');
      expect(casilla('Código de 6 números').inputMode).toBe('numeric');
      expect(hayBoton('Entrar')).toBe(true);
      estaEnIngreso();
      seUsaConTeclado();
      expect(servidor.pedidos.filter(({ operacion }) => operacion !== 'salud')).toEqual([]);
    });

    it('con «Enter» se entra: el botón envía el formulario', async () => {
      await abrir();
      llenarIngreso();
      const { form } = casilla('Código de 6 números');
      expect((boton('Entrar') as HTMLButtonElement).type).toBe('submit');
      expect((boton('Entrar') as HTMLButtonElement).form).toBe(form);
      // Lo que no se detiene recarga la página, y con ella se va lo escrito.
      expect(fireEvent.submit(form!)).toBe(false);
      await pasar();
      estaEnBodegas();
    });

    it('manda los tres datos como se escribieron', async () => {
      await abrir();
      esSecreto('CLAVE de-mentira');
      escribir(casilla('Usuario'), ' Ejemplo ');
      escribir(casilla('Contraseña'), 'CLAVE de-mentira');
      escribir(casilla('Código de 6 números'), '123 456');
      await tocar(boton('Entrar'));
      expect(servidor.de('ingresar').map(({ cuerpo }) => cuerpo)).toStrictEqual([
        { usuario: ' Ejemplo ', clave: 'CLAVE de-mentira', codigo: '123 456' },
      ]);
      estaEnBodegas();
    });

    it('mientras espera dice «Entrando…», y dos toques son un ingreso', async () => {
      await abrir();
      llenarIngreso();
      const tarde = servidor.retener('ingresar');
      await tocarDosVeces(boton('Entrar'));
      expect(apagado(boton('Entrando…'))).toBe(true);
      expect(hayBoton('Entrar')).toBe(false);
      tarde.soltar();
      await pasar();
      expect(servidor.de('ingresar')).toHaveLength(1);
      estaEnBodegas();
    });

    it('con un dato errado dice el mensaje, y solo borra el código', async () => {
      await abrir();
      llenarIngreso(undefined, '000000');
      await tocar(boton('Entrar'));
      avisa(MENSAJE.credenciales_invalidas);
      expect(casilla('Usuario').value).toBe(USUARIO);
      expect(casilla('Contraseña').value).not.toBe('');
      expect(casilla('Código de 6 números').value).toBe('');
      noSeLee('Prueba otra vez en');
      await entrar();
      estaEnBodegas();
      noSeLee(MENSAJE.credenciales_invalidas);
    });

    it.each(['demasiados_intentos', 'conexion_frenada'] as const)(
      '429 «%s»: el mensaje, y los minutos bajan solos',
      async (codigo) => {
        await abrir();
        servidor.contestar('ingresar', error(429, codigo, { espera_segundos: 900 }));
        await entrar();
        avisa(MENSAJE[codigo]);
        seLee('Prueba otra vez en 15 minutos.');
        expect(apagado(boton('Entrar'))).toBe(true);
        await pasar(MINUTO);
        seLee('Prueba otra vez en 14 minutos.');
        noSeLee('15 minutos');
        await pasar(13 * MINUTO);
        seLee('Prueba otra vez en 1 minuto.');
        expect(apagado(boton('Entrar'))).toBe(true);
        await pasar(MINUTO + 1000);
        noSeLee('Prueba otra vez en');
        servidor.arreglar('ingresar');
        await entrar();
        estaEnBodegas();
      },
    );

    it('un 429 que no dice cuánto falta muestra solo el mensaje', async () => {
      await abrir();
      servidor.contestar('ingresar', error(429, 'conexion_frenada'));
      await entrar();
      avisa(MENSAJE.conexion_frenada);
      noSeLee('Prueba otra vez en', 'NaN', 'undefined');
    });

    it.each([
      [400, 'pedido_invalido'],
      [503, 'no_disponible'],
    ] as const)('un %i dice el mensaje del servidor', async (status, codigo) => {
      await abrir();
      servidor.contestar('ingresar', error(status, codigo));
      await entrar();
      avisa(MENSAJE[codigo]);
    });

    // «Prueba otra vez en…»: al empezar, y después de un rato.
    it.each([
      [3600, '60 minutos', 30 * MINUTO, '30 minutos'],
      [7000, '117 minutos', 57 * MINUTO, '60 minutos'],
      [7500, '3 horas', 10 * MINUTO, '115 minutos'],
      [86_400, '24 horas', 60 * MINUTO, '23 horas'],
    ])('una espera de %i segundos se dice «%s»', async (segundos, texto, rato, despues) => {
      await abrir();
      servidor.contestar(
        'ingresar',
        error(429, 'demasiados_intentos', { espera_segundos: segundos }),
      );
      await entrar();
      seLee(`Prueba otra vez en ${texto}.`);
      await pasar(rato);
      seLee(`Prueba otra vez en ${despues}.`);
      seApago('Entrar');
    });

    it('sin conexión lo dice y vacía el código; «Probar de nuevo» lleva a escribir otro', async () => {
      await abrir();
      // Se perdió la respuesta: ese código ya se usó.
      servidor.fallar('ingresar', 'se_pierde');
      await entrar();
      avisa(SIN_CONEXION);
      expect(casilla('Usuario').value).toBe(USUARIO);
      expect(casilla('Contraseña').value).not.toBe('');
      expect(casilla('Código de 6 números').value).toBe('');
      servidor.arreglar('ingresar');
      await tocar(boton('Probar de nuevo'));
      expect(document.activeElement).toBe(casilla('Código de 6 números'));
      expect(servidor.de('ingresar')).toHaveLength(1);
      escribir(casilla('Código de 6 números'), otroCodigo());
      await tocar(boton('Entrar'));
      estaEnBodegas();
      noSeLee(SIN_CONEXION);
    });
  });

  describe('Bodegas', () => {
    it('empieza en «Por vencer», con las que vencen y nada más', async () => {
      await abrir();
      await entrar();
      estaEnBodegas();
      seLee(
        'Tu ingreso anterior: 26/12/2026, 21:40. Si no fuiste tú, crea otra contraseña desde el servidor.',
      );
      expect([filtro('Por vencer'), filtro('Solo ver'), filtro('Todas')]).toEqual([
        'true',
        'false',
        'false',
      ]);
      expect(servidor.de('buscar')[0]!.cuerpo).toMatchObject({ filtro: 'por_vencer' });
      for (const { nombre } of [NANDU, LARGA, SOL, CARMEN]) fila(nombre);
      noSeLee(ROSITA.nombre, ESQUINA.nombre);
      expect(hayBoton('Ver más')).toBe(false);
      seUsaConTeclado();
    });

    it('en el primer ingreso no habla de uno anterior', async () => {
      servidor.anterior = null;
      await abrir();
      await entrar();
      estaEnBodegas();
      noSeLee('ingreso anterior', '1970', '1969');
    });

    it.each([
      [ROSITA, '900 000 001', 'Negocio', 'En prueba', 'Prueba hasta el 06/01/2027'],
      [SOL, '900 000 004', 'Básico', 'Activa', 'Pagado hasta el 30/12/2026'],
      [NANDU, '900 000 002', 'Negocio', 'En gracia', 'Venció el 24/12/2026'],
      [ESQUINA, '900 000 006', 'Negocio', 'Solo ver', 'Venció el 10/12/2026'],
      [LARGA, '900 000 003', 'Negocio', 'En gracia', 'Venció el 27/12/2026'],
    ])('cada fila: $nombre', async ({ nombre }, ...textos) => {
      await abrir();
      await entrar();
      await tocar(boton('Todas'));
      for (const texto of [nombre, ...textos]) expect(dice(fila(nombre))).toContain(texto);
    });

    it('los filtros', async () => {
      await abrir();
      await entrar();
      await tocar(boton('Solo ver'));
      expect(servidor.de('buscar').at(-1)!.cuerpo).toMatchObject({ filtro: 'solo_ver' });
      expect([filtro('Por vencer'), filtro('Solo ver')]).toEqual(['false', 'true']);
      seLee(ESQUINA.nombre);
      noSeLee(NANDU.nombre);
      await tocar(boton('Todas'));
      expect(servidor.de('buscar').at(-1)!.cuerpo).toMatchObject({ filtro: 'todas' });
      seLee(ESQUINA.nombre, NANDU.nombre, ROSITA.nombre);
    });

    it.each([
      ['nandu', NANDU.nombre],
      ['000 003', LARGA.nombre],
    ])('buscar «%s»', async (texto, nombre) => {
      await abrir();
      await entrar();
      await buscar(texto);
      expect(servidor.de('buscar').at(-1)!.cuerpo).toMatchObject({ filtro: 'por_vencer', texto });
      seLee(nombre);
      noSeLee(SOL.nombre);
      await buscar('');
      seLee(SOL.nombre);
    });

    it('lo que llega tarde de una búsqueda anterior no tapa a la nueva', async () => {
      await abrir();
      await entrar();
      const tarde = servidor.retener('buscar');
      await buscar('minimarket');
      tarde.yaNo();
      await buscar('carmen');
      seLee(CARMEN.nombre);
      tarde.soltar();
      await pasar();
      seLee(CARMEN.nombre);
      noSeLee(SOL.nombre);
    });

    it.each([
      ['otro filtro', () => tocar(boton('Solo ver')), ESQUINA.nombre],
      ['otra búsqueda', () => buscar('carmen'), CARMEN.nombre],
    ])('mientras llega %s, no sigue a la vista la lista de antes', async (_, cambiar, nueva) => {
      servidor.porPagina = 3;
      await abrir();
      await entrar();
      seLee(NANDU.nombre, SOL.nombre);
      expect(hayBoton('Ver más')).toBe(true);
      const tarde = servidor.retener('buscar');
      await cambiar();
      noSeLee(NANDU.nombre, LARGA.nombre, SOL.nombre);
      // Tampoco se dice que no hay: todavía no se sabe.
      noSeLee('Ninguna bodega', 'No encontramos ninguna');
      expect(hayBoton('Ver más')).toBe(false);
      tarde.soltar();
      await pasar();
      seLee(nueva);
      noSeLee(NANDU.nombre);
    });

    it('«Ver más» suma la página que sigue, y se va con la última', async () => {
      servidor.porPagina = 4;
      await abrir();
      await entrar();
      await tocar(boton('Todas'));
      noSeLee(CARMEN.nombre);
      await tocar(boton('Ver más'));
      expect(servidor.de('buscar').at(-1)!.cuerpo).toMatchObject({
        filtro: 'todas',
        siguiente: `4.${SOL.id}`,
      });
      for (const { nombre } of [ROSITA, NANDU, LARGA, SOL, CARMEN, ESQUINA]) {
        expect(pagina().split(nombre)).toHaveLength(2);
      }
      expect(hayBoton('Ver más')).toBe(false);
    });

    it('sin conexión en «Ver más», lo de antes sigue y se prueba de nuevo', async () => {
      servidor.porPagina = 4;
      await abrir();
      await entrar();
      await tocar(boton('Todas'));
      servidor.caer();
      await tocar(boton('Ver más'));
      avisa(SIN_CONEXION);
      seLee(ROSITA.nombre, SOL.nombre);
      servidor.levantar();
      await tocar(boton('Probar de nuevo'));
      seLee(ROSITA.nombre, SOL.nombre, CARMEN.nombre);
    });

    it('una página que llega tarde no se suma a otro filtro', async () => {
      servidor.porPagina = 4;
      await abrir();
      await entrar();
      await tocar(boton('Todas'));
      const tarde = servidor.retener('buscar');
      await tocar(boton('Ver más'));
      tarde.yaNo();
      await tocar(boton('Solo ver'));
      tarde.soltar();
      await pasar();
      seLee(ESQUINA.nombre);
      noSeLee(CARMEN.nombre);
    });

    it.each([
      ['Por vencer', 'Ninguna bodega vence en estos días.'],
      ['Solo ver', 'Ninguna bodega está en «Solo ver».'],
      ['Todas', 'Todavía no hay bodegas.'],
    ])('sin ninguna en «%s»', async (nombre, texto) => {
      conBodegas([]);
      await abrir();
      await entrar();
      await tocar(boton(nombre));
      avisa(texto);
      // Solo espacios es como no buscar.
      await buscar('   ');
      seLee(texto);
      await buscar('rosalinda');
      avisa('No encontramos ninguna con «rosalinda».');
      noSeLee(texto);
    });

    it('sin conexión lo dice, y «Probar de nuevo» trae la lista', async () => {
      await abrir();
      servidor.fallar('buscar', 'no_llega');
      await entrar();
      estaEnBodegas();
      avisa(SIN_CONEXION);
      noSeLee('Ninguna bodega vence');
      servidor.arreglar('buscar');
      await tocar(boton('Probar de nuevo'));
      seLee(NANDU.nombre);
      noSeLee(SIN_CONEXION);
    });

    it('más de 40 letras: el tope lo pone el servidor, y se lee su mensaje', async () => {
      await abrir();
      await entrar();
      await buscar('a'.repeat(41));
      expect(servidor.de('buscar').at(-1)!.cuerpo).toMatchObject({ texto: 'a'.repeat(41) });
      avisa(MENSAJE.pedido_invalido);
    });
  });

  describe('Bodega', () => {
    it('sin pagos', async () => {
      await abrir();
      await entrar();
      await verBodega(ROSITA.nombre);
      seLee(
        ...['Bodega Rosita', '900 000 001', 'Negocio', 'En prueba', 'Prueba hasta el 06/01/2027'],
        ...['Registrada el 22/12/2026', 'Pagos anotados', 'Todavía no hay pagos.'],
      );
      expect(hayBoton('Activar o ampliar')).toBe(true);
      expect(hayBoton('Deshacer')).toBe(false);
      noSeLee('null', 'undefined');
      seUsaConTeclado();
      await tocar(boton('Volver'));
      estaEnBodegas();
    });

    it('los pagos, del más nuevo al más viejo, y «Deshacer» solo en el último que vale', async () => {
      servidor.contestar('ver', {
        status: 200,
        cuerpo: {
          bodega: { ...ROSITA, plan: 'basico', estado: 'activa', ultimo_dia: '2027-03-06' },
          si_activas: FECHAS.slice(2, 14),
          activaciones: [
            pago(4, { meses: 2, plan: 'negocio', monto: 9999999, deshecha: true }),
            pago(3, { dia: '2027-02-01', administrador: 'otra1' }),
            pago(2, { monto: 0 }),
            pago(1, { meses: 12, deshecha: true }),
          ],
          deshacer: {
            activacion_id: idDePago(3),
            plan: 'basico',
            estado: 'activa',
            ultimo_dia: '2027-02-06',
          },
        },
      });
      await abrir();
      await entrar();
      await verBodega(ROSITA.nombre);
      seLee('Activa', 'Pagado hasta el 06/03/2027');
      noSeLee('Todavía no hay pagos.');
      const filas = pagos();
      expect(filas).toHaveLength(4);
      const esperado = [
        ['2 meses · Negocio · S/ 99999.99', 'Anotado el 28/12/2026. Usuario: ejemplo', 'Deshecho'],
        ['1 mes · Básico · S/ 30.00', 'Anotado el 01/02/2027. Usuario: otra1'],
        ['1 mes · Básico · Sin cobro', 'Anotado el 28/12/2026. Usuario: ejemplo'],
        ['12 meses · Básico · S/ 30.00', 'Anotado el 28/12/2026. Usuario: ejemplo', 'Deshecho'],
      ];
      for (const [i, textos] of esperado.entries()) {
        for (const texto of textos) expect(dice(filas[i]!)).toContain(texto);
        expect(dice(filas[i]!).includes('Deshecho')).toBe(i === 0 || i === 3);
        const botones = dentro(filas[i]!).queryAllByRole('button', { name: 'Deshacer' });
        expect(botones).toHaveLength(i === 1 ? 1 : 0);
      }
      noSeLee('S/ 0.00');
    });

    it('la pregunta de deshacer, y «No»', async () => {
      servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(1));
      await abrir();
      await entrar();
      await verBodega(ROSITA.nombre);
      noSeLee('¿Deshacer este pago?');
      await tocar(boton('Deshacer'));
      seLee(
        '¿Deshacer este pago?',
        'Volverá al plan Negocio, hasta el 06/01/2027. Los celulares que se cerraron tienen que entrar otra vez.',
      );
      await tocar(boton('No'));
      noSeLee('¿Deshacer este pago?');
      expect(servidor.de('deshacer')).toEqual([]);
      expect(servidor.pagosDe(ROSITA.id)).toHaveLength(1);
    });

    // Lo de antes, lo de ahora, y si se cierran celulares.
    it.each([
      ['basico', 'negocio', 'Volverá al plan Básico, hasta el 06/02/2027.', true],
      ['basico', 'basico', 'Volverá al plan Básico, hasta el 06/02/2027.', false],
      ['negocio', 'negocio', 'Volverá al plan Negocio, hasta el 06/02/2027.', false],
      ['negocio', 'basico', 'Volverá al plan Negocio, hasta el 06/02/2027.', false],
    ] as const)('deshacer a «%s» desde «%s»', async (antes, ahora, texto, seCierra) => {
      servidor.contestar('ver', {
        status: 200,
        cuerpo: {
          bodega: { ...ROSITA, plan: ahora, estado: 'activa', ultimo_dia: '2027-03-06' },
          si_activas: FECHAS.slice(2, 14),
          activaciones: [pago(2, { plan: ahora }), pago(1, { plan: antes })],
          deshacer: {
            activacion_id: idDePago(2),
            plan: antes,
            estado: 'activa',
            ultimo_dia: '2027-02-06',
          },
        },
      });
      await abrir();
      await entrar();
      await verBodega(ROSITA.nombre);
      noSeLee(SE_CERRARA);
      await tocar(boton('Deshacer'));
      seLee(`${texto} Los celulares que se cerraron tienen que entrar otra vez.`);
      if (seCierra) seLee(SE_CERRARA);
      else noSeLee(SE_CERRARA);
    });

    it('si ya no cabe ni 1 mes, lo dice en lugar del botón', async () => {
      servidor.contestar('ver', {
        status: 200,
        cuerpo: {
          bodega: { ...ROSITA, estado: 'activa', ultimo_dia: '2029-01-06' },
          si_activas: [],
          activaciones: [],
          deshacer: null,
        },
      });
      await abrir();
      await entrar();
      await verBodega(ROSITA.nombre);
      seLee('Ya está pagada hasta el 06/01/2029. Por ahora no se puede ampliar más.');
      expect(hayBoton('Activar o ampliar')).toBe(false);
    });

    it('«Sí, deshacer» deja la bodega como estaba, y el pago tachado', async () => {
      servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(1));
      await abrir();
      await entrar();
      await verBodega(ROSITA.nombre);
      await tocar(boton('Deshacer'));
      await tocar(boton('Sí, deshacer'));
      expect(servidor.de('deshacer')).toHaveLength(1);
      noSeLee('¿Deshacer este pago?', 'Pagado hasta el');
      avisa(DESHECHO_LISTO);
      // Arriba de la ficha.
      expect(pagina().indexOf(DESHECHO_LISTO)).toBeLessThan(pagina().indexOf(ROSITA.nombre));
      seLee('Negocio', 'En prueba', 'Prueba hasta el 06/01/2027');
      expect(dice(pagos()[0]!)).toContain('Deshecho');
      expect(hayBoton('Deshacer')).toBe(false);
    });

    it('tras deshacer, el teclado queda en el aviso', async () => {
      servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(1));
      await abrir();
      await entrar();
      await verBodega(ROSITA.nombre);
      await tocar(boton('Deshacer'));
      await tocar(boton('Sí, deshacer'));
      tecladoEn(DESHECHO_LISTO);
    });

    it('una que ya no está dice el mensaje', async () => {
      await abrir();
      await entrar();
      servidor.contestar('ver', error(404, 'bodega_no_existe'));
      await verBodega(ROSITA.nombre);
      avisa(MENSAJE.bodega_no_existe);
    });

    it('sin conexión lo dice, y «Probar de nuevo» la trae', async () => {
      await abrir();
      await entrar();
      servidor.fallar('ver', 'no_llega');
      await verBodega(ROSITA.nombre);
      avisa(SIN_CONEXION);
      servidor.arreglar('ver');
      await tocar(boton('Probar de nuevo'));
      seLee('Registrada el 22/12/2026', 'Todavía no hay pagos.');
      noSeLee(SIN_CONEXION);
    });

    it('sin conexión al deshacer lo dice, y «Probar de nuevo» deshace el mismo', async () => {
      servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(1));
      await abrir();
      await entrar();
      await verBodega(ROSITA.nombre);
      servidor.fallar('deshacer', 'se_pierde');
      await tocar(boton('Deshacer'));
      await tocar(boton('Sí, deshacer'));
      avisa(SIN_CONEXION);
      noSeLee(DESHECHO_LISTO);
      servidor.arreglar('deshacer');
      await tocar(boton('Probar de nuevo'));
      avisa(DESHECHO_LISTO);
      expect(new Set(servidor.de('deshacer').map(({ direccion }) => direccion)).size).toBe(1);
      expect(servidor.de('deshacer')).toHaveLength(2);
      seLee('Prueba hasta el 06/01/2027', 'Deshecho');
    });

    it('la que se tocó primero y llega tarde no tapa a la que se mira', async () => {
      await abrir();
      await entrar();
      const tarde = servidor.retener('ver');
      await verBodega(ROSITA.nombre);
      tarde.yaNo();
      await tocar(boton('Volver'));
      await verBodega(SOL.nombre);
      tarde.soltar();
      await pasar();
      seLee(SOL.nombre, 'Pagado hasta el 30/12/2026');
      noSeLee(ROSITA.nombre);
    });
  });

  describe('Activar', () => {
    it('vacía: las preguntas, y nada que confirmar', async () => {
      await abrirFormulario();
      seLee(
        ...['Bodega Rosita', '900 000 001', 'Prueba hasta el 06/01/2027', '¿Qué plan?'],
        ...['Básico: un celular', 'Negocio: hasta 5 celulares', '¿Cuántos meses?'],
        ...['¿Cuánto te pagó?', 'Si no le cobraste, escribe 0.'],
      );
      expect(marcada(opcion(/^Básico: ?un celular$/))).toBe(false);
      expect(marcada(opcion(/^Negocio: ?hasta 5 celulares$/))).toBe(false);
      for (let mes = 1; mes <= 12; mes += 1) expect(marcada(opcion(String(mes)))).toBe(false);
      noSeLee('Quedará en plan', 'Se cerrará en sus celulares', 'undefined');
      await tocar(boton('Sí, activar'));
      expect(servidor.de('activar')).toEqual([]);
      seUsaConTeclado();
    });

    it('pasa de Negocio a Básico: el resumen y el aviso', async () => {
      await abrirFormulario();
      await llenarActivacion('Básico', 1, '30.00');
      expect(marcada(opcion(/^Básico/))).toBe(true);
      expect(marcada(opcion('1'))).toBe(true);
      avisa('Quedará en plan Básico hasta el 06/02/2027.');
      avisa('Se cerrará en sus celulares, menos en el último que usó el dueño.');
      await tocar(opcion(/^Negocio/));
      await tocar(opcion('12'));
      expect(marcada(opcion(/^Básico/))).toBe(false);
      expect(marcada(opcion('1'))).toBe(false);
      seLee('Quedará en plan Negocio hasta el 06/01/2028.');
      noSeLee('Se cerrará en sus celulares');
    });

    it('la que ya está en Básico no avisa que se cerrará', async () => {
      await abrirFormulario(SOL.nombre);
      await llenarActivacion('Básico', 2, '30');
      seLee('Quedará en plan Básico hasta el 06/03/2027.');
      noSeLee('Se cerrará en sus celulares');
    });

    it('un mes que pasa del tope no se puede elegir', async () => {
      servidor.contestar('ver', {
        status: 200,
        cuerpo: { bodega: ROSITA, si_activas: FECHAS.slice(20), activaciones: [], deshacer: null },
      });
      await abrirFormulario();
      await llenarActivacion('Negocio', 3, '30');
      seLee('Quedará en plan Negocio hasta el 06/12/2028.');
      // Con solo 3 fechas, el 4 no está o está apagado.
      const cuatro = dentro(document.body).queryByRole('radio', { name: '4' });
      if (cuatro) {
        expect(apagado(cuatro)).toBe(true);
        await tocar(cuatro);
      }
      noSeLee('undefined', 'NaN');
      await tocar(boton('Sí, activar'));
      expect(servidor.de('activar').every(({ cuerpo }) => (cuerpo as { meses: number }).meses === 3))
        .toBe(true);
    });

    it('«Sí, activar» manda lo que se vio, y dice hasta cuándo quedó', async () => {
      await abrirFormulario();
      await llenarActivacion('Básico', 1, '30,50');
      const tarde = servidor.retener('activar');
      await tocar(boton('Sí, activar'));
      expect(apagado(boton('Guardando…'))).toBe(true);
      expect(hayBoton('Sí, activar')).toBe(false);
      tarde.soltar();
      await pasar();
      expect(servidor.de('activar').map(({ cuerpo }) => cuerpo)).toStrictEqual([
        { plan: 'basico', meses: 1, monto: 3050, ultimo_dia: '2027-02-06' },
      ]);
      avisa('Listo. Pagado hasta el 06/02/2027.');
      seLee('Básico', 'Activa', '1 mes · Básico · S/ 30.50');
      noSeLee('¿Cuánto te pagó?', 'Quedará en plan');
      // La lista tampoco se queda con lo de antes.
      await tocar(boton('Volver'));
      await tocar(boton('Todas'));
      expect(dice(fila(ROSITA.nombre))).toContain('Pagado hasta el 06/02/2027');
    });

    it('tras activar, el teclado queda en el aviso', async () => {
      await abrirFormulario();
      await llenarActivacion('Básico', 1, '30');
      await tocar(boton('Sí, activar'));
      tecladoEn('Listo. Pagado hasta el 06/02/2027.');
    });

    it('se muestra lo que devolvió el servidor, no lo que se escribió', async () => {
      await abrirFormulario();
      await llenarActivacion('Básico', 1, '30');
      servidor.contestar('activar', {
        status: 200,
        cuerpo: {
          bodega: { ...ROSITA, plan: 'basico', estado: 'activa', ultimo_dia: '2027-03-06' },
          si_activas: FECHAS.slice(2, 14),
          activaciones: [pago(1, { monto: 4500, ultimo_dia: '2027-03-06' })],
          deshacer: null,
        },
      });
      await tocar(boton('Sí, activar'));
      avisa('Listo. Pagado hasta el 06/03/2027.');
      seLee('S/ 45.00');
      noSeLee('S/ 30.00');
    });

    it('con 0 se lee «Sin cobro»', async () => {
      await abrirFormulario();
      await llenarActivacion('Negocio', 1, '0');
      noSeLee(MONTO_MAL);
      await tocar(boton('Sí, activar'));
      expect(servidor.de('activar')[0]!.cuerpo).toMatchObject({ monto: 0 });
      seLee('1 mes · Negocio · Sin cobro');
    });

    it.each(['', '30.555', '30.', '.5', '-1', '1e3', 'treinta'])(
      'con «%s» en el monto lo dice al salir de la casilla, y no deja activar',
      async (monto) => {
        await abrirFormulario();
        await llenarActivacion('Básico', 1, '30');
        const caja = casilla('¿Cuánto te pagó?');
        escribir(caja, monto);
        await pasar();
        seApago('Sí, activar');
        noSeLee(MONTO_MAL);
        fireEvent.blur(caja);
        await pasar();
        avisa(MONTO_MAL);
        seApago('Sí, activar');
        noSeLee('Quedará en plan');
        await tocar(boton('Sí, activar'));
        expect(servidor.de('activar')).toEqual([]);
        // Corregido, se puede activar.
        escribir(caja, '30.5');
        fireEvent.blur(caja);
        await pasar();
        noSeLee(MONTO_MAL);
        await tocar(boton('Sí, activar'));
        expect(servidor.de('activar')[0]!.cuerpo).toMatchObject({ monto: 3050 });
      },
    );

    it('«Sí, activar» sigue apagado hasta que todo esté', async () => {
      await abrirFormulario();
      seApago('Sí, activar');
      escribir(casilla('¿Cuánto te pagó?'), '30');
      await pasar();
      seApago('Sí, activar');
      await tocar(opcion(/^Negocio/));
      seApago('Sí, activar');
      await tocar(opcion('1'));
      expect(apagado(boton('Sí, activar'))).toBe(false);
    });

    it.each([
      [422, 'monto_invalido'],
      [422, 'meses_invalidos'],
    ] as const)('un %i «%s» dice su mensaje, y nada queda anotado', async (status, codigo) => {
      await abrirFormulario();
      await llenarActivacion('Básico', 1, '30');
      servidor.contestar('activar', error(status, codigo));
      await tocar(boton('Sí, activar'));
      avisa(MENSAJE[codigo]);
      noSeLee('Listo.', 'No sabemos si se guardó');
    });

    it('«Cancelar» vuelve a la bodega sin anotar nada', async () => {
      await abrirFormulario();
      await llenarActivacion('Básico', 1, '30');
      await tocar(boton('Cancelar'));
      seLee('Registrada el 22/12/2026', 'Todavía no hay pagos.');
      noSeLee('¿Cuánto te pagó?');
      expect(servidor.de('activar')).toEqual([]);
    });

    it('si cambió mientras tanto: cierra el formulario, lo dice y trae la de ahora', async () => {
      await abrirFormulario();
      await llenarActivacion('Básico', 1, '30');
      servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(1));
      const vistas = servidor.de('ver').length;
      await tocar(boton('Sí, activar'));
      avisa(MENSAJE.bodega_cambiada);
      noSeLee('¿Cuánto te pagó?', 'Listo.');
      expect(servidor.de('ver').length).toBeGreaterThan(vistas);
      seLee('Pagado hasta el 06/02/2027', '1 mes · Básico · Sin cobro');
      await pasar(MINUTO);
      expect(servidor.de('activar')).toHaveLength(1);
      expect(servidor.pagosDe(ROSITA.id)).toHaveLength(1);
    });

    it('«Este pago ya se había guardado…» también cierra el formulario', async () => {
      await abrirFormulario();
      await llenarActivacion('Básico', 1, '30');
      servidor.contestar('activar', error(409, 'activacion_ya_guardada'));
      await tocar(boton('Sí, activar'));
      avisa(MENSAJE.activacion_ya_guardada);
      noSeLee('¿Cuánto te pagó?');
      await pasar(MINUTO);
      expect(servidor.de('activar')).toHaveLength(1);
    });

    it('si cambió antes de deshacer: lo dice, trae la de ahora y no deshace otro', async () => {
      servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(1));
      await abrir();
      await entrar();
      await verBodega(ROSITA.nombre);
      await tocar(boton('Deshacer'));
      servidor.activarDesdeOtraPestana(ROSITA.id, idDePago(2));
      await tocar(boton('Sí, deshacer'));
      avisa(MENSAJE.bodega_cambiada);
      noSeLee('¿Deshacer este pago?', DESHECHO_LISTO);
      seLee('Pagado hasta el 06/03/2027');
      await pasar(MINUTO);
      expect(servidor.de('deshacer')).toHaveLength(1);
      expect(servidor.pagosDe(ROSITA.id)).toHaveLength(2);
    });
  });
});
