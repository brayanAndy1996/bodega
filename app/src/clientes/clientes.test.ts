// Ordenar, buscar, reconocer a alguien repetido, crear y corregir (spec 010, CA-17, CA-19, CA-20,
// CA-23, CA-25 y CA-27; plan.md, «Contratos»; contrato/valores.md, «Orden y búsqueda» y
// «Guardar un cliente»). Sin pantallas.
import type { DatosCliente } from '@mi-bodega/cliente';

import {
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { AJENA, correr } from '../productos/tests/catalogo';
import { encenderEntera, encenderSola, type Proceso, salirEntera } from '../ventas/tests/proceso';
import { AHORA } from '../ventas/tests/hechas';
import { irA, terminar, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  ANGEL,
  CARMEN,
  type ClienteQueSeVe,
  CLIENTES,
  guardado,
  idDeCliente,
  JULIO,
  losClientes,
  LUCIA,
  muchosClientes,
  rastrosDe,
  seVeComo,
  unCliente,
} from './tests/clientes';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const nombres = (lista: ClienteQueSeVe[]) => lista.map((c) => c.nombre);
const ver = (...clientes: (typeof CARMEN)[]) => clientes.map((c) => seVeComo(c));

describe('el orden', () => {
  it('CA-16 · `paraCobrar`: a quien se le fió hace menos, y después los demás por nombre', () => {
    const beto = unCliente(5, { nombre: 'beto' });
    const zoila = unCliente(6, { nombre: 'Zoila' });
    const lista = Object.freeze(ver(zoila, JULIO, beto, LUCIA, ANGEL, CARMEN));
    const { paraCobrar } = losClientes();
    // De ayer, de hace 2 días y de hace 5; y luego Ángel, beto y Zoila, sin mirar la tilde.
    expect(nombres(paraCobrar(lista as ClienteQueSeVe[]))).toEqual([
      'Sra. Carmen', 'Lucía Peña', 'Don Julio del 302', 'Ángel Quispe', 'beto', 'Zoila',
    ]);
  });

  it('CA-23 · `paraFiados`: por deuda; si empatan, por nombre; los que no deben, al final', () => {
    const beto = unCliente(5, { nombre: 'beto', deuda: 850 });
    const zoila = unCliente(6, { nombre: 'Zoila' });
    const lista = Object.freeze(ver(zoila, LUCIA, ANGEL, JULIO, beto, CARMEN));
    const { paraFiados } = losClientes();
    expect(nombres(paraFiados(lista as ClienteQueSeVe[]))).toEqual([
      'Sra. Carmen', 'beto', 'Don Julio del 302', 'Lucía Peña', 'Ángel Quispe', 'Zoila',
    ]);
  });

  it('sin nadie, nadie', () => {
    const { paraCobrar, paraFiados, buscarClientes } = losClientes();
    expect([paraCobrar([]), paraFiados([]), buscarClientes([], 'ana')]).toEqual([[], [], []]);
  });
});

describe('CA-19 · `buscarClientes`', () => {
  const LISTA = () => ver(JULIO, LUCIA, CARMEN, ANGEL);

  it.each<[string, string[]]>([
    ['carmen', ['Sra. Carmen']],
    ['LUCÍA', ['Lucía Peña']],
    ['lucia pena', ['Lucía Peña']],
    ['peña lucía', ['Lucía Peña']],
    ['angel', ['Ángel Quispe']],
    ['  sra   car ', ['Sra. Carmen']],
    ['302', ['Don Julio del 302']],
    ['julio 302', ['Don Julio del 302']],
    ['julio 303', []],
    ['carmen lucia', []],
    // Por el celular: 3 cifras seguidas o más, en cualquier lugar.
    ['321', ['Sra. Carmen']],
    ['987654321', ['Sra. Carmen']],
    ['345', ['Lucía Peña']],
    ['678', ['Lucía Peña']],
    ['98', []],
    ['999', []],
    ['juana', []],
  ])('«%s»', (texto, salen) => {
    expect(nombres(losClientes().buscarClientes(LISTA(), texto))).toEqual(salen);
  });

  it.each(['', '   '])('sin escribir nada («%s») están todos, en el mismo orden', (texto) => {
    expect(losClientes().buscarClientes(LISTA(), texto)).toEqual(LISTA());
  });

  it('conserva el orden que traían', () => {
    const { buscarClientes } = losClientes();
    const una = LISTA();
    const alReves = [...una].reverse();
    // «e» está en los cuatro.
    expect(buscarClientes(una, 'e')).toEqual(una);
    expect(buscarClientes(alReves, 'e')).toEqual(alReves);
  });

  it('entre 5 000, encuentra a la persona por su nombre y por su celular', () => {
    const muchos = ver(...muchosClientes(4999), { ...CARMEN, id: idDeCliente(5000) });
    const { buscarClientes } = losClientes();
    expect(nombres(buscarClientes(muchos, 'cármen'))).toEqual(['Sra. Carmen']);
    expect(nombres(buscarClientes(muchos, '654321'))).toEqual(['Sra. Carmen']);
  });
});

describe('CA-20 · `parecidoA`', () => {
  const LISTA = () => ver(...CLIENTES);

  it.each<[string, DatosCliente, string | null]>([
    ['el mismo nombre', { nombre: 'Sra. Carmen' }, 'Sra. Carmen por nombre'],
    ['sin mirar mayúsculas', { nombre: 'SRA. CARMEN', celular: null }, 'Sra. Carmen por nombre'],
    ['ni tildes', { nombre: 'lucia pena' }, 'Lucía Peña por nombre'],
    ['ni espacios de sobra, que el servidor quita', { nombre: '  Sra.  Carmen ' }, 'Sra. Carmen por nombre'],
    ['el mismo celular', { nombre: 'Rosa', celular: '912345678' }, 'Lucía Peña por celular'],
    ['escrito de otra forma', { nombre: 'Rosa', celular: '+51 912-345-678' }, 'Lucía Peña por celular'],
    ['un nombre que lo contiene', { nombre: 'Sra. Carmen del 302' }, null],
    ['otra persona, sin celular como otros dos', { nombre: 'Rosa', celular: null }, null],
    ['otra persona', { nombre: 'Rosa', celular: '900111222' }, null],
    ['un celular a medio escribir', { nombre: 'Rosa', celular: '912' }, null],
  ])('%s', (_, datos, sale) => {
    const parecido = losClientes().parecidoA(datos, LISTA());
    expect(parecido && `${parecido.cliente.nombre} por ${parecido.por}`).toBe(sale);
  });

  it('CA-25 · al corregir, nadie choca consigo mismo, pero sí con otro', () => {
    const { parecidoA } = losClientes();
    const datos = { nombre: 'sra. carmen', celular: '987654321' };
    expect(parecidoA(datos, LISTA(), CARMEN.id)).toBeNull();
    expect(parecidoA(datos, LISTA(), LUCIA.id)).toMatchObject({ cliente: { id: CARMEN.id } });
  });
});

describe('guardar', () => {
  const NUEVO = idDeCliente(77);
  const ROSA: DatosCliente = { nombre: 'Rosa inventada', celular: '900111222' };
  let servidor: ReturnType<typeof prepararCelular>;
  let app: Proceso;
  beforeEach(async () => {
    jest.useFakeTimers();
    irA(AHORA);
    servidor = prepararCelular();
    servidor.productos = TIENDA_POR_KILO;
    servidor.clientes = CLIENTES;
    app = await encenderEntera();
  });
  afterEach(async () => {
    await correr();
    app.matar();
    expect(servidor.violaciones).toEqual([]);
    expect([...expuestoEnAlgunLado('Rosa'), ...expuestoEnAlgunLado('900111222')]).toEqual([]);
    jest.useRealTimers();
    jest.restoreAllMocks();
  });
  const crear = (datos = ROSA, id = NUEVO) => terminar(app.clientes.guardarNuevo(id, datos));
  const corregir = (id: string, edicion: number, datos: DatosCliente) =>
    terminar(app.clientes.corregir(id, { ...datos, edicion }));

  describe('CA-20 · `guardarNuevo`', () => {
    it('queda en el servidor y en la lista enseguida, sin esperar a la bajada', async () => {
      servidor.responder('listar_clientes', ...Array<Respuesta>(5).fill('sin_conexion'));
      const quedo = await crear();
      expect(quedo).toEqual({ estado: 'listo', cliente: servidor.cliente(NUEVO) });
      expect(servidor.cliente(NUEVO)).toMatchObject({ ...ROSA, deuda: 0 });
      expect(guardado(app, { id: NUEVO })).toEqual(servidor.cliente(NUEVO));
    });

    it('sin respuesta, tocar otra vez crea a uno solo', async () => {
      servidor.responder('crear_cliente', 'se_pierde');
      await expect(crear()).resolves.toEqual({ estado: 'sin_conexion' });
      await expect(crear()).resolves.toMatchObject({ estado: 'listo', cliente: { id: NUEVO } });
      expect(servidor.clientes).toHaveLength(CLIENTES.length + 1);
    });

    it('sin respuesta, y al volver con otro nombre: dice cuál quedó y se le puede elegir', async () => {
      servidor.responder('crear_cliente', 'se_pierde');
      await crear();
      servidor.responder('listar_clientes', ...Array<Respuesta>(5).fill('sin_conexion'));
      await expect(crear({ ...ROSA, nombre: 'Rosa del 101' })).resolves.toEqual({
        estado: 'ya_estaba',
        cliente: servidor.cliente(NUEVO),
        mensaje: 'Este cliente ya se había guardado con otros datos. Quedaron los primeros.',
      });
      expect(servidor.cliente(NUEVO).nombre).toBe('Rosa inventada');
      // «Elegir a…» solo sirve si ya está en la lista: `confirmar` no fía a otros.
      expect(guardado(app, { id: NUEVO })).toEqual(servidor.cliente(NUEVO));
    });
  });

  describe('CA-25 · `corregir`', () => {
    it('se ve enseguida, y sigue al abrir la app sin internet', async () => {
      servidor.responder('listar_clientes', ...Array<Respuesta>(5).fill('sin_conexion'));
      const quedo = await corregir(CARMEN.id, 1, { nombre: 'Sra. Carmen del 302', celular: null });
      const ahora = { ...CARMEN, nombre: 'Sra. Carmen del 302', celular: null, edicion: 2 };
      expect(quedo).toMatchObject({ estado: 'listo', cliente: { ...ahora, version: 1005 } });
      expect(guardado(app, CARMEN)).toEqual({ ...ahora, version: 1005 });
      await correr();
      app.matar();
      servidor.cortado = true;
      app = await encenderEntera();
      expect(guardado(app, CARMEN)).toEqual({ ...ahora, version: 1005 });
    });

    it('con 409, el de ahora; guardar otra vez con su `edicion` deja lo escrito', async () => {
      servidor.otroCelularCorrige(CARMEN.id, { nombre: 'Doña Carmen' });
      const escrito = { nombre: 'Sra. Carmen del 302', celular: '987654321' };
      const choque = await corregir(CARMEN.id, 1, escrito);
      expect(choque).toEqual({
        estado: 'cambiado',
        cliente: servidor.cliente(CARMEN.id),
        mensaje:
          'Este cliente cambió mientras lo escribías. Si guardas otra vez, queda lo que escribiste.',
      });
      expect(servidor.cliente(CARMEN.id)).toMatchObject({ nombre: 'Doña Carmen', edicion: 2 });
      await expect(corregir(CARMEN.id, 2, escrito)).resolves.toMatchObject({
        estado: 'listo',
        cliente: { ...escrito, edicion: 3 },
      });
    });
  });

  describe.each(['guardarNuevo', 'corregir'] as const)('`%s` nunca lanza', (cual) => {
    const operacion = cual === 'guardarNuevo' ? 'crear_cliente' : 'corregir_cliente';
    const hacer = () => (cual === 'guardarNuevo' ? crear() : corregir(CARMEN.id, 1, ROSA));

    it.each<[number, string, string]>([
      [403, 'solo_dueno', MENSAJE.soloDueno],
      [404, 'cliente_no_existe', 'Ese cliente no está en tu bodega.'],
      [
        422,
        'nombre_de_cliente_invalido',
        'Escribe el nombre del cliente con letras o números, 40 como máximo.',
      ],
      [422, 'celular_invalido', MENSAJE.celularInvalido],
      [503, 'no_disponible', MENSAJE.noDisponible],
    ])('%i %s: «fallo» con su mensaje, y la lista no cambia', async (status, codigo, mensaje) => {
      servidor.responder(operacion, error(status, codigo, mensaje));
      await expect(hacer()).resolves.toEqual({ estado: 'fallo', mensaje });
      expect(app.catalogo.verCatalogo().clientes).toHaveLength(CLIENTES.length);
      expect(guardado(app, CARMEN)).toEqual(CARMEN);
    });

    it.each<[string, Respuesta]>([
      ['sin red', 'sin_conexion'],
      ['con la respuesta de otro cliente', { status: 200, cuerpo: LUCIA }],
      ['con un aviso del wifi', { status: 200, cuerpo: { ok: true } }],
    ])('%s: «sin_conexion»', async (_, respuesta) => {
      servidor.responder(operacion, respuesta);
      await expect(hacer()).resolves.toEqual({ estado: 'sin_conexion' });
      expect(guardado(app, CARMEN)).toEqual(CARMEN);
    });

    it('CA-26 · con la sesión cerrada por el servidor: «cerrada», y no queda ningún nombre', async () => {
      servidor.responder(operacion, error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
      await expect(hacer()).resolves.toEqual({ estado: 'cerrada' });
      expect(app.catalogo.verCatalogo()).toMatchObject({
        clientes: [], fallo: { codigo: 'sesion_cerrada' },
      });
      expect(rastrosDe('Carmen', '987654321', 'Rosa')).toEqual([]);
    });

    it('CA-27 · si mientras tanto se sale o entra otra bodega: «cerrada», y se descarta', async () => {
      const soltar = servidor.retener(operacion);
      const guardando =
        cual === 'guardarNuevo'
          ? app.clientes.guardarNuevo(NUEVO, ROSA)
          : app.clientes.corregir(CARMEN.id, { ...ROSA, edicion: 1 });
      await correr();
      await salirEntera(app);
      servidor.clientes = [LUCIA];
      void app.catalogo.abrirCatalogo(AJENA, app.ventas.abrirVentas(AJENA));
      await correr();
      soltar({
        status: 200,
        cuerpo: { ...CARMEN, ...ROSA, id: cual === 'corregir' ? CARMEN.id : NUEVO, version: 9000 },
      });
      await expect(terminar(guardando)).resolves.toEqual({ estado: 'cerrada' });
      expect(app.catalogo.verCatalogo().clientes).toEqual([LUCIA]);
      expect(rastrosDe('Rosa')).toEqual([]);
    });

    it('sin sesión: «cerrada», y no pide nada', async () => {
      app.matar();
      app = encenderSola();
      const antes = servidor.pedidos.length;
      await expect(hacer()).resolves.toEqual({ estado: 'cerrada' });
      expect(servidor.pedidos).toHaveLength(antes);
    });
  });
});
