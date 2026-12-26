// 24 Ventas por enviar (spec 007, CA-1 a CA-8 y la fila de CA-16; plan.md, «Pantallas»).
//
// Nombres para el lector de pantalla que estas pruebas dan por hechos: cada venta por enviar es un
// botón cuyo nombre incluye su total y su medio («S/ 17.00 · Yape / Plin»).
import { act, fireEvent, screen, waitFor } from 'expo-router/testing-library';

import { avanzar, MENSAJE, prepararCelular, error } from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { cuerpoDe, idDeRuta } from '../productos/tests/stock';
import { falla } from '../tests/expo-sqlite';
import { filasDeCola } from './tests/archivos';
import { celularCerrado, TEXTO_014, yaGuardada, yaVista } from './tests/marcadas';
import {
  arrancar,
  boton,
  botones,
  leido,
  pulsar,
  seLee,
  venta,
} from './tests/pantallas';
import {
  anotada,
  apagado,
  colaDe,
  conSenal,
  DIA,
  enOrden,
  HORA,
  idDeVenta,
  LUNES,
  NO_ENCONTRADO,
  noAceptada,
  sinSenal,
  TEXTO_007 as T,
  tresVentas,
  ventaGuardada,
  vuelveLaSenal,
} from './tests/sin-senal';
import { GASEOSA, LECHE, linea, PAN, TARJETA, YAPE, efectivo } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  falla.sinEspacio = false;
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

/** El martes 22 a las 10:42 a. m. en Lima: el día siguiente al último contacto. */
const HOY = Date.parse('2026-12-22T15:42:00Z');
const RUTA = '/por-enviar';

const FILA_1 = 'S/ 17.00 · Yape / Plin';
const FILA_2 = 'S/ 4.50 · Efectivo';
const FILA_3 = 'S/ 24.00 · Tarjeta';
const fila = (texto: string) => new RegExp(texto.replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replace(/ /g, '\\s'));
const filas = () => botones(/·\sYape \/ Plin|·\sEfectivo|·\sTarjeta/);

