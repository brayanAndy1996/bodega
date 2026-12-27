// 02b Inicio (spec 006, CA-16, CA-17, CA-28 y CA-29; plan.md, «Pantallas»; valores.md, «Hora y
// saludo»).
import { act, fireEvent, screen } from 'expo-router/testing-library';
import { writeFileSync } from 'node:fs';

import {
  avanzar,
  conEspacioComun,
  error,
  escribir,
  escrito,
  guardarSesion,
  MENSAJE,
  nombresTocables,
  prepararCelular,
  tocable,
  tocablesChicos,
} from '../acceso/tests/apoyo';
import { color } from '../diseno';
import { TEXTO } from '../productos/tests/pantallas';
import { colorDe, enRojo } from '../productos/tests/stock';
import { AVISO_DE_VENTA, SALUDOS } from '../tests/valores-venta';
import {
  abrirInicio,
  agregar,
  arrancar,
  BARRA,
  boton,
  botones,
  BOLSA,
  confirmar,
  HUEVO,
  irACobrar,
  leido,
  lineas,
  propio,
  pulsar,
  reiniciar,
  cerrar,
  seLee,
  vender,
  VER_VENTA,
  vibraciones,
  billete,
  elegir,
  venta,
  HOY,
} from './tests/pantallas';
import { tachados } from './tests/anular';
import { type EnCola, escribirVentasDeLa006, ventaGuardada } from './tests/archivos';
import {
  AVISO_YA_ESTABAN,
  hayAvisoYaEstaban,
  rechazada,
  TEXTO_014,
  yaGuardada,
  yaVista,
} from './tests/marcadas';
import { CO_01, GASEOSA, laVenta, LECHE, PAN, rutaDeVentas, TIENDA, VELA } from './tests/ventas';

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
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const BUSCAR = 'Buscar por nombre o código';
const NADA = 'Escanea o busca lo que se lleva tu cliente.';
const PAPA_PROPIA = propio(63, 'Camote', { se_vende_por: 'kilo', precio: 250 });
/** Con código de la app y por unidad: Bolsa chica, Huevo y Pan francés. */
const CON_PROPIOS = [...TIENDA, HUEVO, BOLSA, PAPA_PROPIA];

/** Lo que se toca en Inicio, sin la barra ni lo de arriba. 017: arriba va la campana, sin avisos. */
const demas = () =>
  nombresTocables().filter((n) => ![...BARRA, 'Ajustes', 'Avisos', BUSCAR].includes(n));

describe('CA-29 · lo que tiene Inicio', () => {
  it('es la primera pantalla al entrar: saludo, bodega, Ajustes, Avisos, buscar y la barra', async () => {
    const app = await abrirInicio(servidor);
    expect(app.getPathname()).toBe('/inicio');
    await seLee('Buenos días', 'Bodega inventada');
    expect(screen.getByPlaceholderText(BUSCAR)).toBeOnTheScreen();
    for (const nombre of [...BARRA, 'Ajustes', 'Avisos']) await tocable(nombre);
  });

  // 008: «Sin código de barras» sale siempre que haya productos, con «Otro monto».
  // 009: sin venta de hoy, en el lugar de la tarjeta va la fila «Ver ventas».
  it('sin venta ni nada sin código, dice qué hacer y se toca «Ver ventas» y «Otro monto»', async () => {
    await abrirInicio(servidor, [LECHE, GASEOSA]);
    await seLee(NADA, 'Sin código de barras');
    expect(screen.queryByText(/Última venta/)).toBeNull();
    expect(demas()).toEqual(['Ver ventas', 'Agregar otro monto']);
  });

  // 015: «Resumen» ya está en la barra. Sin cifras, «Inicio» sigue sin nada más del resumen.
  it('sin cifras, no tiene «Ver resumen», «Lo más vendido» ni «Ver todos»', async () => {
    await abrirInicio(servidor, CON_PROPIOS);
    await vender(...CO_01);
    await seLee('Sin código de barras');
    // 017: la campana, «Avisos», es lo único que puede nombrarlos.
    const nombres = nombresTocables().filter((n) => n !== 'Avisos');
    const todo = [leido(), ...nombres].join(' ').replace(/\bResumen\b/g, '');
    expect(todo).not.toMatch(/resumen|hoy vendiste|más vendido|ver todos|campana|avisos/i);
    // 010, CA-32: lo único de fiados es su lugar en la barra.
    expect(leido().match(/fiad/gi)).toHaveLength(1);
  });

  it('en la barra, «Productos» lleva a la lista y «Inicio» vuelve', async () => {
    const app = await abrirInicio(servidor);
    await pulsar('Productos');
    expect(app.getPathname()).toBe('/productos');
    await pulsar('Inicio');
    expect(app.getPathname()).toBe('/inicio');
    await pulsar('Inicio');
    expect(app.getPathname()).toBe('/inicio');
    await pulsar('Escanear');
    expect(app.getPathname()).toBe('/escanear');
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
  });

  it('en la lista, la barra es la nueva y «Ajustes» ya no está', async () => {
    await abrirInicio(servidor);
    await pulsar('Productos');
    await tocable('Producto nuevo');
    for (const nombre of BARRA) await tocable(nombre);
    expect(botones('Ajustes')).toEqual([]);
  });

  it('«Ajustes» abre Ajustes y «Volver» regresa a Inicio', async () => {
    const app = await abrirInicio(servidor);
    await pulsar('Ajustes');
    expect(app.getPathname()).toBe('/ajustes');
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
  });

  it.each(SALUDOS)('a las %s saluda «%s»', async (instante, saludo) => {
    await abrirInicio(servidor, TIENDA, Date.parse(instante));
    await seLee(saludo);
    for (const otro of ['Buenos días', 'Buenas tardes', 'Buenas noches']) {
      if (otro !== saludo) expect(leido()).not.toContain(otro);
    }
  });
});

