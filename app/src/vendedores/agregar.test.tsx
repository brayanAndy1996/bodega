// CA-15 y CA-17 (spec 023) · «Agregar vendedor» y «Código para María» (contrato/valores.md, «Textos» y «El
// mensaje»; docs/diseno 49 y 50): fila por fila, lo que sale por WhatsApp y que el código no quede en ningún
// sitio al salir de su pantalla.
import { router } from 'expo-router';
import { act, fireEvent } from 'expo-router/testing-library';

import { leerCodigo } from '../acceso/codigo';
import {
  avanzar,
  avisos,
  campo,
  error,
  escribir,
  MENSAJE,
  ocupados,
  prepararCelular,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { VENCIDA } from '../acceso/tests/plan';
import { EL_28, idDeVendedor, MARIA, MAXIMILIANO, ROSA } from '../acceso/tests/vendedores';
import { cerrarApp } from '../productos/tests/catalogo';
import { teclaAtras } from '../productos/tests/stock';
import { diceEnOrden, hayBoton, noDice, toqueSeco } from '../ventas/tests/anular';
import { boton, cerrar, pulsar, reiniciar, seLee } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import {
  abrirComoDueno,
  agregando,
  alAbrir,
  CODIGO,
  conElCodigo,
  dondeQueda,
  enPersona,
  filaDe,
  guardadoEn,
  llenarVendedor,
  mensajeAlVendedor,
  PIN,
  quienes,
  type Servidor,
  T,
  textosSueltos,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: Servidor;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_28);
  servidor = prepararCelular();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const agregados = () => servidor.de('agregar_vendedor');
const idsAgregados = () => agregados().map((p) => p.ruta.split('/').pop());

describe('CA-15 · «Agregar vendedor»', () => {
  it('sus textos en orden, las casillas vacías y sus teclados', async () => {
    const app = await agregando(servidor);
    expect(app.getPathname()).toBe('/vendedores/nuevo');
    diceEnOrden(T.agregar, T.nombre, T.celular, '+51', T.pin, T.teLoPedimos, T.crearCodigo);
    for (const casilla of [T.nombre, T.celular, T.pin]) {
      const { props } = await campo(casilla);
      expect([casilla, props.value ?? '']).toEqual([casilla, '']);
      expect([casilla, Boolean(props.secureTextEntry)]).toEqual([casilla, casilla === T.pin]);
    }
    expect(['number-pad', 'numeric']).toContain((await campo(T.pin)).props.keyboardType);
    expect(avisos()).toEqual([]);
  });

  it('con algo sin llenar no sale nada', async () => {
    await agregando(servidor);
    await pulsar(T.crearCodigo);
    await llenarVendedor({ pin: '48021' });
    await pulsar(T.crearCodigo);
    expect(agregados()).toEqual([]);
  });

  it('manda lo escrito y el PIN del dueño, y muestra el código; María queda en la lista', async () => {
    const app = await conElCodigo(servidor);
    expect(agregados()).toHaveLength(1);
    const { nombre, celular, pin, ...otros } = agregados()[0]!.cuerpo!;
    expect([nombre, celular!.replace(/ /g, ''), pin, otros]).toEqual(['María', '900000002', PIN, {}]);
    await pulsar(T.listo);
    expect(app.getPathname()).toBe('/vendedores');
    await avanzar(300);
    await seLee(T.vendedores(1), T.venceManana);
    expect(quienes()).toEqual(['María']);
  });

  it.each([
    ['con acceso', MARIA],
    ['sin acceso', { ...MARIA, estado: 'sin_acceso' as const }],
  ])('ese número ya está en la lista, %s: dice de quién, y no sale nada', async (_, maria) => {
    await agregando(servidor, [maria, MAXIMILIANO]);
    await llenarVendedor({ nombre: 'Ana', celular: '900000002' });
    await pulsar(T.crearCodigo);
    await seLee(T.yaEsDe('María'));
    expect(agregados()).toEqual([]);
    // Con otro número, sí.
    await escribir(T.celular, '900 000 005');
    await pulsar(T.crearCodigo);
    await seLee(T.codigoPara('Ana'));
  });

  it('con el PIN errado lo dice, no guarda nada, y con el bueno sigue', async () => {
    await agregando(servidor);
    await llenarVendedor({ pin: '111111' });
    await pulsar(T.crearCodigo);
    await seLee(MENSAJE.pinActualErrado);
    expect(servidor.vendedores).toEqual([]);
    noDice(T.codigo);
    await escribir(T.pin, PIN);
    await pulsar(T.crearCodigo);
    await seLee(T.codigoPara('María'), T.codigo);
    expect(servidor.vendedores).toHaveLength(1);
  });

  it.each<[string, () => void, string]>([
    ['un número con cuenta en otra bodega', () => servidor.conOtraCuenta.add('900000002'), MENSAJE.numeroDeOtraCuenta],
    ['el vendedor 11', () => (servidor.topeDeVendedores = 1), MENSAJE.topeDeVendedores],
    ['ya se había guardado con otros datos', () =>
      servidor.responder('agregar_vendedor', error(409, 'vendedor_ya_guardado', MENSAJE.vendedorYaGuardado)), MENSAJE.vendedorYaGuardado],
    ['el nombre', () =>
      servidor.responder('agregar_vendedor', error(422, 'nombre_de_vendedor_invalido', MENSAJE.nombreDeVendedorInvalido)), MENSAJE.nombreDeVendedorInvalido],
    ['el celular', () =>
      servidor.responder('agregar_vendedor', error(422, 'celular_invalido', MENSAJE.celularInvalido)), MENSAJE.celularInvalido],
    ['cinco PIN errados', () =>
      servidor.responder('agregar_vendedor', error(429, 'demasiados_intentos', MENSAJE.demasiados, 900)), MENSAJE.demasiados],
    ['pasó a «Solo ver» mientras escribía', () => servidor.vence(VENCIDA), MENSAJE.soloVer],
  ])('%s: el mensaje del servidor, sin perder lo escrito ni mostrar un código', async (_, poner, mensaje) => {
    await agregando(servidor, [{ ...MAXIMILIANO }]);
    await llenarVendedor();
    poner();
    await pulsar(T.crearCodigo);
    await avanzar(300);
    await seLee(mensaje);
    noDice(T.codigo, T.codigoPara('María'));
    expect((await campo(T.nombre)).props.value).toBe('María');
    expect(quienes().length + servidor.vendedores!.length).toBe(1);
  });

  it('sin respuesta no se sabe si se guardó; otro toque no la repite', async () => {
    servidor.responder('agregar_vendedor', 'se_pierde');
    await agregando(servidor);
    await llenarVendedor();
    await pulsar(T.crearCodigo);
    await avanzar(300);
    await seLee(T.noSabemos);
    await pulsar(T.crearCodigo);
    await avanzar(500);
    // El primero murió al crear el segundo: se ve el que vale.
    await seLee(T.codigoPara('María'), '2222 3333 4444');
    const [uno, dos] = idsAgregados();
    expect([idsAgregados().length, uno === dos, servidor.vendedores!.length]).toEqual([2, true, 1]);
  });

  it('si la sesión del dueño ya no vale, va al ingreso con el motivo y no se agrega a nadie', async () => {
    const app = await agregando(servidor);
    servidor.responder('agregar_vendedor', error(401, 'sesion_cerrada', MENSAJE.pinRestablecido));
    await llenarVendedor();
    await pulsar(T.crearCodigo);
    await avanzar(1000);
    expect(app.getPathname()).toBe('/ingreso');
    expect(avisos()).toEqual([MENSAJE.pinRestablecido]);
    noDice(T.codigo, 'María');
    expect([agregados().length, servidor.vendedores]).toEqual([1, []]);
    expect(router.canGoBack()).toBe(false);
  });

  it('dos toques son un pedido, y mientras espera se dice ocupado', async () => {
    const soltar = servidor.retener('agregar_vendedor');
    await agregando(servidor);
    await llenarVendedor();
    const crear = await boton(T.crearCodigo);
    await fireEvent.press(crear);
    await toqueSeco(crear);
    await avanzar(300);
    expect(agregados()).toHaveLength(1);
    expect(ocupados()).toHaveLength(1);
    soltar('normal');
    await avanzar(300);
    await seLee(T.codigoPara('María'));
  });

  it('agregar a otra persona después no reusa el `id` ni deja nada escrito', async () => {
    await conElCodigo(servidor);
    await pulsar(T.listo);
    await pulsar(T.agregar);
    for (const casilla of [T.nombre, T.celular, T.pin]) {
      expect((await campo(casilla)).props.value ?? '').toBe('');
    }
    await llenarVendedor({ nombre: 'Ana', celular: '900000005' });
    await pulsar(T.crearCodigo);
    await seLee(T.codigoPara('Ana'));
    expect(new Set(idsAgregados()).size).toBe(2);
  });
});

describe('CA-15 · «Código para María»', () => {
  it('el código agrupado, hasta cuándo sirve y qué hacer con él, en orden y sin «Volver»', async () => {
    await conElCodigo(servidor);
    diceEnOrden(T.codigoPara('María'), T.codigo, T.vence, T.conEl, T.enviar, T.listo, T.alSalir);
    expect(textosSueltos()).toContain(T.codigo);
    noDice(T.mientras, T.noSeAbrio);
    // Se sale con «Listo»: el código no se vuelve a mostrar (docs/diseno 50).
    expect(hayBoton('Volver')).toBe(false);
  });

  it.each([
    ['ya tenía PIN', MARIA, T.crearOtro, true],
    ['se le devuelve el acceso', ROSA, T.volverADar, true],
    ['todavía no lo creó', MAXIMILIANO, T.crearOtro, false],
  ])('%s: dice si vale el de antes', async (_, persona, dar, tenia) => {
    await enPersona(servidor, persona);
    await escribir(T.escribeTuPin, PIN);
    await pulsar(dar);
    await seLee(T.codigoPara(persona.nombre), T.codigo);
    if (tenia) diceEnOrden(T.conEl, T.mientras, T.enviar);
    else noDice(T.mientras);
  });
});

describe('CA-15 · «Enviar por WhatsApp»', () => {
  let whatsapp: ReturnType<typeof alAbrir>;
  beforeEach(() => {
    whatsapp = alAbrir();
  });

  it('abre el chat de María con el mensaje, letra por letra, y sin pasar por el navegador', async () => {
    await conElCodigo(servidor);
    await pulsar(T.enviar);
    expect(whatsapp.enviados()).toEqual([
      { antes: 'whatsapp://send', phone: '51900000002', text: mensajeAlVendedor() },
    ]);
    // Al volver de WhatsApp sigue ahí, por si no se envió.
    await volverDelFondo(60);
    await seLee(T.codigo);
    noDice(T.noSeAbrio);
  });

  it('si no se abre, lo dice y el código sigue a la vista; no prueba con un enlace web', async () => {
    whatsapp.mal();
    const app = await conElCodigo(servidor);
    await pulsar(T.enviar);
    await seLee(T.noSeAbrio, T.codigo);
    expect(whatsapp.enviados().map(({ antes }) => antes)).toEqual(['whatsapp://send']);
    // El error de Android trae el enlace entero.
    expect(guardadoEn(app, CODIGO)).toEqual([]);
  });

  // Con algún número en el nombre el mensaje no lo dice: el lector podría tomarlo por el código.
  it.each([
    ['María', true],
    ['O’Higgins & Cía.', true],
    ['María 2', false],
    ['María José del 302', false],
    ['Tía 900 000 002', false],
    ['María 555566667777', false],
    ['5555 6666 7777', false],
  ])(
    'el mensaje entero de «%s» lo entiende quien lo pega en «Crear mi PIN nuevo»',
    async (nombre, loDice) => {
      await agregando(servidor);
      await llenarVendedor({ nombre });
      await pulsar(T.crearCodigo);
      await seLee(T.codigoPara(nombre));
      await pulsar(T.enviar);
      const text = whatsapp.enviados()[0]?.text ?? '';
      expect(text).toBe(mensajeAlVendedor(loDice ? nombre : null));
      expect(leerCodigo(text)).toBe(CODIGO);
    },
  );

  it('con el que se creó en segundo lugar, el mensaje lleva el que vale', async () => {
    servidor.responder('agregar_vendedor', 'se_pierde');
    await agregando(servidor);
    await llenarVendedor();
    await pulsar(T.crearCodigo);
    await pulsar(T.crearCodigo);
    await pulsar(T.enviar);
    expect(whatsapp.enviados()).toMatchObject([{ text: mensajeAlVendedor('María', '2222 3333 4444') }]);
  });
});

describe('CA-17 · el código no queda en ningún sitio', () => {
  type App = Parameters<typeof dondeQueda>[0];
  const nadaQueda = (app: App) => {
    expect(dondeQueda(app, CODIGO)).toEqual([]);
    expect(dondeQueda(app, PIN)).toEqual([]);
  };

  it('mientras se ve, está solo en la pantalla: ni guardado, ni en la dirección, ni en la consola', async () => {
    const app = await conElCodigo(servidor);
    await seLee(T.codigo);
    expect(guardadoEn(app, CODIGO)).toEqual([]);
    expect(guardadoEn(app, PIN)).toEqual([]);
  });

  it('con «Listo» se va: no está en la lista, ni en María, ni en «Agregar vendedor»', async () => {
    const app = await conElCodigo(servidor);
    await pulsar(T.listo);
    nadaQueda(app);
    await pulsar(filaDe('María'));
    nadaQueda(app);
    await pulsar('Volver');
    await pulsar(T.agregar);
    nadaQueda(app);
  });

  it('con la tecla «atrás» también, y no se vuelve al formulario lleno', async () => {
    const atras = teclaAtras();
    const app = await conElCodigo(servidor);
    await atras();
    // Si la pantalla no deja salir así, se sale con «Listo».
    if (hayBoton(T.listo)) await pulsar(T.listo);
    nadaQueda(app);
  });

  it('desde la pantalla de María, al volver a ella tampoco: ni el código ni el PIN', async () => {
    const app = await enPersona(servidor);
    await escribir(T.escribeTuPin, PIN);
    await pulsar(T.crearOtro);
    await seLee(T.codigo);
    await pulsar(T.listo);
    nadaQueda(app);
    if (app.getPathname() === '/vendedores') await pulsar(filaDe('María'));
    await campo(T.escribeTuPin);
    nadaQueda(app);
  });

  it('un enlace abre otra pantalla encima: debajo tampoco queda, y al volver no está', async () => {
    const app = await conElCodigo(servidor);
    await act(() => router.navigate('/tiquetera'));
    await avanzar(500);
    expect(app.getPathname()).toBe('/tiquetera');
    nadaQueda(app);
    await act(() => router.back());
    await avanzar(500);
    nadaQueda(app);
  });

  it('se cierra la app con el código a la vista: al abrirla no está', async () => {
    await conElCodigo(servidor);
    await cerrar();
    const app = await reiniciar(EL_28 + 60_000);
    await avanzar(1000);
    nadaQueda(app);
  });

  it('llega cuando ya se salió de «Agregar vendedor»: no se muestra encima de otra pantalla', async () => {
    const soltar = servidor.retener('agregar_vendedor');
    const app = await agregando(servidor);
    await llenarVendedor();
    await pulsar(T.crearCodigo);
    // Si la pantalla no deja volver mientras espera, tampoco hay nada que esconder.
    await fireEvent.press(await boton('Volver'));
    await avanzar(300);
    const salio = app.getPathname() !== '/vendedores/nuevo';
    soltar('normal');
    await avanzar(500);
    if (salio) nadaQueda(app);
    else await seLee(T.codigo);
  });

  it('un enlace con un código o un `id` no muestra ninguno', async () => {
    const app = await abrirComoDueno(servidor, {
      ruta: `/vendedores/nuevo?codigo=${CODIGO}&nombre=Ajeno&id=${idDeVendedor(2)}`,
    });
    await campo(T.nombre);
    noDice(T.codigo, 'Ajeno');
    await llenarVendedor({ nombre: 'Ana', celular: '900000005' });
    await pulsar(T.crearCodigo);
    await seLee(T.codigoPara('Ana'));
    expect(idsAgregados()).not.toContain(idDeVendedor(2));
    expect(app.getPathname()).not.toContain(idDeVendedor(2));
  });
});