describe('CA-1 y CA-2 · la lista', () => {
  it('dice cuántas faltan, suma S/ 45.50 y las muestra de la más antigua a la más nueva', async () => {
    await sinSenal(servidor, HOY, { cola: tresVentas(HOY) }, RUTA);
    await seLee('Ventas por enviar', 'Faltan enviar 3 ventas', 'S/ 45.50', T.guardadas);
    enOrden(FILA_1, FILA_2, FILA_3);
    await seLee('hoy, 10:39 a. m. · 3 productos', 'hoy, 10:40 a. m. · 1 producto');
    expect(filas()).toHaveLength(3);
  });

  it('con una sola lo dice en singular', async () => {
    await sinSenal(servidor, HOY, { cola: tresVentas(HOY).slice(0, 1) }, RUTA);
    await seLee('Falta enviar 1 venta', 'S/ 17.00');
    expect(leido()).not.toContain('Faltan enviar');
  });

  it('dice «hoy», «ayer» o la fecha', async () => {
    const cola = [
      ventaGuardada(1, 1200, [[GASEOSA, 4]], { hora: Date.parse('2026-12-20T23:40:00Z') }),
      ventaGuardada(2, 900, [[GASEOSA, 3]], { hora: Date.parse('2026-12-21T23:40:00Z') }),
      ventaGuardada(3, 600, [[GASEOSA, 2]], { hora: HOY - 120_000 }),
    ];
    await sinSenal(servidor, HOY, { cola }, RUTA);
    enOrden('20 de diciembre, 6:40 p. m. · 1 producto', 'ayer, 6:40 p. m. · 1 producto', 'hoy, 10:40 a. m. · 1 producto');
  });

  it('tocar una abre sus líneas y antes no se ven', async () => {
    await sinSenal(servidor, HOY, { cola: tresVentas(HOY) }, RUTA);
    await seLee(FILA_1);
    expect(leido()).not.toContain('2 × Leche Gloria 400 g');
    await pulsar(fila(FILA_1));
    await seLee('2 × Leche Gloria 400 g', 'S/ 9.00', '2 × Gaseosa 500 ml', 'S/ 6.00', '2 × Vela misionera', 'S/ 2.00');
    expect(leido()).not.toContain('8 × Gaseosa 500 ml');
  });

  it('con 500 abre sin pintarlas todas, y la suma es de las 500', async () => {
    await sinSenal(servidor, HOY, { cola: colaDe(500, GASEOSA, HOY) }, RUTA);
    await seLee('Faltan enviar 500 ventas', 'S/ 1500.00');
    const pintadas = botones(/S\/\s3\.00\s·\sYape/).length;
    expect(pintadas).toBeGreaterThan(0);
    expect(pintadas).toBeLessThanOrEqual(40);
  });

  it('se actualiza sola al volver la señal, y vacía lo dice', async () => {
    await sinSenal(servidor, HOY, { cola: tresVentas(HOY) }, RUTA);
    await seLee('Faltan enviar 3 ventas');
    await vuelveLaSenal(servidor);
    await seLee(T.vacia);
    expect(servidor.ventas()).toHaveLength(3);
    expect(leido()).not.toMatch(/Faltan? enviar \d|No borres|Se envían solas/);
    expect(botones('Enviar ahora')).toEqual([]);
    expect(filas()).toEqual([]);
  });

  it('CA-8 · dice que se envían con la app abierta y que no se borre la app', async () => {
    await sinSenal(servidor, HOY, { cola: tresVentas(HOY) }, RUTA);
    await seLee(T.guardadas, T.noBorres);
    enOrden(T.guardadas, FILA_1, FILA_3, T.noBorres);
  });

  it('CA-8 · sin nada por enviar no lo dice', async () => {
    await conSenal(servidor, HOY, {}, RUTA);
    await seLee('Ventas por enviar', T.vacia);
    expect(leido()).not.toMatch(/No borres|app está abierta/);
    expect(botones('Enviar ahora')).toEqual([]);
  });

  it('«Volver» regresa a la pantalla de antes', async () => {
    const app = await sinSenal(servidor, HOY, { cola: tresVentas(HOY) });
    await pulsar(/Faltan enviar 3 ventas/);
    expect(app.getPathname()).toBe(RUTA);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
  });

  // 014: quien fue retirado ya no puede entrar, y necesita ver lo que vendió en ese celular.
  it('un enlace sin sesión la abre igual, con lo de este celular y sin pedir nada de la bodega', async () => {
    celularCerrado(servidor, tresVentas(HOY));
    servidor.cortado = true;
    const app = await arrancar(HOY, RUTA);
    await avanzar(1000);
    expect(app.getPathname()).toBe(RUTA);
    await seLee('Faltan enviar 3 ventas', 'S/ 45.50');
    expect(servidor.pedidos.filter((p) => p.operacion !== 'vender')).toEqual([]);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/ingreso');
  });
});