describe('02b · la cuadrícula de lo que no tiene código', () => {
  it('solo lo de código de la app, por unidad o por kilo, por nombre; al final, «Otro monto»', async () => {
    await abrirInicio(servidor, CON_PROPIOS);
    await seLee('Sin código de barras', 'Toca para agregar', 'Bolsa chica', 'Huevo', 'Pan francés');
    // El precio de lo que va por kilo puede decir «el kilo».
    expect(demas().map((n) => conEspacioComun(n).replace(/ el kilo$/, ''))).toEqual([
      'Ver ventas',
      'Agregar Bolsa chica, S/ 0.20',
      'Agregar Camote, S/ 2.50',
      'Agregar Huevo, S/ 0.70',
      'Agregar Pan francés, S/ 0.30',
      'Agregar otro monto',
    ]);
    expect(screen.queryByText(NADA)).toBeNull();
  });

  it('tocar suma 1, muestra cuántos van y vibra una vez', async () => {
    const vibro = vibraciones();
    await abrirInicio(servidor, CON_PROPIOS);
    await pulsar(agregar('Huevo'));
    expect(lineas()).toEqual([['Huevo', 1]]);
    expect(await boton(/^Agregar Huevo, .*, van 1$/)).toBeOnTheScreen();
    await pulsar(agregar('Huevo'));
    await pulsar(agregar('Bolsa chica'));
    expect(lineas()).toEqual([
      ['Huevo', 2],
      ['Bolsa chica', 1],
    ]);
    expect(await boton(/^Agregar Huevo, .*, van 2$/)).toBeOnTheScreen();
    expect(vibro().length).toBeLessThanOrEqual(3);
    // 2 huevos y 1 bolsa: 140 + 20.
    await boton(/^Ver venta · S\/\s1\.60$/);
  });

  it('008 · sin productos, la sección no sale', async () => {
    await abrirInicio(servidor, []);
    expect(screen.queryByText('Sin código de barras')).toBeNull();
    expect(demas()).not.toContain('Agregar otro monto');
  });
});

describe('02b · con una venta a medias', () => {
  it('«Ver venta · S/ 15.00» abre la venta actual', async () => {
    const app = await abrirInicio(servidor);
    expect(botones(VER_VENTA)).toEqual([]);
    await vender(...CO_01);
    await boton(/^Ver venta · S\/\s15\.00$/);
    expect(screen.queryByText(NADA)).toBeNull();
    await pulsar(VER_VENTA);
    expect(app.getPathname()).toBe('/venta');
  });

  it('CA-15 · sigue ahí al cerrar la app y volver a abrirla', async () => {
    await abrirInicio(servidor);
    await vender(...CO_01);
    await reiniciar();
    await boton(/^Ver venta · S\/\s15\.00$/);
  });
});

