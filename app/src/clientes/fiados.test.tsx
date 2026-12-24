// 14b «Fiados» (spec 010: CA-17, CA-19, CA-21, CA-22 y CA-23; plan.md, «Pantallas»;
// contrato/valores.md, «Orden y búsqueda» y «Fiados y cuenta»; docs/diseno 14b).
import {
  avanzar,
  conEspacioComun,
  error,
  escribir,
  MENSAJE,
  prepararCelular,
} from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { enRojo } from '../productos/tests/stock';
import { dice, diceEnOrden, noDice } from '../ventas/tests/anular';
import { boton, HOY, pulsar, seLee } from '../ventas/tests/pantallas';
import { CO_01_COMPLETO, irA, LECHE } from '../ventas/tests/ventas';
import {
  ANGEL,
  CARMEN,
  CLIENTES,
  idDeCliente,
  JULIO,
  LUCIA,
  muchosClientes,
  unCliente,
} from './tests/clientes';
import {
  abrirEn,
  BUSCAR_CLIENTE,
  CLIENTE_NUEVO,
  fiar,
  filas,
  hay,
  medidasDeSiempre,
  persona,
  quienes,
  sinInternetDesdeAyer,
  TEXTO_010 as T,
  vuelveLaSenal,
} from './tests/pantallas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
});
afterEach(async () => {
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abrir = (clientes = CLIENTES) => abrirEn(servidor, '/fiados', clientes);
const DIA = 86_400_000;
const suFila = (nombre: string) => filas().find((fila) => fila.startsWith(`${nombre},`));

describe('CA-23 · quién debe y cuánto', () => {
  // 12.50 + 17.00 = 29.50, y con 8.50 y 8.20 son 46.20.
  const COMO_EL_DIBUJO = [{ ...CARMEN, deuda: 2950, ultima_vez: HOY }, ANGEL, LUCIA, JULIO];

  it('29.50, 8.50, 8.20 y 0 son S/ 46.20, de la deuda más alta a la más baja', async () => {
    await abrir(COMO_EL_DIBUJO);
    diceEnOrden('Fiados', 'Te deben en total', 'S/ 46.20', '3 clientes te deben', 'Clientes');
    expect(quienes()).toEqual(['Sra. Carmen', 'Don Julio del 302', 'Lucía Peña', 'Ángel Quispe']);
    diceEnOrden(
      'Sra. Carmen', 'Última vez: hoy', 'S/ 29.50',
      'Don Julio del 302', 'Hace 5 días', 'S/ 8.50',
      'Lucía Peña', 'Hace 2 días', 'S/ 8.20',
      'Ángel Quispe', 'No debe nada', 'Al día',
    );
    // Lo que deben, en rojo; «Al día», no.
    expect(enRojo().map(conEspacioComun)).toEqual(['S/ 29.50', 'S/ 8.50', 'S/ 8.20']);
    expect(suFila('Sra. Carmen')).toContain('S/ 29.50');
    expect(suFila('Ángel Quispe')).toMatch(/no debe nada|al día/i);
    noDice('termina en', 'sin celular', 'Sin internet', 'Falta');
  });

  it.each([
    [HOY, 'Última vez: hoy'],
    [HOY - DIA, 'Última vez: ayer'],
    [HOY - 2 * DIA, 'Hace 2 días'],
    [HOY - 30 * DIA, 'Hace 30 días'],
    [HOY - 31 * DIA, 'Última vez: 21 de noviembre'],
    [Date.parse('2025-10-20T15:00:00Z'), 'Última vez: 20 de octubre de 2025'],
    // Las 11:59 p. m. del 21 en Lima, aunque en otra parte ya sea 22.
    [Date.parse('2026-12-22T04:59:00Z'), 'Última vez: ayer'],
  ])('%i se lee «%s»', async (ultima_vez, texto) => {
    await abrir([{ ...CARMEN, ultima_vez }]);
    dice(texto);
  });

  it('con uno solo, en singular', async () => {
    await abrir([CARMEN, ANGEL]);
    dice('S/ 12.50', '1 cliente te debe');
    noDice('1 clientes', 'clientes te deben');
  });

  it('si nadie debe, lo dice', async () => {
    await abrir([ANGEL]);
    dice('Nadie te debe.');
    expect(quienes()).toEqual(['Ángel Quispe']);
  });

  it('si empatan, por nombre; y dos que se llaman igual se distinguen', async () => {
    await abrir([
      { ...CARMEN, deuda: 500 },
      unCliente(5, { nombre: 'sra. carmen' }),
      { ...LUCIA, deuda: 500 },
    ]);
    expect(quienes()).toEqual(['Lucía Peña', 'Sra. Carmen', 'sra. carmen']);
    dice('Última vez: ayer · cel. termina en 321', 'No debe nada · sin celular');
    expect(suFila('Lucía Peña')).not.toContain('termina en');
  });

  it('tocar a alguien abre su cuenta, y «Volver» regresa', async () => {
    const app = await abrir();
    await pulsar(persona('Lucía Peña'));
    expect(app.getPathname()).toBe(`/cuenta/${LUCIA.id}`);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/fiados');
  });

  it('CA-8 · lo que fió otro celular aparece solo', async () => {
    await abrir();
    dice('S/ 29.20');
    servidor.otroCelularFia(ANGEL.id, 2000);
    await avanzar(31_000);
    dice('S/ 49.20', '4 clientes te deben');
    expect(quienes()[0]).toBe('Ángel Quispe');
  });
});

describe('CA-22 · lo que falta enviar', () => {
  it('ya está en la suma, y la nota lo dice y abre «Ventas por enviar»', async () => {
    await sinInternetDesdeAyer(servidor, { ruta: '/fiados' });
    await fiar(CARMEN, ...CO_01_COMPLETO);
    dice('S/ 46.20', 'Falta enviar 1 fiado de S/ 17.00. Ya está en esta suma.', T.deAyer);
    expect(suFila('Sra. Carmen')).toContain('S/ 29.50');
    expect(suFila('Sra. Carmen')).toMatch(/última vez: hoy/i);
    await pulsar(/Falta enviar 1 fiado/);
    await seLee('Ventas por enviar');
  });

  it('varios, en plural y sin contar las ventas pagadas', async () => {
    await sinInternetDesdeAyer(servidor, { ruta: '/fiados' });
    await fiar(CARMEN, ...CO_01_COMPLETO);
    await fiar(LUCIA, [LECHE, 4]);
    await fiar(ANGEL, ['otro', 500]);
    // 17.00 + 18.00 + 5.00.
    dice('Faltan enviar 3 fiados, S/ 40.00. Ya están en esta suma.', 'S/ 69.20');
  });

  it('con internet, recién a los 60 segundos', async () => {
    await abrir();
    const soltar = servidor.retener('vender');
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    dice('S/ 46.20');
    noDice('Falta enviar');
    soltar(error(503, 'no_disponible', MENSAJE.noDisponible));
    servidor.trabadas.add(id);
    await avanzar(95_000);
    dice('Falta enviar 1 fiado de S/ 17.00. Ya está en esta suma.', 'S/ 46.20');
  });

  it('uno no aceptado no suma', async () => {
    await abrir();
    servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));
    await fiar(CARMEN, ...CO_01_COMPLETO);
    dice('S/ 29.20');
    noDice('Falta enviar', 'S/ 46.20');
  });
});