describe('CA-3 · «Enviar ahora»', () => {
  it('sin conexión prueba una vez, dice qué hacer y no cambia nada', async () => {
    await sinSenal(servidor, HOY, { cola: tresVentas(HOY) }, RUTA);
    await seLee('Faltan enviar 3 ventas');
    expect(leido()).not.toContain(T.todaviaNo);
    const antes = servidor.de('vender').length;
    const cola = filasDeCola();
    await pulsar('Enviar ahora');
    await seLee(T.todaviaNo, 'Faltan enviar 3 ventas', 'S/ 45.50');
    expect(servidor.de('vender')).toHaveLength(antes + 1);
    expect(filasDeCola()).toEqual(cola);
    expect(leido()).not.toContain(T.noTodas);
  });

  it('mientras envía dice «Enviando…», y dos toques seguidos hacen un solo recorrido', async () => {
    await sinSenal(servidor, HOY, { cola: tresVentas(HOY) }, RUTA);
    const antes = servidor.de('vender').length;
    servidor.cortado = false;
    const soltar = servidor.retener('vender');
    const enviar = await boton('Enviar ahora');
    await fireEvent.press(enviar);
    await fireEvent.press(enviar);
    await avanzar(300);
    await seLee('Enviando…');
    expect(servidor.de('vender')).toHaveLength(antes + 1);
    soltar('normal');
    await avanzar(1000);
    await seLee(T.vacia);
    // Cada una una vez; la que falló al abrir va al final, como en la 006.
    expect(servidor.enviadas().slice(antes).sort()).toEqual([1, 2, 3].map(idDeVenta));
  });

  it('si alguna no puede entrar, dice que la app sigue probando sola', async () => {
    servidor.trabadas.add(idDeVenta(2));
    await sinSenal(servidor, HOY, { cola: tresVentas(HOY) }, RUTA);
    servidor.cortado = false;
    await pulsar('Enviar ahora');
    await avanzar(1000);
    await seLee(T.noTodas, 'Falta enviar 1 venta', 'S/ 4.50', T.trabada);
    expect(leido()).not.toContain(T.todaviaNo);
  });
});

describe('CA-4 · trabadas', () => {
  async function conUnaDe(edad: number) {
    servidor.trabadas.add(idDeVenta(1));
    const cola = [ventaGuardada(1, 300, [[GASEOSA, 1]], { hora: HOY - edad })];
    await conSenal(servidor, HOY, { cola }, RUTA);
    await seLee('Falta enviar 1 venta');
  }

  it('con un 503 dice que la app sigue probando', async () => {
    await conUnaDe(DIA - 60_000);
    await seLee(T.trabada);
    expect(leido()).not.toContain(T.avisale);
  });

  it('a las 23:59:59 todavía no dice a quién avisar', async () => {
    await conUnaDe(DIA - 2000);
    await seLee(T.trabada);
    expect(leido()).not.toContain(T.avisale);
  });

  it('de hace 24 horas o más dice además a quién avisar', async () => {
    await conUnaDe(DIA);
    await seLee(T.trabada, T.avisale);
  });

  it('con una respuesta rara también', async () => {
    servidor.responder(
      'vender',
      ...Array.from({ length: 5 }, () => ({ status: 200, texto: '<html>Acepta las condiciones</html>' })),
    );
    const cola = [ventaGuardada(1, 300, [[GASEOSA, 1]], { hora: HOY - 2 * DIA })];
    await conSenal(servidor, HOY, { cola }, RUTA);
    await seLee(T.trabada, T.avisale);
  });

  it('una que solo falló por no haber red no sale como trabada, ni siendo vieja', async () => {
    const cola = [ventaGuardada(1, 300, [[GASEOSA, 1]], { hora: HOY - 2 * DIA })];
    await sinSenal(servidor, HOY, { conexion: { contacto: LUNES }, cola }, RUTA);
    await seLee('Falta enviar 1 venta');
    await pulsar('Enviar ahora');
    expect(leido()).not.toContain(T.trabada);
    expect(leido()).not.toContain(T.avisale);
  });
});