describe('02b · buscar', () => {
  async function buscar(texto: string, lista = CON_PROPIOS) {
    await abrirInicio(servidor, lista);
    await escribir(BUSCAR, texto);
    await avanzar(300);
  }

  it('en vez de lo demás, las tarjetas de los que coinciden, con su stock y precio', async () => {
    await buscar('pa');
    await seLee('Pan francés', 'Quedan 46', 'S/ 0.30', 'Papa amarilla', 'S/ 3.50');
    expect(screen.queryByText('Sin código de barras')).toBeNull();
    expect(screen.queryByText('Huevo')).toBeNull();
    expect(screen.queryByText(NADA)).toBeNull();
  });

  it('tocar la tarjeta suma 1 y dice cuántos van; borrar vuelve a la cuadrícula', async () => {
    await buscar('gaseosa');
    await pulsar(agregar('Gaseosa 500 ml'));
    await pulsar(agregar('Gaseosa 500 ml'));
    expect(lineas()).toEqual([['Gaseosa 500 ml', 2]]);
    await seLee('Van 2');
    await boton(/^Ver venta · S\/\s6\.00$/);
    await escribir(BUSCAR, '');
    await seLee('Sin código de barras');
  });

  it('el número del código también encuentra', async () => {
    await buscar(LECHE.codigo);
    await pulsar(agregar(LECHE.nombre));
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
  });

  it('008 · tocar uno por kilo abre la hoja; nada entra ni vibra «entró» hasta agregar', async () => {
    const vibro = vibraciones();
    await buscar('papa');
    await pulsar(new RegExp('Papa amarilla'));
    await seLee('¿Cuántos soles quiere?', 'Agregar a la venta');
    expect(leido()).not.toContain('Todavía no se puede');
    expect(lineas()).toEqual([]);
    expect(botones(VER_VENTA)).toEqual([]);
    expect(vibro()).not.toContain('entró');
  });

  it('al volver a Inicio desde otra pantalla la casilla se puede borrar y usar', async () => {
    await buscar('xyz');
    expect(botones(/^Agregar /)).toEqual([]);
    await pulsar('Productos');
    await pulsar('Inicio');
    await escribir(BUSCAR, '');
    expect(await escrito(BUSCAR)).toBe('');
  });
});

describe('CA-29 · la última venta', () => {
  async function venderDiecisiete(con = 'S/ 20') {
    const app = await abrirInicio(servidor);
    // CO-01 (S/ 15.00) y 2 velas a S/ 1.00: S/ 17.00.
    await vender(...CO_01, [VELA, 2]);
    await irACobrar();
    if (con) await elegir(billete(con));
    await confirmar();
    await pulsar('Volver al inicio');
    return app;
  }

  // 009: la tarjeta se toca y abre «Ventas».
  it('dice cuánto, a qué hora y el vuelto, y al tocarla abre «Ventas»', async () => {
    const app = await venderDiecisiete();
    await seLee('Última venta · 10:42 a. m.', 'S/ 17.00', 'Vuelto S/ 3.00', 'Ver ventas');
    expect(botones(VER_VENTA)).toEqual([]);
    // Una sola cosa que tocar: la tarjeta entera.
    expect(botones(/Última venta|Ver ventas/)).toHaveLength(1);
    await pulsar(/^Última venta/);
    expect(app.getPathname()).toBe('/ventas');
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
  });

  it('justo, sin la línea del vuelto', async () => {
    await venderDiecisiete('');
    await seLee('Última venta', 'S/ 17.00');
    expect(leido()).not.toContain('Vuelto');
  });

  it('solo si es de hoy en Lima', async () => {
    await venderDiecisiete();
    // Las 11:59:30 p. m. del 22 en Lima.
    await reiniciar(Date.parse('2026-12-23T04:59:30Z'));
    await seLee('Última venta', 'S/ 17.00');
    await reiniciar(Date.parse('2026-12-23T05:00:00Z'));
    await tocable('Ajustes');
    expect(leido()).not.toContain('Última venta');
    expect(leido()).not.toContain('17.00');
    // 009: sigue habiendo cómo llegar a «Ventas».
    await tocable('Ver ventas');
  });

  it('009 · sin venta de hoy, la fila «Ver ventas» abre «Ventas»', async () => {
    const app = await abrirInicio(servidor, CON_PROPIOS);
    expect(screen.queryByText(/Última venta/)).toBeNull();
    await pulsar('Ver ventas');
    expect(app.getPathname()).toBe('/ventas');
  });

  it('009, CA-20 · anulada: el monto tachado y «Anulada» en lugar del vuelto', async () => {
    await venderDiecisiete();
    await seLee('Vuelto S/ 3.00');
    expect(tachados('S/ 17.00')).toEqual([false]);
    await act(() => laVenta().marcarAnulada(venta().ultima!.id!));
    await avanzar(300);
    await seLee('Última venta · 10:42 a. m.', 'S/ 17.00', 'Anulada', 'Ver ventas');
    expect(leido()).not.toContain('Vuelto');
    expect(tachados('S/ 17.00')).toEqual([true]);
  });

  it('009, CA-20 · si la anuló otro celular, al abrirla «Última venta» ya lo dice', async () => {
    const app = await venderDiecisiete();
    servidor.otroCelularAnula(servidor.ventas()[0]!.id);
    await pulsar(/^Última venta/);
    await pulsar(/^Venta anulada, S\/\s17\.00/);
    await seLee('Había que devolver');
    await pulsar('Volver');
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
    await seLee('Última venta', 'Anulada');
    expect(tachados('S/ 17.00')).toEqual([true]);
  });

  it('009, CA-24 · la que dejó la app anterior se sigue leyendo y también se toca', async () => {
    escribirVentasDeLa006({ ultima: { total: 1700, vuelto: 300, hora: HOY } });
    const app = await abrirInicio(servidor);
    await seLee('Última venta · 10:42 a. m.', 'S/ 17.00', 'Vuelto S/ 3.00');
    expect(leido()).not.toContain('Anulada');
    await pulsar(/^Última venta/);
    expect(app.getPathname()).toBe('/ventas');
  });
});