describe('CA-19 · buscar', () => {
  it('por nombre sin tildes o por celular, sin cambiar lo que te deben', async () => {
    await abrir();
    await escribir(BUSCAR_CLIENTE, 'lucia');
    await avanzar(300);
    expect(quienes()).toEqual(['Lucía Peña']);
    dice('S/ 29.20');
    await escribir(BUSCAR_CLIENTE, '321');
    await avanzar(300);
    expect(quienes()).toEqual(['Sra. Carmen']);
    await escribir(BUSCAR_CLIENTE, 'juana');
    await avanzar(300);
    expect(quienes()).toEqual([]);
    dice(T.noEncuentro('juana'));
    noDice(T.fiadosVacia);
  });

  it('con 5 000 clientes no los pinta todos, y encuentra a quien se busca', async () => {
    await abrir([...muchosClientes(4999), { ...CARMEN, id: idDeCliente(5000), version: 6000 }]);
    expect(quienes()[0]).toBe('Sra. Carmen');
    expect(quienes().length).toBeLessThanOrEqual(40);
    await escribir(BUSCAR_CLIENTE, 'carmen');
    await avanzar(300);
    expect(quienes()).toEqual(['Sra. Carmen']);
  });
});

describe('CA-21 y CA-23 · sin nadie y sin internet', () => {
  it('sin clientes lo dice, y «Agregar cliente» abre el formulario', async () => {
    const app = await abrirEn(servidor, '/fiados', []);
    dice(T.fiadosVacia);
    noDice('Te deben', 'Nadie te debe');
    await pulsar('Agregar cliente');
    expect(app.getPathname()).toBe('/cliente/nuevo');
  });

  it('el «+» también', async () => {
    const app = await abrir();
    await pulsar(CLIENTE_NUEVO);
    expect(app.getPathname()).toBe('/cliente/nuevo');
  });

  it('sin internet funciona igual y dice de cuándo son las deudas', async () => {
    await sinInternetDesdeAyer(servidor, { ruta: '/fiados' });
    dice('S/ 29.20', '3 clientes te deben', T.deAyer);
    expect(quienes()).toHaveLength(4);
    noDice('Falta enviar');
    await vuelveLaSenal(servidor);
    noDice('Sin internet');
  });

  it('sin internet la primera vez lo dice; «Probar de nuevo» la trae', async () => {
    servidor.cortado = true;
    await abrir();
    await seLee(T.sinLista);
    noDice(T.fiadosVacia, 'Te deben', 'Nadie te debe');
    servidor.cortado = false;
    await pulsar('Probar de nuevo');
    await avanzar(500);
    dice('S/ 29.20');
    expect(hay('Probar de nuevo')).toBe(0);
  });

  it('mientras baja la primera vez no dice que no hay nadie', async () => {
    const soltar = servidor.retener('listar_clientes');
    await abrir();
    noDice(T.fiadosVacia, T.sinLista, 'Nadie te debe');
    soltar('normal');
    await avanzar(500);
    dice('S/ 29.20');
    await boton(persona('Sra. Carmen'));
  });
});
