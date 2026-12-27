// 10c Detalle (spec 005): CA-19 (stock), CA-2 (la tabla «Costo» en pantalla) y el costo que se
// pide al abrir. Textos: plan.md, «Pantallas».
import { fireEvent, screen } from 'expo-router/testing-library';

import {
  avanzar,
  campo,
  error,
  escrito,
  MENSAJE,
  prepararCelular,
  tocable,
  tocar,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { COSTOS } from '../tests/valores-stock';
import { unProducto } from './tests/datos';
import { abrirDetalle, abrirLista, reabrirSinInternet, tarjeta } from './tests/pantallas';
import {
  colorDe,
  conCosto,
  enRojo,
  GRIS,
  nombreLeido,
  otroDetalle,
  PAN,
  PAPA,
  ROJO,
  seLeen,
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

const vistas = () => servidor.de('ver_producto_dueno');

type Cuadro = [number, boolean, 'unidad' | 'kilo', string, string];

/** valores.md, «Cómo se dice», partido en el valor y el rótulo del cuadro. */
const CUADROS: Cuadro[] = [
  [46, true, 'unidad', '46', 'en stock'],
  [1, true, 'unidad', '1', 'en stock'],
  [2500, true, 'kilo', '2.5 kg', 'en stock'],
  [1000, true, 'kilo', '1 kg', 'en stock'],
  [0, true, 'unidad', '0', 'en stock'],
  [0, true, 'kilo', '0 kg', 'en stock'],
  [0, false, 'unidad', '—', 'sin contar'],
  [0, false, 'kilo', '—', 'sin contar'],
  [3, false, 'unidad', '—', 'sin contar'],
  [-2, true, 'unidad', '2', 'faltan registrar'],
  // 006: sin contar es «sin contar», aunque esté bajo cero.
  [-2, false, 'unidad', '—', 'sin contar'],
  [-14, false, 'unidad', '—', 'sin contar'],
  [-500, false, 'kilo', '—', 'sin contar'],
  [-1, true, 'unidad', '1', 'falta registrar'],
  [-1, false, 'unidad', '—', 'sin contar'],
  [-500, true, 'kilo', '0.5 kg', 'faltan registrar'],
  [-1000, true, 'kilo', '1 kg', 'falta registrar'],
];

describe('CA-19 · el stock en el detalle', () => {
  it.each(CUADROS)(
    'con %i (contado: %s, por %s) el cuadro dice «%s / %s»',
    async (stock, contado, forma, valor, rotulo) => {
      const producto = unProducto(30, { se_vende_por: forma, stock, contado, precio: 100 });
      await abrirDetalle(servidor, producto);
      await seLeen(valor, rotulo);
      await screen.findByText(TXT.faltaCosto);

      // El botón de corregir se llama «Contar» mientras nadie lo haya contado.
      await tocable('Llegó más');
      await tocable(contado ? 'Corregir' : 'Contar');
      expect(screen.queryByRole('button', { name: contado ? 'Contar' : 'Corregir' })).toBeNull();

      const nota = TXT.negativoCorregir;
      if (stock < 0 && contado) {
        expect(screen.getByText(nota)).toBeOnTheScreen();
        expect(colorDe(nota)).toBe(ROJO);
        expect(colorDe(valor)).toBe(ROJO);
      } else {
        expect(screen.queryByText(/Vendiste más/)).toBeNull();
        expect(enRojo()).toEqual([]);
      }
      if (valor === '—') expect(colorDe(valor)).toBe(GRIS);
      if (!contado) expect(screen.queryByText(/agotado/i)).toBeNull();
    },
  );

  // Desde la 018 (CA-15) sí lo tiene: antes esta prueba decía que no.
  it('tiene «Imprimir etiqueta»', async () => {
    await abrirDetalle(servidor, PAN);
    await seLeen('46', 'en stock');
    expect(screen.getByRole('button', { name: 'Imprimir etiqueta' })).toBeOnTheScreen();
  });

  it('el stock cambia solo cuando otro celular lo mueve', async () => {
    await abrirDetalle(servidor, PAN);
    await seLeen('46', 'en stock');
    servidor.otroCelularRecibe(PAN.id, { cantidad: 5 });
    await avanzar(31_000);
    await seLeen('51', 'en stock');
  });

  it('«Llegó más» abre 12c y «Corregir» abre 23, del mismo producto', async () => {
    const app = await abrirDetalle(servidor, PAN);
    await tocar('Llegó más');
    await campo('¿Cuánto llegó?');
    expect(app.getPathname()).toBe(`/llegada/${PAN.id}`);
    await tocar('Cerrar');
    await tocar('Corregir');
    await campo('¿Cuánto hay de verdad?');
    expect(app.getPathname()).toBe(`/corregir/${PAN.id}`);
  });
});

describe('CA-2 · lo que te cuesta y lo que ganas', () => {
  it('por unidad: tres cuadros, con el costo pedido una vez por la ruta del dueño', async () => {
    conCosto(servidor, PAN, 1000, 50);
    await abrirDetalle(servidor, PAN);
    await seLeen('46', 'en stock', 'S/ 0.20', 'te cuesta', 'S/ 0.10', 'ganas c/u');
    expect(colorDe('S/ 0.10')).not.toBe(ROJO);
    expect(screen.queryByText(TXT.faltaCosto)).toBeNull();
    expect(screen.queryByText(TXT.pierdes)).toBeNull();
    expect(screen.queryByText(TXT.sinCostoPorRed)).toBeNull();
    expect(vistas().map((p) => `${p.metodo} ${p.ruta}`)).toEqual([
      `GET /v1/dueno/productos/${PAN.id}`,
    ]);
  });

  it('por kilo: «te cuesta el kilo» y «ganas por kilo»', async () => {
    conCosto(servidor, PAPA, 4500, 20_000);
    await abrirDetalle(servidor, PAPA);
    await seLeen('2.5 kg', 'en stock', 'S/ 2.25', 'te cuesta el kilo', 'S/ 1.25', 'ganas por kilo');
  });

  it.each(COSTOS)(
    'pagado $pagado por $llego a $precio: te cuesta $enPantalla.teCuesta',
    async ({ forma, pagado, llego, precio, tipo, enPantalla }) => {
      const kilo = forma === 'kilo';
      const producto = unProducto(30, {
        se_vende_por: forma,
        precio,
        stock: kilo ? 2500 : 46,
        contado: true,
      });
      conCosto(servidor, producto, pagado, llego);
      await abrirDetalle(servidor, producto);
      const verbo = tipo === 'pierde' ? 'pierdes' : 'ganas';
      await seLeen(
        enPantalla.teCuesta,
        kilo ? 'te cuesta el kilo' : 'te cuesta',
        enPantalla.ganas,
        `${verbo} ${kilo ? 'por kilo' : 'c/u'}`,
      );
      if (tipo === 'pierde') {
        expect(colorDe(enPantalla.ganas)).toBe(ROJO);
        expect(screen.getByText(TXT.pierdes)).toBeOnTheScreen();
        expect(colorDe(TXT.pierdes)).toBe(ROJO);
      } else {
        expect(enRojo()).toEqual([]);
        expect(screen.queryByText(TXT.pierdes)).toBeNull();
      }
    },
  );

  it('perdiendo por kilo: el monto en rojo y «pierdes por kilo»', async () => {
    conCosto(servidor, PAPA, 400, 1000);
    await abrirDetalle(servidor, PAPA);
    await seLeen('S/ 4.00', 'te cuesta el kilo', 'S/ 0.50', 'pierdes por kilo');
    expect(colorDe('S/ 0.50')).toBe(ROJO);
    expect(colorDe(TXT.pierdes)).toBe(ROJO);
  });
});

describe('CA-19 · sin costo', () => {
  it('en vez de los dos cuadros invita a escribirlo, y abre Editar', async () => {
    const app = await abrirDetalle(servidor, VELA);
    expect(await screen.findByText(TXT.faltaCosto)).toBeOnTheScreen();
    expect(screen.getByText(TXT.faltaCostoDetalle)).toBeOnTheScreen();
    expect(screen.queryByText(/te cuesta|ganas c|pierdes/)).toBeNull();
    const cuadro = screen.getByRole('button', { name: /Falta lo que te costó/ });
    expect(nombreLeido(cuadro)).toContain(TXT.faltaCosto);
    await fireEvent.press(cuadro);
    await campo('Te costó');
    expect(app.getPathname()).toBe(`/editar/${VELA.id}`);
    expect(await escrito('Te costó')).toBe('');
  });
});

describe('CA-19 · mientras se busca el costo, o no se puede ver', () => {
  it('buscando dice «…» y el stock ya se ve', async () => {
    conCosto(servidor, PAN, 1000, 50);
    const soltar = servidor.retener('ver_producto_dueno');
    await abrirDetalle(servidor, PAN);
    await seLeen('46', 'en stock');
    expect(screen.queryAllByText('…').length).toBeGreaterThan(0);
    expect(screen.queryByText(TXT.faltaCosto)).toBeNull();
    expect(screen.queryByText(TXT.sinCostoPorRed)).toBeNull();
    expect(screen.queryByText('S/ 0.20')).toBeNull();
    soltar({ status: 200, cuerpo: { producto: PAN, costo: { pagado: 1000, cantidad: 50 } } });
    await seLeen('S/ 0.20', 'te cuesta', 'S/ 0.10', 'ganas c/u');
    expect(screen.queryByText('…')).toBeNull();
  });

  it.each<[string, Respuesta]>([
    ['no hay conexión', 'sin_conexion'],
    ['el servidor no contesta', 'colgado'],
    ['el servidor no puede', error(503, 'no_disponible', MENSAJE.noDisponible)],
  ])('si %s lo dice, y el stock se ve igual', async (_, respuesta) => {
    conCosto(servidor, PAN, 1000, 50);
    servidor.responder('ver_producto_dueno', respuesta);
    await abrirDetalle(servidor, PAN);
    await avanzar(10_500);
    expect(screen.getByText(TXT.sinCostoPorRed)).toBeOnTheScreen();
    await seLeen('46', 'en stock');
    expect(screen.queryByText(/te cuesta$|ganas c|^…$/)).toBeNull();
    expect(screen.queryByText(TXT.faltaCosto)).toBeNull();
    await tocable('Llegó más');
    await tocable('Corregir');
  });

  it('con la app abierta sin internet: lo mismo, con el stock guardado', async () => {
    conCosto(servidor, PAN, 1000, 50);
    await abrirLista(servidor, [PAN]);
    await reabrirSinInternet(servidor);
    await fireEvent.press(await tarjeta(PAN.nombre));
    expect(await screen.findByText(TXT.sinCostoPorRed)).toBeOnTheScreen();
    await seLeen('46', 'en stock');
  });

  it('con `sesion_cerrada` va al ingreso', async () => {
    servidor.responder(
      'ver_producto_dueno',
      error(401, 'sesion_cerrada', MENSAJE.sesionCerrada),
    );
    // Sin esperar al detalle: la app se va antes.
    await abrirLista(servidor, [PAN]);
    await fireEvent.press(await tarjeta(PAN.nombre));
    expect(await screen.findByText(MENSAJE.sesionCerrada)).toBeOnTheScreen();
    await campo('Tu PIN');
    expect(screen.queryByText(PAN.nombre)).toBeNull();
  });
});

describe('el costo se vuelve a pedir si cambia la `version`', () => {
  it('sin cambios no se pide otra vez; con un cambio, sí', async () => {
    conCosto(servidor, PAN, 1000, 50);
    await abrirDetalle(servidor, PAN);
    await seLeen('S/ 0.20', 'te cuesta');
    await avanzar(65_000);
    expect(vistas()).toHaveLength(1);

    servidor.ponerCosto(PAN.id, 25, 1);
    servidor.otroCelularMueve(PAN.id, { stock: 45 });
    await avanzar(31_000);
    await seLeen('45', 'en stock', 'S/ 0.25', 'te cuesta', 'S/ 0.05', 'ganas c/u');
    expect(vistas()).toHaveLength(2);
  });

  it('el costo de un producto no se muestra en el de otro', async () => {
    conCosto(servidor, PAN, 1234, 1);
    await abrirDetalle(servidor, PAN, [PAN, VELA]);
    await seLeen('S/ 12.34', 'te cuesta');
    const soltar = servidor.retener('ver_producto_dueno');
    await otroDetalle(VELA);
    await seLeen('—', 'sin contar');
    expect(screen.queryByText('S/ 12.34')).toBeNull();
    soltar({ status: 200, cuerpo: { producto: VELA, costo: null } });
    expect(await screen.findByText(TXT.faltaCosto)).toBeOnTheScreen();
    expect(screen.queryByText('S/ 12.34')).toBeNull();
  });
});