describe('02b · las notas', () => {
  const SIN_INTERNET =
    'Sin internet. Puedes seguir vendiendo: las ventas se guardan en tu celular.';

  it('sin internet lo dice, y se sigue vendiendo', async () => {
    await abrirInicio(servidor, CON_PROPIOS);
    expect(screen.queryByText(SIN_INTERNET)).toBeNull();
    await cerrar();
    servidor.cortado = true;
    await arrancar();
    await avanzar(1000);
    await seLee(SIN_INTERNET);
    await pulsar(agregar('Huevo'));
    expect(lineas()).toEqual([['Huevo', 1]]);
  });

  const noAceptar = () =>
    // 014: con `venta_ya_guardada` sí está en las cuentas, y se avisa de otro modo.
    servidor.responder('vender', error(422, 'venta_invalida', MENSAJE.ventaInvalida));
  async function venderUna() {
    await vender([VELA, 1]);
    await irACobrar();
    await confirmar();
    await pulsar('Volver al inicio');
  }

  it('CA-28 · una venta no aceptada se avisa, y dos en plural', async () => {
    await abrirInicio(servidor);
    noAceptar();
    await venderUna();
    // 007, CA-5: el aviso dice cuánto dinero no entró.
    await seLee('1 venta de S/ 1.00 no entró a tus cuentas. Toca para verla.');
    noAceptar();
    await venderUna();
    const dos = '2 ventas, S/ 2.00, no entraron a tus cuentas. Toca para verlas.';
    await seLee(dos);
    expect(leido()).not.toContain('1 venta de');
    await reiniciar();
    await seLee(dos);
  });

  it('con el archivo dañado lo dice', async () => {
    writeFileSync(rutaDeVentas(), 'esto no es una base de datos '.repeat(200));
    await abrirInicio(servidor);
    await seLee(AVISO_DE_VENTA.ilegible);
  });
});