describe('CA-5 · las no aceptadas', () => {
  it('salen arriba, con su monto, sus líneas siempre a la vista y el motivo; no suman', async () => {
    const cola = [...tresVentas(HOY), noAceptada(4, HOY)];
    await sinSenal(servidor, HOY, { cola }, RUTA);
    await seLee(
      '1 venta de S/ 12.00 no entró a tus cuentas',
      'Anótala en tu cuaderno.',
      'S/ 12.00 · Efectivo',
      'hoy, 9:42 a. m. · 2 productos',
      '3 × Gaseosa 500 ml',
      'S/ 9.00',
      '10 × Pan francés',
      'S/ 3.00',
      NO_ENCONTRADO,
      'Faltan enviar 3 ventas',
      'S/ 45.50',
    );
    expect(botones('Probar otra vez')).toHaveLength(1);
    expect(botones('Ya la anoté')).toHaveLength(1);
    enOrden('no entró a tus cuentas', NO_ENCONTRADO, 'Faltan enviar 3 ventas', FILA_1);
    expect(leido()).not.toContain(T.anotadas);
  });

  it('dos: cuántas, cuánto suman y «Anótalas»', async () => {
    const cola = [
      noAceptada(1, HOY),
      ventaGuardada(2, 1800, [[GASEOSA, 6]], {
        hora: HOY - 600_000,
        pago: TARJETA,
        rechazo: NO_ENCONTRADO,
      }),
    ];
    await sinSenal(servidor, HOY, { cola }, RUTA);
    await seLee('2 ventas, S/ 30.00, no entraron a tus cuentas', 'Anótalas en tu cuaderno.');
    expect(botones('Probar otra vez')).toHaveLength(2);
    expect(botones('Ya la anoté')).toHaveLength(2);
    expect(leido()).not.toMatch(/Faltan? enviar \d/);
  });
});

