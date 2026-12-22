// Lo común de «Llegó mercadería», «Corregir el stock» y «Contar» (spec 005): CA-20 (sin
// internet, doble toque, no cerrar mientras se envía) y CA-21 (sin respuesta, volver a abrir,
// `ya_guardado`), más `forma_cambiada` y `sesion_cerrada`.
import { fireEvent, screen } from 'expo-router/testing-library';

import {
  avanzar,
  campo,
  error,
  escribir,
  escrito,
  MENSAJE,
  prepararCelular,
  tocable,
  tocar,
  type OperacionDeStock,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { abrirDetalle, abrirLista, elegida, elegir, reabrirSinInternet, tarjeta } from './tests/pantallas';
import {
  abrirCorregir,
  abrirLlegada,
  botonDeHoja,
  casillaDeCantidad,
  cuantoEscrito,
  cuerpoDe,
  encima,
  enviar,
  escribirCuanto,
  otroDetalle,
  PAN,
  PAPA,
  parte,
  perderRespuesta,
  salirYEntrar,
  teclaAtras,
  tocablesDeEncima,
  TXT,
  VELA,
} from './tests/stock';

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

const PAGO = '¿Cuánto pagaste por todo? (opcional)';
const QUIEN = '¿A quién le compraste? (opcional)';
const MALOGRADO = 'Se malogró o se venció';

type Hoja = {
  nombre: string;
  titulo: string;
  ruta: string;
  url: string;
  operacion: OperacionDeStock;
  producto: typeof PAN;
  abrir: () => ReturnType<typeof abrirLlegada>;
  /** El botón del detalle que la abre. */
  entrar: () => Promise<void>;
  llenar: () => Promise<void>;
  boton: string;
  seConserva: () => Promise<void>;
  /** Cambia la cantidad ya enviada. */
  cambiar: () => Promise<void>;
  hay: number;
  /** Lo que dice el detalle si lo enviado ya se había guardado. */
  yaEstaba: string;
};

/** El detalle dice «Contar» o «Corregir» según ya se haya contado. */
async function tocarCorregir() {
  await tocable('Editar producto');
  const contado = screen.queryByRole('button', { name: 'Contar' }) === null;
  await tocar(contado ? 'Corregir' : 'Contar');
}

const HOJAS: Hoja[] = [
  {
    nombre: '«Llegó mercadería»',
    titulo: 'Llegó mercadería',
    ruta: '/llegada',
    url: '/v1/dueno/llegadas/',
    operacion: 'recibir_mercaderia_dueno',
    producto: PAN,
    abrir: () => abrirLlegada(servidor, PAN),
    entrar: () => tocar('Llegó más'),
    llenar: async () => {
      await escribirCuanto('50');
      await escribir(PAGO, '10.00');
      await escribir(QUIEN, 'Distribuidora Zafiro');
    },
    boton: 'Sumar 50 al stock',
    seConserva: async () => {
      expect(await cuantoEscrito()).toBe('50');
      expect(await escrito(PAGO)).toBe('10.00');
      expect(await escrito(QUIEN)).toBe('Distribuidora Zafiro');
    },
    cambiar: () => escribirCuanto('60'),
    hay: 96,
    yaEstaba:
      'Ya estaba guardado de antes. Ahora hay 96. Si llegó más, toca «Llegó más» otra vez.',
  },
  {
    nombre: '«Corregir el stock»',
    titulo: 'Corregir el stock',
    ruta: '/corregir',
    url: '/v1/correcciones/',
    operacion: 'corregir_stock',
    producto: PAN,
    abrir: () => abrirCorregir(servidor, PAN),
    entrar: tocarCorregir,
    llenar: async () => {
      await escribirCuanto('40');
      await elegir(MALOGRADO);
    },
    boton: 'Guardar: hay 40',
    seConserva: async () => {
      expect(await cuantoEscrito()).toBe('40');
      expect(await elegida(MALOGRADO)).toBe(true);
    },
    cambiar: () => escribirCuanto('41'),
    hay: 40,
    yaEstaba: 'Ya estaba guardado de antes. Ahora hay 40.',
  },
  {
    nombre: '«Contar»',
    titulo: 'Contar',
    ruta: '/corregir',
    url: '/v1/correcciones/',
    operacion: 'corregir_stock',
    producto: VELA,
    abrir: () => abrirCorregir(servidor, VELA),
    entrar: tocarCorregir,
    llenar: () => escribirCuanto('40'),
    boton: 'Guardar: hay 40',
    seConserva: async () => {
      expect(await cuantoEscrito()).toBe('40');
    },
    cambiar: () => escribirCuanto('41'),
    hay: 40,
    yaEstaba: 'Ya estaba guardado de antes. Ahora hay 40.',
  },
];

describe.each(HOJAS)('$nombre', (hoja) => {
  const { producto, operacion } = hoja;
  const enviados = () => servidor.de(operacion);
  const stock = () => servidor.producto(producto.id).stock;
  const enLaHoja = (app: { getPathname(): string }) =>
    expect(app.getPathname()).toBe(`${hoja.ruta}/${producto.id}`);
  const enElDetalle = (app: { getPathname(): string }) =>
    expect(app.getPathname()).toBe(`/producto/${producto.id}`);

  /** La hoja está cerrada y se ve el detalle. */
  async function cerrar(app: { getPathname(): string }) {
    await tocar('Cerrar');
    await tocable('Editar producto');
    enElDetalle(app);
  }

  async function reabrir() {
    await hoja.entrar();
    await casillaDeCantidad();
    await avanzar(300);
  }

  describe('CA-20 · sin internet', () => {
    it('lo dice al abrir, el botón está apagado y se habilita solo al volver', async () => {
      await abrirLista(servidor, [producto]);
      await reabrirSinInternet(servidor);
      await fireEvent.press(await tarjeta(producto.nombre));
      await reabrir();
      expect(encima().getByText(TXT.necesitaInternet)).toBeOnTheScreen();
      expect(await botonDeHoja()).toBeDisabled();
      await hoja.llenar();
      await enviar();
      expect(enviados()).toEqual([]);

      await avanzar(12_000);
      expect(await botonDeHoja()).toBeDisabled();
      servidor.cortado = false;
      await avanzar(5500);
      expect(encima().queryByText(TXT.necesitaInternet)).toBeNull();
      expect(await botonDeHoja()).toBeEnabled();
      await hoja.seConserva();
      await enviar();
      expect(enviados()).toHaveLength(1);
      expect(stock()).toBe(hoja.hay);
    });

    it('si se cortó antes de abrirla, también lo dice', async () => {
      await abrirDetalle(servidor, producto);
      await avanzar(300);
      servidor.cortado = true;
      await reabrir();
      await avanzar(5500);
      expect(encima().getByText(TXT.necesitaInternet)).toBeOnTheScreen();
      expect(await botonDeHoja()).toBeDisabled();
    });

    it('con internet no lo dice ni pregunta cada 5 segundos', async () => {
      await hoja.abrir();
      const antes = servidor.de('listar_productos').length;
      await avanzar(20_000);
      expect(encima().queryByText(TXT.necesitaInternet)).toBeNull();
      expect(servidor.de('listar_productos')).toHaveLength(antes);
    });
  });

  describe('CA-20 · mientras se envía', () => {
    it('tocar dos veces envía uno', async () => {
      await hoja.abrir();
      const soltar = servidor.retener(operacion);
      await hoja.llenar();
      const boton = await tocable(hoja.boton);
      await fireEvent.press(boton);
      await fireEvent.press(boton);
      await avanzar(1000);
      await fireEvent.press(await botonDeHoja());
      await avanzar(1000);
      expect(enviados()).toHaveLength(1);
      soltar(error(503, 'no_disponible', MENSAJE.noDisponible));
      await avanzar(300);
      expect(enviados()).toHaveLength(1);
    });

    it('no se puede cerrar, ni con la tecla «atrás»; después sí', async () => {
      const atras = teclaAtras();
      const app = await hoja.abrir();
      const soltar = servidor.retener(operacion);
      await hoja.llenar();
      await enviar();
      for (const elemento of tocablesDeEncima()) {
        if (elemento.type === 'TextInput') continue;
        await fireEvent.press(elemento);
      }
      await avanzar(500);
      enLaHoja(app);
      await atras();
      enLaHoja(app);
      expect(encima().getByText(hoja.titulo)).toBeOnTheScreen();
      expect(enviados()).toHaveLength(1);

      soltar(error(503, 'no_disponible', MENSAJE.noDisponible));
      await avanzar(300);
      expect(encima().getByText(MENSAJE.noDisponible)).toBeOnTheScreen();
      await atras();
      await tocable('Editar producto');
      enElDetalle(app);
    });
  });

  describe('CA-21 · sin respuesta', () => {
    it.each<[string, Respuesta, number]>([
      ['sin conexión', 'sin_conexion', 0],
      ['con una respuesta rara', { status: 200, texto: '<html></html>' }, 0],
      ['si no contesta en 10 segundos', 'colgado', 10_500],
    ])('%s: avisa, conserva lo escrito y repite lo mismo', async (_, respuesta, espera) => {
      await hoja.abrir();
      servidor.responder(operacion, respuesta);
      await hoja.llenar();
      await enviar();
      if (espera) await avanzar(espera);
      expect(encima().getByText(TXT.sinRespuesta)).toBeOnTheScreen();
      await hoja.seConserva();
      expect(await botonDeHoja()).toBeEnabled();
      await enviar();
      expect(enviados()).toHaveLength(2);
      expect(enviados()[1]!.ruta).toBe(enviados()[0]!.ruta);
      expect(cuerpoDe(enviados()[1]!)).toStrictEqual(cuerpoDe(enviados()[0]!));
      expect(stock()).toBe(hoja.hay);
    });

    it('si el servidor no puede, dice su mensaje y conserva lo escrito', async () => {
      await hoja.abrir();
      servidor.responder(operacion, error(503, 'no_disponible', MENSAJE.noDisponible));
      await hoja.llenar();
      await enviar();
      expect(encima().getByText(MENSAJE.noDisponible)).toBeOnTheScreen();
      await hoja.seConserva();
    });

    it.each([
      ['enseguida', 0],
      ['con la lista ya al día', 31_000],
    ])(
      'cerrar y volver a abrir (%s) conserva lo escrito, el aviso y el identificador',
      async (_, ms) => {
        const app = await hoja.abrir();
        await hoja.llenar();
        perderRespuesta(hoja.url);
        await enviar();
        expect(stock()).toBe(hoja.hay);
        await cerrar(app);
        if (ms) await avanzar(ms);
        await reabrir();
        expect(encima().getByText(TXT.sinRespuesta)).toBeOnTheScreen();
        await hoja.seConserva();
        await enviar();
        expect(enviados()).toHaveLength(2);
        expect(enviados()[1]!.ruta).toBe(enviados()[0]!.ruta);
        expect(cuerpoDe(enviados()[1]!)).toStrictEqual(cuerpoDe(enviados()[0]!));
        // El 200 cierra la hoja, sin sumar ni corregir otra vez, y no dice «Listo.»
        expect(await screen.findByText(hoja.yaEstaba)).toBeOnTheScreen();
        expect(screen.queryByText(/^Listo\./)).toBeNull();
        enElDetalle(app);
        expect(stock()).toBe(hoja.hay);
        expect(servidor.movimientos(producto.id)).toHaveLength(1);
      },
    );

    it('después de guardar, la hoja vuelve vacía y con otro identificador', async () => {
      const app = await hoja.abrir();
      await hoja.llenar();
      perderRespuesta(hoja.url);
      await enviar();
      await enviar();
      await tocable('Editar producto');
      enElDetalle(app);
      await reabrir();
      expect(await cuantoEscrito()).toBe('');
      expect(encima().queryByText(TXT.sinRespuesta)).toBeNull();
      await escribirCuanto('7');
      const motivo = encima().queryByText(MALOGRADO);
      if (motivo) await elegir(MALOGRADO);
      await enviar();
      expect(enviados()[2]!.ruta).not.toBe(enviados()[0]!.ruta);
    });

    it('lo que quedó pendiente es de ese producto', async () => {
      const otro = producto.id === VELA.id ? PAPA : VELA;
      const app = await abrirDetalle(servidor, producto, [producto, otro]);
      await reabrir();
      await hoja.llenar();
      servidor.responder(operacion, 'sin_conexion');
      await enviar();
      await cerrar(app);
      await otroDetalle(otro);
      // La misma hoja, del otro producto.
      if (hoja.ruta === '/llegada') await tocar('Llegó más');
      else await tocarCorregir();
      await casillaDeCantidad();
      expect(await cuantoEscrito()).toBe('');
      expect(encima().queryByText(TXT.sinRespuesta)).toBeNull();
    });

    it('tras «Salir», lo pendiente se olvida', async () => {
      const app = await hoja.abrir();
      await hoja.llenar();
      servidor.responder(operacion, 'sin_conexion');
      await enviar();
      await cerrar(app);
      await salirYEntrar(producto.nombre);
      await fireEvent.press(await tarjeta(producto.nombre));
      await reabrir();
      expect(await cuantoEscrito()).toBe('');
      expect(encima().queryByText(TXT.sinRespuesta)).toBeNull();
      if (hoja.ruta === '/llegada') {
        expect(await escrito(PAGO)).toBe('');
        expect(await escrito(QUIEN)).toBe('');
      }
    });
  });

  describe('CA-21 · `ya_guardado`', () => {
    it('dice lo que hay ahora, no vuelve a sumar y «Entendido» cierra', async () => {
      const app = await hoja.abrir();
      await hoja.llenar();
      perderRespuesta(hoja.url);
      await enviar();
      await hoja.cambiar();
      await enviar();
      expect(enviados()).toHaveLength(2);
      expect(enviados()[1]!.ruta).toBe(enviados()[0]!.ruta);
      expect(encima().getByText(parte(MENSAJE.yaGuardado))).toBeOnTheScreen();
      expect(encima().getByText(parte(`Ahora hay ${hoja.hay}.`))).toBeOnTheScreen();
      expect(encima().queryByRole('button', { name: /^(Sumar|Guardar)/ })).toBeNull();
      expect(stock()).toBe(hoja.hay);

      await tocar('Entendido');
      await tocable('Editar producto');
      enElDetalle(app);
      expect(servidor.movimientos(producto.id)).toHaveLength(1);
      await reabrir();
      expect(await cuantoEscrito()).toBe('');
      expect(encima().queryByText(parte(MENSAJE.yaGuardado))).toBeNull();
      expect(encima().queryByText(TXT.sinRespuesta)).toBeNull();
    });
  });

  describe('`forma_cambiada`', () => {
    it('lo dice, vacía la casilla, pasa a la forma nueva y deja escribir otra vez', async () => {
      await hoja.abrir();
      await hoja.llenar();
      servidor.otroCelular({ id: producto.id, se_vende_por: 'kilo' });
      await enviar();
      expect(encima().getByText(parte(MENSAJE.formaCambiada))).toBeOnTheScreen();
      expect(await cuantoEscrito()).toBe('');
      expect(encima().getByText('kilos')).toBeOnTheScreen();
      expect(encima().queryByText('unidades')).toBeNull();
      expect(stock()).toBe(0);

      await escribirCuanto('2.5');
      if (encima().queryByText(MALOGRADO)) await elegir(MALOGRADO);
      await enviar();
      expect(enviados()).toHaveLength(2);
      expect(cuerpoDe(enviados()[1]!)).toMatchObject(
        hoja.ruta === '/llegada'
          ? { llegada: { se_vende_por: 'kilo', cantidad: 2500 } }
          : { se_vende_por: 'kilo', hay: 2500, habia: 0 },
      );
      expect(stock()).toBe(2500);
      await tocable('Editar producto');
    });
  });

  it('con `sesion_cerrada` va al ingreso', async () => {
    await hoja.abrir();
    servidor.responder(operacion, error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    await hoja.llenar();
    await enviar();
    expect(await screen.findByText(MENSAJE.sesionCerrada)).toBeOnTheScreen();
    await campo('Tu PIN');
    expect(screen.queryByText(hoja.titulo)).toBeNull();
  });
});