describe('014, CA-24 · las que ya estaban en las cuentas', () => {
  const hora = HOY - 3_600_000;
  const YA = yaGuardada(1, { hora });
  async function con(...cola: EnCola[]) {
    escribirVentasDeLa006({ cola });
    const app = await abrirInicio(servidor);
    await avanzar(500);
    return app;
  }

  it('una: lo dice en gris, sin montos ni cuaderno, y al tocarla se abre', async () => {
    const app = await con(YA);
    await seLee(TEXTO_014.unaYaEstaba);
    expect(leido()).not.toMatch(/no entr|cuaderno|S\/ 3\.00/);
    expect(enRojo()).toEqual([]);
    expect(colorDe(TEXTO_014.unaYaEstaba)).not.toBe(color.ambar);
    await pulsar(AVISO_YA_ESTABAN);
    expect(app.getPathname()).toBe('/por-enviar');
    await seLee(TEXTO_014.yaEstaba);
  });

  it('tres, en plural', async () => {
    await con(YA, yaGuardada(2, { hora }), yaGuardada(3, { hora }));
    await seLee(TEXTO_014.yaEstaban(3));
  });

  it('se toca con 48 puntos o más', async () => {
    await con(YA);
    await boton(AVISO_YA_ESTABAN);
    expect(tocablesChicos()).toEqual([]);
  });

  it('con otra no aceptada manda el aviso de siempre', async () => {
    await con(YA, rechazada(8, { hora }));
    await seLee('1 venta de S/ 12.00 no entró a tus cuentas. Toca para verla.');
    expect(hayAvisoYaEstaban()).toBe(false);
  });

  it('sin señal y con otra por enviar manda el de siempre; cuando sale, se dice', async () => {
    servidor.cortado = true;
    guardarSesion();
    servidor.productos = TIENDA;
    escribirVentasDeLa006({ cola: [YA, ventaGuardada(5, 300, [[GASEOSA, 1]], { hora })] });
    await arrancar();
    await avanzar(1000);
    await seLee('Falta enviar 1 venta.');
    expect(hayAvisoYaEstaban()).toBe(false);
    servidor.cortado = false;
    await avanzar(31_000);
    await seLee(TEXTO_014.unaYaEstaba);
    expect(leido()).not.toContain('Falta enviar');
  });

  it('con una de hace un momento, que todavía no se cuenta, tampoco se dice', async () => {
    const otra = ventaGuardada(5, 300, [[GASEOSA, 1]], { hora: HOY - 10_000 });
    servidor.trabadas.add(otra.id);
    await con(YA, otra);
    expect(venta().porEnviar).toHaveLength(1);
    expect(hayAvisoYaEstaban()).toBe(false);
  });

  it('una ya anotada en el cuaderno no la esconde', async () => {
    await con(YA, rechazada(8, { hora, anotada: true }));
    await seLee(TEXTO_014.unaYaEstaba);
  });

  it('con «Ya la vi» se quita, también al abrir la app otra vez', async () => {
    const app = await con(YA);
    await pulsar(AVISO_YA_ESTABAN);
    await pulsar(TEXTO_014.yaLaVi);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
    expect(hayAvisoYaEstaban()).toBe(false);
    await reiniciar();
    await tocable('Ajustes');
    await avanzar(500);
    expect(hayAvisoYaEstaban()).toBe(false);
  });

  it('las que ya se habían apartado antes no se cuentan', async () => {
    await con(YA, yaVista(2, { hora }));
    await seLee(TEXTO_014.unaYaEstaba);
  });

  it('y si todas se apartaron, no se dice nada', async () => {
    await con(yaVista(1, { hora }), yaVista(2, { hora }));
    expect(venta().noAceptadas).toHaveLength(2);
    expect(leido()).not.toMatch(/en tus cuentas|a tus cuentas/);
  });
});

describe('02b · sin productos, sin lista o bajándola: como 09b', () => {
  it('vacía', async () => {
    guardarSesion();
    servidor.productos = [];
    const app = await arrancar();
    expect(app.getPathname()).toBe('/inicio');
    await seLee(TEXTO.vacia, TEXTO.vaciaDetalle);
    expect(screen.queryByText(NADA)).toBeNull();
    await pulsar('Agregar producto');
    expect(app.getPathname()).toBe('/producto/nuevo');
  });

  it('bajando la primera vez', async () => {
    guardarSesion();
    servidor.responder('listar_productos', 'colgado');
    const app = await arrancar();
    expect(app.getPathname()).toBe('/inicio');
    await seLee(TEXTO.bajando);
    expect(screen.queryByText(NADA)).toBeNull();
  });

  it('sin lista ni internet, «Probar de nuevo» la baja', async () => {
    guardarSesion();
    servidor.productos = [PAN];
    servidor.cortado = true;
    const app = await arrancar();
    expect(app.getPathname()).toBe('/inicio');
    await seLee(MENSAJE.sinConexion);
    servidor.cortado = false;
    await fireEvent.press(await boton('Probar de nuevo'));
    await avanzar(1000);
    await boton(agregar(PAN.nombre));
  });

  it('con «sesion_cerrada» se va al ingreso', async () => {
    guardarSesion();
    servidor.responder(
      'listar_productos',
      error(401, 'sesion_cerrada', MENSAJE.sesionCerrada),
    );
    const app = await arrancar();
    await avanzar(1000);
    expect(app.getPathname()).toBe('/ingreso');
    await seLee(MENSAJE.sesionCerrada);
  });
});