describe('CA-6 · «Probar otra vez»', () => {
  const MALA = noAceptada(1, HOY);

  async function abrirConLaMala() {
    await conSenal(servidor, HOY, { cola: [MALA] }, RUTA);
    await boton('Probar otra vez');
    expect(servidor.de('vender')).toEqual([]);
  }

  it('la envía con el mismo identificador y los mismos datos; si entra, desaparece', async () => {
    await abrirConLaMala();
    const soltar = servidor.retener('vender');
    await pulsar('Probar otra vez');
    await seLee('Enviando…');
    soltar('normal');
    await avanzar(1000);
    expect(servidor.enviadas()).toEqual([MALA.id]);
    expect(idDeRuta(servidor.de('vender')[0]!)).toBe(MALA.id);
    expect(cuerpoDe(servidor.de('vender')[0]!)).toMatchObject({
      lineas: [
        { modo: 'unidad', producto_id: GASEOSA.id, cantidad: 3, precio: 300 },
        { modo: 'unidad', producto_id: PAN.id, cantidad: 10, precio: 30 },
      ],
      pago: efectivo(1200),
      total: 1200,
      hora: MALA.hora,
    });
    await seLee(T.vacia);
    expect(leido()).not.toMatch(/no entró|Tampoco/);
    expect(filasDeCola()).toEqual([]);
  });

  it('mientras dice «Enviando…», los dos botones quedan apagados', async () => {
    await abrirConLaMala();
    const soltar = servidor.retener('vender');
    await pulsar('Probar otra vez');
    await seLee('Enviando…');
    expect(apagado('Ya la anoté')).toBe(true);
    // El otro se llama como diga: «Enviando…» o el de antes.
    const otro = botones(/^(Probar otra vez|Enviando…)$/);
    expect(otro).toHaveLength(1);
    expect(otro[0]!.props.accessibilityState).toMatchObject({ disabled: true });
    await pulsar('Ya la anoté');
    await fireEvent.press(otro[0]!);
    await avanzar(300);
    expect(leido()).not.toContain(T.pregunta);
    expect(servidor.de('vender')).toHaveLength(1);
    soltar('normal');
    await avanzar(1000);
    await seLee(T.vacia);
    expect(leido()).not.toContain(T.anotadas);
  });

  it('dos toques en el mismo instante no la muestran dos veces ni la dejan pegada', async () => {
    const otra = noAceptada(2, HOY - 60_000);
    await conSenal(servidor, HOY, { cola: [MALA, otra] }, RUTA);
    const soltar = servidor.retener('vender');
    await waitFor(() => expect(botones('Probar otra vez')).toHaveLength(2));
    const [primero] = botones('Probar otra vez');
    await act(() => {
      const { onClick: tocar } = primero!.props as { onClick: (evento: object) => void };
      const evento = { persist: () => {}, stopPropagation: () => {}, nativeEvent: {} };
      tocar(evento);
      tocar(evento);
    });
    await avanzar(300);
    await seLee('2 ventas, S/ 24.00, no entraron a tus cuentas');
    // La que se prueba sigue arriba: no se cuenta también en las que faltan enviar.
    expect(leido()).not.toMatch(/Faltan? enviar \d/);
    soltar('normal');
    await avanzar(1000);
    await seLee('1 venta de S/ 12.00 no entró a tus cuentas');
    expect(leido()).not.toContain('Enviando…');
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('si el celular no puede guardarlo, lo dice, sin decir que no entró; con espacio, sale', async () => {
    await abrirConLaMala();
    falla.sinEspacio = true;
    await pulsar('Probar otra vez');
    await avanzar(1000);
    await seLee(T.noPudoAnotar, '1 venta de S/ 12.00 no entró a tus cuentas');
    expect(leido()).not.toContain('Tampoco entró');
    expect(leido()).not.toContain('Enviando…');
    expect(servidor.de('vender')).toEqual([]);
    expect(apagado('Probar otra vez')).toBe(false);
    expect(apagado('Ya la anoté')).toBe(false);
    falla.sinEspacio = false;
    await pulsar('Probar otra vez');
    await avanzar(1000);
    expect(servidor.enviadas()).toEqual([MALA.id]);
    await seLee(T.vacia);
    expect(leido()).not.toContain(T.noPudoAnotar);
  });

  it('si tampoco entra, vuelve a su lugar y lo dice', async () => {
    servidor.responder('vender', error(422, 'venta_invalida', MENSAJE.ventaInvalida));
    await abrirConLaMala();
    expect(leido()).not.toContain('Tampoco');
    await pulsar('Probar otra vez');
    await avanzar(1000);
    await seLee(T.tampoco, '1 venta de S/ 12.00 no entró a tus cuentas', MENSAJE.ventaInvalida);
    await boton('Probar otra vez');
    await boton('Ya la anoté');
    expect(filasDeCola().map((f) => f.id)).toEqual([MALA.id]);
  });

  it('sin red queda por enviar y dice que no hay conexión', async () => {
    await sinSenal(servidor, HOY, { cola: [MALA] }, RUTA);
    await pulsar('Probar otra vez');
    await avanzar(1000);
    await seLee(T.todaviaNo, 'Falta enviar 1 venta', 'S/ 12.00');
    expect(botones('Probar otra vez')).toEqual([]);
    expect(botones('Ya la anoté')).toEqual([]);
    expect(filasDeCola()).toMatchObject([{ id: MALA.id, rechazo: null }]);
  });

  it('sin red y con otra no aceptada, lo dice también arriba, donde se tocó', async () => {
    await sinSenal(servidor, HOY, { cola: [MALA, noAceptada(2, HOY - 60_000)] }, RUTA);
    await waitFor(() => expect(botones('Probar otra vez')).toHaveLength(2));
    await fireEvent.press(botones('Probar otra vez')[0]!);
    await avanzar(1000);
    await seLee('1 venta de S/ 12.00 no entró a tus cuentas', 'Falta enviar 1 venta');
    expect(leido().split(T.todaviaNo)).toHaveLength(3);
  });

  it('cerrar la app en medio no la pierde ni la repite', async () => {
    await abrirConLaMala();
    servidor.retener('vender');
    await pulsar('Probar otra vez');
    await screen.unmount();
    await cerrarApp();
    await arrancar(HOY, RUTA);
    await avanzar(31_000);
    expect(servidor.ventas().map((v) => v.id)).toEqual([MALA.id]);
    expect(filasDeCola()).toEqual([]);
    await seLee(T.vacia);
  });
});

describe('CA-7 · «Ya la anoté»', () => {
  async function abrirConUna() {
    await conSenal(servidor, HOY, { cola: [noAceptada(1, HOY)] }, RUTA);
    await boton('Ya la anoté');
  }

  it('pregunta antes, en el lugar de los dos botones; «No» deja todo igual', async () => {
    await abrirConUna();
    const antes = filasDeCola();
    expect(leido()).not.toContain(T.pregunta);
    await pulsar('Ya la anoté');
    await seLee(T.pregunta);
    await boton('Sí, ya la anoté');
    expect(botones('Probar otra vez')).toEqual([]);
    expect(botones('Ya la anoté')).toEqual([]);
    await pulsar('No');
    expect(leido()).not.toContain(T.pregunta);
    await boton('Probar otra vez');
    await boton('Ya la anoté');
    expect(filasDeCola()).toEqual(antes);
  });

  it('con «Sí» queda anotada aparte, en el celular y sin botones, y ya no avisa', async () => {
    await abrirConUna();
    await pulsar('Ya la anoté');
    await pulsar('Sí, ya la anoté');
    await seLee(T.vacia, T.anotadas, '1 venta · S/ 12.00', 'S/ 12.00 · Efectivo');
    expect(leido()).not.toMatch(/no entró|Anótala/);
    expect(botones(/Probar otra vez|Ya la anoté|Borrar|Eliminar|Quitar/)).toEqual([]);
    expect(filasDeCola().map((f) => f.id)).toEqual([idDeVenta(1)]);

    await screen.unmount();
    await cerrarApp();
    await arrancar(HOY);
    await avanzar(1000);
    expect(leido()).not.toContain('tus cuentas');
    expect(filasDeCola().map((f) => f.id)).toEqual([idDeVenta(1)]);
    expect(venta().noAceptadas).toMatchObject([{ id: idDeVenta(1), anotada: true }]);
  });

  it('las anotadas van al final, en su sección, con su suma', async () => {
    const cola = [anotada(1, HOY), anotada(2, HOY), { ...tresVentas(HOY)[0]!, id: idDeVenta(9) }];
    await sinSenal(servidor, HOY, { cola }, RUTA);
    await seLee('Falta enviar 1 venta', T.anotadas, '2 ventas · S/ 24.00');
    enOrden('Falta enviar 1 venta', FILA_1, T.anotadas, '2 ventas · S/ 24.00', 'S/ 12.00 · Efectivo');
    expect(botones(/Probar otra vez|Ya la anoté/)).toEqual([]);
    expect(leido()).not.toContain('no entraron');
  });

  it('si el celular no puede guardarlo, lo dice; con espacio, el otro toque la anota', async () => {
    await abrirConUna();
    await pulsar('Ya la anoté');
    falla.sinEspacio = true;
    await pulsar('Sí, ya la anoté');
    await seLee(T.noPudoAnotar);
    expect(leido()).not.toContain(T.anotadas);
    falla.sinEspacio = false;
    // Se puede volver a tocar: la respuesta, o el primer botón si la pregunta se cerró.
    if (botones('Ya la anoté').length) await pulsar('Ya la anoté');
    await pulsar('Sí, ya la anoté');
    await seLee(T.anotadas, '1 venta · S/ 12.00');
    expect(leido()).not.toContain(T.noPudoAnotar);
  });
});

describe('014, CA-24 · «Ya la vi» la quita: no es de las anotadas aparte', () => {
  const YA_LA_VI = TEXTO_014.yaLaVi;
  const hora = HOY - HORA;
  const reabrir = async () => {
    await screen.unmount();
    await cerrarApp();
    await arrancar(HOY, RUTA);
    await avanzar(1000);
  };

  it('sola: la pantalla queda vacía, también al abrir la app otra vez', async () => {
    await conSenal(servidor, HOY, { cola: [yaGuardada(1, { hora })] }, RUTA);
    await seLee(TEXTO_014.yaEstaba, 'S/ 3.00');
    await pulsar(YA_LA_VI);
    for (const vez of ['al tocar', 'al reabrir']) {
      if (vez === 'al reabrir') await reabrir();
      await seLee(T.vacia);
      expect(leido()).not.toMatch(/ya estaba|Anotadas aparte|S\/ 3\.00/);
      expect(filas()).toEqual([]);
    }
  });

  it('con una anotada en el cuaderno: solo esa queda, y su suma no cambia', async () => {
    const cola = [yaGuardada(1, { hora }), anotada(2, HOY)];
    await conSenal(servidor, HOY, { cola }, RUTA);
    await seLee(T.anotadas, '1 venta · S/ 12.00');
    await pulsar(YA_LA_VI);
    for (const vez of ['al tocar', 'al reabrir']) {
      if (vez === 'al reabrir') await reabrir();
      await seLee(T.anotadas, '1 venta · S/ 12.00');
      expect(leido()).not.toMatch(/ya estaba|2 ventas|S\/ 15\.00|S\/ 3\.00/);
      expect(filas()).toHaveLength(1);
    }
  });

  it('con dos, quita solo la que se tocó', async () => {
    const cola = [yaGuardada(1, { hora }), yaGuardada(2, { hora: hora + 60_000, total: 700 })];
    await conSenal(servidor, HOY, { cola }, RUTA);
    await waitFor(() => expect(botones(YA_LA_VI)).toHaveLength(2));
    await fireEvent.press(botones(YA_LA_VI)[0]!);
    await avanzar(300);
    await seLee('S/ 7.00', TEXTO_014.yaEstaba);
    expect(botones(YA_LA_VI)).toHaveLength(1);
    expect(leido()).not.toMatch(/Anotadas aparte|S\/ 3\.00 ·/);
  });

  it('las que ya se habían apartado antes tampoco salen', async () => {
    const cola = [yaVista(1, { hora }), yaVista(2, { hora })];
    await conSenal(servidor, HOY, { cola }, RUTA);
    await seLee(T.vacia);
    expect(leido()).not.toMatch(/ya estaba|Anotadas aparte|S\/ [36]\.00/);
    expect(filas()).toEqual([]);
  });

  it('ni suman con las que sí se anotaron en el cuaderno', async () => {
    const cola = [yaVista(1, { hora }), anotada(2, HOY)];
    await conSenal(servidor, HOY, { cola }, RUTA);
    await seLee(T.anotadas, '1 venta · S/ 12.00');
    expect(leido()).not.toMatch(/2 ventas|S\/ 15\.00|S\/ 3\.00/);
    expect(filas()).toHaveLength(1);
  });
});

describe('CA-16 · sin señal en esta pantalla', () => {
  it('se puede ver y anotar; no hay botón apagado que no diga por qué', async () => {
    await sinSenal(servidor, HOY, { cola: [...tresVentas(HOY), noAceptada(4, HOY)] }, RUTA);
    expect(apagado('Enviar ahora')).toBe(false);
    expect(apagado('Probar otra vez')).toBe(false);
    await pulsar(fila(FILA_2));
    await seLee('1 × Leche Gloria 400 g');
    await pulsar('Ya la anoté');
    await pulsar('Sí, ya la anoté');
    await seLee(T.anotadas);
  });
});

describe('las líneas de una venta guardada', () => {
  it('salen con el precio con que se vendió, no con el de ahora', async () => {
    const cola = [{ ...ventaGuardada(1, 800, [[LECHE, 2]], { pago: YAPE, hora: HOY - HORA }), lineas: [linea(LECHE, 2, 400)] }];
    await sinSenal(servidor, HOY, { cola }, RUTA);
    await pulsar(fila('S/ 8.00 · Yape / Plin'));
    await seLee('2 × Leche Gloria 400 g', 'S/ 8.00');
    expect(leido()).not.toContain('S/ 9.00');
  });
});
