// 28 «Cliente nuevo» y «Corregir cliente» (spec 010: CA-20, CA-21, CA-25 y CA-29; plan.md,
// «Pantallas»; contrato/valores.md, «Guardar un cliente»; docs/diseno 28). Llegar desde «Cobrar» y
// volver está en `desde-cobrar.test.tsx`.
import {
  avanzar,
  avisos,
  campo,
  error,
  escribir,
  escrito,
  MENSAJE,
  prepararCelular,
} from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { cuerpoDe, idDeRuta } from '../productos/tests/stock';
import { boton, HOY, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { dice, noDice } from '../ventas/tests/anular';
import { irA } from '../ventas/tests/ventas';
import { CARMEN, CLIENTES, idDeCliente, LUCIA } from './tests/clientes';
import {
  abrirEn,
  CELULAR,
  CLIENTE_NUEVO,
  escondidos,
  hay,
  medidasDeSiempre,
  medirDe,
  NOMBRE,
  persona,
  quienes,
  saleElTeclado,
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

const GUARDAR = 'Guardar cliente';
const CAMBIOS = 'Guardar cambios';
const nuevos = () => servidor.clientes.filter((c) => !CLIENTES.some(({ id }) => id === c.id));

/** Desde «Fiados», con el «+». */
async function nuevo() {
  const app = await abrirEn(servidor, '/fiados');
  await pulsar(CLIENTE_NUEVO);
  await campo(NOMBRE);
  return app;
}
async function llenar(nombre: string, celular = '') {
  await escribir(NOMBRE, nombre);
  await escribir(CELULAR, celular);
}

describe('CA-20 · «Cliente nuevo»', () => {
  it('abre vacío, con sus ayudas y sin ningún aviso', async () => {
    await nuevo();
    expect(await escrito(NOMBRE)).toBeFalsy();
    expect(await escrito(CELULAR)).toBeFalsy();
    dice('Cliente nuevo', 'Como tú le dices: Sra. Carmen, Don Julio del 302.', 'Solo si te lo dio.');
    expect(avisos()).toEqual([]);
    expect(await boton(GUARDAR)).toBeEnabled();
    // El teclado del celular es de números.
    expect((await campo(CELULAR)).props.keyboardType).toMatch(/pad|numeric/);
  });

  it('desde «Fiados», al guardar abre su cuenta, y volver lleva a la lista, donde ya está', async () => {
    const app = await nuevo();
    await llenar('  Doña   Rosa ', '900 111 222');
    await pulsar(GUARDAR);
    const [rosa] = nuevos();
    expect(rosa).toMatchObject({ nombre: 'Doña Rosa', celular: '900111222', deuda: 0 });
    expect(app.getPathname()).toBe(`/cuenta/${rosa!.id}`);
    dice('Doña Rosa', '900 111 222', 'No te debe nada.');
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/fiados');
    expect(quienes()).toContain('Doña Rosa');
  });

  it('sin celular también se guarda', async () => {
    await nuevo();
    await escribir(NOMBRE, 'Doña Rosa');
    await pulsar(GUARDAR);
    expect(nuevos()).toMatchObject([{ nombre: 'Doña Rosa', celular: null }]);
  });

  it.each([
    ['sin nombre', '', '', T.sinNombre],
    ['con puros espacios', '   ', '900111222', T.sinNombre],
    ['con 41 letras', 'a'.repeat(41), '', T.nombreLargo],
    ['con un celular a medias', 'Doña Rosa', '98765', T.celularMal],
    ['con uno que no empieza en 9', 'Doña Rosa', '887654321', T.celularMal],
  ])('%s: no crea a nadie, dice qué hacer y deja lo escrito', async (_, nombre, celular, aviso) => {
    const app = await nuevo();
    await llenar(nombre, celular);
    await pulsar(GUARDAR);
    dice(aviso);
    // El lector de pantalla lo dice solo.
    expect(avisos().join(' ')).toContain(aviso);
    expect(nuevos()).toEqual([]);
    expect(app.getPathname()).toBe('/cliente/nuevo');
    expect(await escrito(NOMBRE)).toBe(nombre);
    // Arreglado, se guarda.
    await llenar('Doña Rosa', '900111222');
    await pulsar(GUARDAR);
    expect(nuevos()).toHaveLength(1);
  });

  it.each([
    ['ese nombre, sin mirar mayúsculas ni tildes', 'sra. cármen', '', T.nombreRepetido('Sra. Carmen'), CARMEN],
    ['ese celular', 'Doña Rosa', '+51 912-345-678', T.celularRepetido('Lucía Peña'), LUCIA],
  ])('con %s ya puesto no guarda y ofrece ver su cuenta', async (_, nombre, celular, aviso, quien) => {
    const app = await nuevo();
    await llenar(nombre, celular);
    await pulsar(GUARDAR);
    dice(aviso);
    noDice('Elegir a');
    expect(servidor.de('crear_cliente')).toEqual([]);
    await pulsar(T.verCuenta);
    expect(app.getPathname()).toBe(`/cuenta/${quien.id}`);
  });

  it('con algo que la distinga, se guarda', async () => {
    await nuevo();
    await llenar('Sra. Carmen');
    await pulsar(GUARDAR);
    dice(T.nombreRepetido('Sra. Carmen'));
    await escribir(NOMBRE, 'Sra. Carmen del 302');
    await pulsar(GUARDAR);
    expect(nuevos()).toMatchObject([{ nombre: 'Sra. Carmen del 302' }]);
  });

  it('sin respuesta lo dice; tocar otra vez crea a uno solo', async () => {
    const app = await nuevo();
    await llenar('Doña Rosa');
    servidor.responder('crear_cliente', 'se_pierde');
    await pulsar(GUARDAR);
    dice(T.sinRespuesta);
    expect(await escrito(NOMBRE)).toBe('Doña Rosa');
    await pulsar(GUARDAR);
    expect(nuevos()).toHaveLength(1);
    expect(servidor.de('crear_cliente')).toHaveLength(2);
    expect(new Set(servidor.de('crear_cliente').map(idDeRuta)).size).toBe(1);
    expect(app.getPathname()).toBe(`/cuenta/${nuevos()[0]!.id}`);
  });

  it('si ya se había guardado con otro nombre, dice cuál quedó y ofrece su cuenta', async () => {
    const app = await nuevo();
    await llenar('Doña Rosa');
    servidor.responder('crear_cliente', 'se_pierde');
    await pulsar(GUARDAR);
    await escribir(NOMBRE, 'Doña Rosa del 101');
    await pulsar(GUARDAR);
    dice(MENSAJE.clienteYaGuardado);
    expect(nuevos()).toMatchObject([{ nombre: 'Doña Rosa' }]);
    await pulsar(T.verCuenta);
    expect(app.getPathname()).toBe(`/cuenta/${nuevos()[0]!.id}`);
    dice('Doña Rosa');
    noDice('del 101');
  });

  it('mientras guarda dice «Guardando…», y otro toque no envía nada', async () => {
    await nuevo();
    await llenar('Doña Rosa');
    const soltar = servidor.retener('crear_cliente');
    await pulsar(GUARDAR);
    const ocupado = await boton('Guardando…');
    expect(ocupado).toBeDisabled();
    await pulsar('Guardando…');
    soltar('normal');
    await avanzar(500);
    expect(servidor.de('crear_cliente')).toHaveLength(1);
    expect(nuevos()).toHaveLength(1);
  });

  it('lo que diga el servidor se lee, y lo escrito sigue', async () => {
    await nuevo();
    await llenar('Doña Rosa');
    servidor.responder('crear_cliente', error(503, 'no_disponible', MENSAJE.noDisponible));
    await pulsar(GUARDAR);
    dice(MENSAJE.noDisponible);
    expect(await escrito(NOMBRE)).toBe('Doña Rosa');
  });
});

describe('CA-21 · sin internet', () => {
  it('lo dice antes, no deja guardar, y al volver la señal se enciende solo con lo escrito', async () => {
    await sinInternetDesdeAyer(servidor, { ruta: '/cliente/nuevo' });
    dice(T.paraGuardar);
    expect(await boton(GUARDAR)).toBeDisabled();
    await llenar('Doña Rosa', '900111222');
    await pulsar(GUARDAR);
    expect(servidor.de('crear_cliente')).toEqual([]);
    await vuelveLaSenal(servidor);
    noDice(T.paraGuardar);
    expect(await escrito(NOMBRE)).toBe('Doña Rosa');
    expect(await boton(GUARDAR)).toBeEnabled();
    await pulsar(GUARDAR);
    expect(nuevos()).toMatchObject([{ nombre: 'Doña Rosa', celular: '900111222' }]);
  });
});

describe('en 360 × 640 con el teclado abierto', () => {
  it('se ven las dos casillas, el aviso y «Guardar cliente», sin las ayudas', async () => {
    medirDe(360, 640);
    await nuevo();
    await llenar('Doña Rosa', '98765');
    await pulsar(GUARDAR);
    await saleElTeclado();
    noDice('Como tú le dices', 'Solo si te lo dio');
    dice(T.celularMal);
    expect(
      escondidos(await campo(NOMBRE), await campo(CELULAR), await boton(GUARDAR)),
    ).toEqual([]);
  });
});

describe('CA-25 · «Corregir cliente»', () => {
  const RUTA = `/cliente/${CARMEN.id}`;
  /** Desde su cuenta, con el lápiz. */
  async function corrigiendo() {
    const app = await abrirEn(servidor, '/fiados');
    await pulsar(persona('Sra. Carmen'));
    await pulsar('Corregir a Sra. Carmen');
    await campo(NOMBRE);
    return app;
  }

  it('viene llena, y lo corregido se ve enseguida en su cuenta y en la lista', async () => {
    const app = await corrigiendo();
    dice('Corregir cliente');
    expect(await escrito(NOMBRE)).toBe('Sra. Carmen');
    expect(String(await escrito(CELULAR)).replace(/\s/g, '')).toBe('987654321');
    await escribir(NOMBRE, 'Sra. Carmen del 302');
    // Sin esperar a la siguiente bajada.
    servidor.responder('listar_clientes', ...Array.from({ length: 5 }, () => 'sin_conexion' as const));
    await pulsar(CAMBIOS);
    expect(app.getPathname()).toBe(`/cuenta/${CARMEN.id}`);
    dice('Sra. Carmen del 302', '987 654 321', 'Te debe S/ 12.50');
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/fiados');
    expect(quienes()[0]).toBe('Sra. Carmen del 302');
    expect(servidor.de('corregir_cliente').map(cuerpoDe)).toEqual([
      { nombre: 'Sra. Carmen del 302', celular: '987654321', edicion: 1 },
    ]);
  });

  it('vaciar el celular se lo quita', async () => {
    await corrigiendo();
    await escribir(CELULAR, '');
    await pulsar(CAMBIOS);
    expect(servidor.cliente(CARMEN.id)).toMatchObject({ nombre: 'Sra. Carmen', celular: null });
  });

  it('con 409 lo dice, lo escrito sigue ahí, y guardar otra vez lo deja', async () => {
    const app = await corrigiendo();
    servidor.otroCelularCorrige(CARMEN.id, { nombre: 'Doña Carmen', celular: '900111222' });
    await escribir(NOMBRE, 'Sra. Carmen del 302');
    await pulsar(CAMBIOS);
    dice(MENSAJE.clienteCambiado);
    expect(app.getPathname()).toBe(RUTA);
    expect(await escrito(NOMBRE)).toBe('Sra. Carmen del 302');
    expect(servidor.cliente(CARMEN.id).nombre).toBe('Doña Carmen');
    await pulsar(CAMBIOS);
    expect(servidor.cliente(CARMEN.id)).toMatchObject({
      nombre: 'Sra. Carmen del 302', celular: '987654321', edicion: 3,
    });
    expect(app.getPathname()).toBe(`/cuenta/${CARMEN.id}`);
  });

  it('una bajada mientras se escribe no cambia lo escrito', async () => {
    await corrigiendo();
    await escribir(NOMBRE, 'Sra. Carmen del 302');
    servidor.otroCelularCorrige(CARMEN.id, { nombre: 'Doña Carmen' });
    await avanzar(31_000);
    expect(await escrito(NOMBRE)).toBe('Sra. Carmen del 302');
    // Lo que cambió el otro celular no se pisa sin avisar.
    await pulsar(CAMBIOS);
    dice(MENSAJE.clienteCambiado);
    expect(servidor.cliente(CARMEN.id).nombre).toBe('Doña Carmen');
  });

  it('con el nombre de otra persona no guarda', async () => {
    const app = await corrigiendo();
    await escribir(NOMBRE, 'lucia peña');
    await pulsar(CAMBIOS);
    dice(T.nombreRepetido('Lucía Peña'));
    expect(servidor.de('corregir_cliente')).toEqual([]);
    await pulsar(T.verCuenta);
    expect(app.getPathname()).toBe(`/cuenta/${LUCIA.id}`);
  });

  it('sin respuesta lo dice con su botón, sin hablar de crear; tocar otra vez lo deja', async () => {
    const app = await corrigiendo();
    await escribir(NOMBRE, 'Sra. Carmen del 302');
    // El servidor lo guardó, pero el celular no lo supo.
    servidor.responder('corregir_cliente', 'se_pierde');
    await pulsar(CAMBIOS);
    dice(T.sinRespuestaAlCorregir);
    noDice('Guardar cliente', 'no se crea dos veces');
    expect(app.getPathname()).toBe(RUTA);
    expect(await escrito(NOMBRE)).toBe('Sra. Carmen del 302');
    await pulsar(CAMBIOS);
    expect(app.getPathname()).toBe(`/cuenta/${CARMEN.id}`);
    expect(servidor.cliente(CARMEN.id)).toMatchObject({ nombre: 'Sra. Carmen del 302', edicion: 2 });
  });

  it('CA-7 · si no es el dueño, dice lo del servidor', async () => {
    await corrigiendo();
    await escribir(NOMBRE, 'Sra. Carmen del 302');
    servidor.responder('corregir_cliente', error(403, 'solo_dueno', MENSAJE.soloDueno));
    await pulsar(CAMBIOS);
    dice(MENSAJE.soloDueno);
    expect(await escrito(NOMBRE)).toBe('Sra. Carmen del 302');
  });

  it('sin internet no deja guardar', async () => {
    await sinInternetDesdeAyer(servidor, { ruta: RUTA });
    expect(await escrito(NOMBRE)).toBe('Sra. Carmen');
    dice(T.paraGuardar);
    expect(await boton(CAMBIOS)).toBeDisabled();
  });
});

describe('CA-29 · los enlaces', () => {
  const CONSULTA =
    'nombre=MarcaAjena&celular=964646464&nombreEscrito=MarcaAjena&texto=MarcaAjena&q=MarcaAjena&guardar=si&elegido=si';
  const sinRastro = () => {
    expect(leido()).not.toMatch(/MarcaAjena|964/);
    expect(servidor.de('crear_cliente')).toEqual([]);
    expect(servidor.de('corregir_cliente')).toEqual([]);
  };

  it('a «Cliente nuevo»: las casillas siguen vacías', async () => {
    await abrirEn(servidor, `/cliente/nuevo?${CONSULTA}`);
    expect(await escrito(NOMBRE)).toBeFalsy();
    expect(await escrito(CELULAR)).toBeFalsy();
    sinRastro();
  });

  it('a corregir: se ve lo guardado', async () => {
    await abrirEn(servidor, `/cliente/${CARMEN.id}?${CONSULTA}`);
    expect(await escrito(NOMBRE)).toBe('Sra. Carmen');
    sinRastro();
  });

  it.each([idDeCliente(99), 'MarcaAjena'])('a corregir a alguien que no está (%s)', async (id) => {
    await abrirEn(servidor, `/cliente/${id}?${CONSULTA}`);
    await seLee(T.noExiste);
    expect(hay(CAMBIOS) + hay(GUARDAR)).toBe(0);
    sinRastro();
  });
});
