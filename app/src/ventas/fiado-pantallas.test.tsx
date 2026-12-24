// Un fiado en las demás pantallas de vender (spec 010: CA-22, CA-26 y CA-30; plan.md, «Pantallas»;
// spec 011, CA-28: desde ella sí se ofrece «Anular venta»; anularlo está en `anular-fiado.test.tsx`;
// contrato/valores.md, «Textos»): 08f «Venta lista», 02g «Inicio», «Ventas», 26c «Venta» y 24b
// «Ventas por enviar». En cada una que nombra un medio, un fiado nunca es «Yape o Plin».
import {
  avanzar,
  conEspacioComun,
  error,
  guardarSesion,
  llenarIngreso,
  MENSAJE,
  prepararCelular,
  tocable,
  tocar,
} from '../acceso/tests/apoyo';
import { CARMEN, CLIENTES, idDeCliente } from '../clientes/tests/clientes';
import {
  abrirEn,
  fiandoCo01,
  fiar,
  medidasDeSiempre,
  persona,
  sinInternetDesdeAyer,
  TEXTO_010 as T,
} from '../clientes/tests/pantallas';
import { TEXTO_011 } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { nombreLeido, textos } from '../productos/tests/stock';
import { dice, diceEnOrden, noDice, nombresEnOrden, TEXTO_009 } from './tests/anular';
import { escribirVentasDeLa006, ventaDeLa008 } from './tests/archivos';
import { MINUTO, yaVendida } from './tests/hechas';
import {
  abrirInicio,
  arrancar,
  boton,
  botones,
  cerrar,
  cobrando,
  confirmar,
  elegir,
  fila,
  HOY,
  pulsar,
  seLee,
  venta,
  YAPE_PLIN,
} from './tests/pantallas';
import { TEXTO_007 } from './tests/sin-senal';
import { CO_01, CO_01_COMPLETO, fiadoA, irA, LECHE, TIENDA_POR_KILO } from './tests/ventas';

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

const esLaFila = (...valores: string[]) => expect(fila(...valores)).toEqual(valores);
/** Todo lo que un fiado no es. */
const noEsPagada = () => {
  noDice('Yape', 'Plin', 'arjeta', 'en efectivo', 'Pagó', 'Cobraste', 'vuelto', 'Vuelto', 'Redondeo');
};
/** No ha entrado a las cuentas: no hay qué anular. */
const noSeAnula = () => {
  expect(botones(/anular/i)).toEqual([]);
  noDice(TEXTO_009.titulo, 'La podrás anular', T.noSeAnula);
};
/** Se ofrece, y todavía no se pregunta ni se pide nada (011, CA-28). */
const seOfreceAnular = async () => {
  expect(await tocable('Anular venta')).toBeEnabled();
  noDice(TEXTO_009.titulo, T.noSeAnula);
  expect(servidor.de('anular_venta')).toEqual([]);
};
/** De «Cobrar» a «Venta lista», fiándole CO-01 a Carmen. */
async function recienFiada() {
  const app = await fiandoCo01(servidor);
  await elegir(persona('Sra. Carmen'));
  await pulsar('Fiar S/ 17.00 a Sra. Carmen');
  await seLee('Venta registrada');
  return app;
}
const noAceptar = () =>
  servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));

describe('08f · «Venta lista»', () => {
  it('CA-17 y CA-30 · a quién, cuánto, cuánto debe ahora, la hora y «Anular venta»', async () => {
    await recienFiada();
    diceEnOrden(
      'Venta registrada',
      'Le fiaste a Sra. Carmen',
      'S/ 17.00',
      '4 productos',
      'Ahora debe S/ 29.50',
      'Hora 10:42 a. m.',
    );
    esLaFila('Ahora debe', 'S/ 29.50');
    noEsPagada();
    await seOfreceAnular();
    // 012: entra el detalle por WhatsApp.
    expect(nombresEnOrden()).toEqual(['Nueva venta', 'Enviar detalle por WhatsApp', 'Volver al inicio', 'Anular venta']);
  });

  it('CA-22 · «Ahora debe» no salta al llegar la respuesta', async () => {
    await fiandoCo01(servidor);
    await elegir(persona('Sra. Carmen'));
    const soltar = servidor.retener('vender');
    await pulsar('Fiar S/ 17.00 a Sra. Carmen');
    await seLee('Venta registrada');
    esLaFila('Ahora debe', 'S/ 29.50');
    expect(venta().porEnviar).toHaveLength(1);
    soltar('normal');
    await avanzar(1000);
    expect(venta().porEnviar).toEqual([]);
    esLaFila('Ahora debe', 'S/ 29.50');
  });

  it('sin internet, lo mismo y que se enviará sola', async () => {
    await fiandoCo01(servidor);
    await elegir(persona('Sra. Carmen'));
    servidor.cortado = true;
    await pulsar('Fiar S/ 17.00 a Sra. Carmen');
    await seLee(TEXTO_007.guardada);
    dice('Le fiaste a Sra. Carmen', 'Ahora debe S/ 29.50');
    // Para anularla hace falta que llegue.
    expect(await tocable('Anular venta')).toBeDisabled();
    // 012: la línea de abajo nombra también a WhatsApp.
    dice('WhatsApp y anular necesitan internet');
  });

  it('CA-22 · si no se aceptó, lo dice y no dice cuánto debe', async () => {
    await fiandoCo01(servidor);
    await elegir(persona('Sra. Carmen'));
    noAceptar();
    await pulsar('Fiar S/ 17.00 a Sra. Carmen');
    await seLee('El servidor no aceptó esta venta. Anótala aparte.', T.noExiste);
    noDice('Ahora debe', '29.50');
    noSeAnula();
  });

  it('una pagada sigue igual, con «Anular venta»', async () => {
    servidor.clientes = CLIENTES;
    await abrirInicio(servidor, TIENDA_POR_KILO);
    await cobrando(...CO_01);
    await elegir(YAPE_PLIN);
    await confirmar();
    await seLee('Cobraste S/ 15.00', 'Pagó con Yape o Plin');
    noDice('fiaste', 'Ahora debe');
    await tocable('Anular venta');
  });
});

describe('02g · «Inicio»', () => {
  const ultima = async () => conEspacioComun(nombreLeido(await boton(/^Última venta/)));
  // En la barra dice «Fiados»: aquí se busca la palabra sola.
  const diceFiado = () => textos().includes('Fiado');

  it('CA-30 · la última venta dice «Fiado» en lugar del vuelto, y sigue al volver a abrir', async () => {
    await recienFiada();
    await pulsar('Volver al inicio');
    dice('Última venta · 10:42 a. m.', 'S/ 17.00');
    expect(diceFiado()).toBe(true);
    noDice('Vuelto', 'Yape', 'Anulada');
    expect(await ultima()).toMatch(/S\/ 17\.00.*fiad/i);
    await cerrar();
    await arrancar();
    await avanzar(500);
    expect(diceFiado()).toBe(true);
  });

  it('después de una pagada ya no lo dice', async () => {
    await recienFiada();
    await pulsar('Volver al inicio');
    await cobrando([LECHE, 1]);
    await confirmar();
    await pulsar('Volver al inicio');
    dice('Última venta', 'S/ 4.50');
    expect(diceFiado()).toBe(false);
    expect(await ultima()).not.toMatch(/fiad/i);
  });
});

describe('25 · «Ventas»', () => {
  it('CA-30 · su medio es «Fiado», y no dice a quién', async () => {
    servidor.productos = TIENDA_POR_KILO;
    servidor.clientes = CLIENTES;
    yaVendida(servidor, 1, 1700, CO_01_COMPLETO, { pago: fiadoA(CARMEN), hora: HOY });
    await abrirEn(servidor, '/ventas');
    await seLee('1 venta');
    dice('Vendiste S/ 17.00', '10:42 a. m. · Fiado');
    noDice('Yape', 'Tarjeta', 'Efectivo', 'Carmen');
    expect(nombreLeido(await boton(/^Leche Gloria 400 g y 3 más/))).toMatch(/Fiado/);
  });
});

describe('26c · «Venta»', () => {
  beforeEach(() => {
    servidor.productos = TIENDA_POR_KILO;
    servidor.clientes = CLIENTES;
  });

  it('CA-30 · «Fiaste», a quién, y «Anular venta»', async () => {
    const id = yaVendida(servidor, 1, 1700, CO_01_COMPLETO, { pago: fiadoA(CARMEN), hora: HOY });
    await abrirEn(servidor, `/ventas/${id}`);
    await seLee('Fiaste');
    diceEnOrden(
      'hoy, 10:42 a. m.',
      'Fiaste',
      'S/ 17.00',
      '1 × Leche Gloria 400 g S/ 4.50',
      '5 × Pan francés S/ 1.50',
      'Fiado a Sra. Carmen',
      'Anular venta',
    );
    noEsPagada();
    await seOfreceAnular();
    // Lo que debe es de «Cuenta», no de la venta.
    noDice('S/ 29.50');
  });

  it('CA-25 · dice el nombre de ahora', async () => {
    const id = yaVendida(servidor, 1, 1700, CO_01_COMPLETO, { pago: fiadoA(CARMEN), hora: HOY });
    servidor.otroCelularCorrige(CARMEN.id, { nombre: 'Doña Carmen' });
    await abrirEn(servidor, `/ventas/${id}`);
    await seLee('Fiaste');
    dice('Fiado a Doña Carmen');
    noDice('Sra. Carmen');
  });

  it('por enviar dice lo mismo, y que se podrá anular cuando llegue', async () => {
    await sinInternetDesdeAyer(servidor);
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    await cerrar();
    await arrancar(HOY, `/ventas/${id}`);
    await avanzar(4000);
    await seLee('Fiaste');
    dice('S/ 17.00', 'Fiado a Sra. Carmen', TEXTO_011.enLaCola);
    noEsPagada();
    noSeAnula();
  });

  it('una pagada se sigue anulando igual', async () => {
    const id = yaVendida(servidor, 1, 1700, CO_01_COMPLETO, { hora: HOY });
    await abrirEn(servidor, `/ventas/${id}`);
    await seLee('Cobraste', 'Pagó con Yape o Plin');
    await tocable('Anular venta');
    noDice(T.noSeAnula, 'Fiaste');
  });
});

describe('24b · «Ventas por enviar»', () => {
  it('CA-22 y CA-30 · cada fiado dice a quién', async () => {
    servidor.clientes = CLIENTES;
    await abrirInicio(servidor, TIENDA_POR_KILO);
    servidor.cortado = true;
    await fiar(CARMEN, ...CO_01_COMPLETO);
    await cerrar();
    await arrancar(HOY, '/por-enviar');
    await avanzar(1000);
    await seLee('Falta enviar 1 venta');
    dice('S/ 17.00 · Fiado a Sra. Carmen');
    await boton(/^S\/\s17\.00 · Fiado a Sra\. Carmen/);
    noEsPagada();
  });

  it('si no se sabe el nombre, solo «Fiado»', async () => {
    guardarSesion();
    servidor.productos = TIENDA_POR_KILO;
    servidor.cortado = true;
    escribirVentasDeLa006({
      cola: [
        ventaDeLa008(1, 1700, CO_01_COMPLETO, {
          hora: HOY - MINUTO,
          pago: fiadoA({ id: idDeCliente(99) }),
        }),
      ],
    });
    await arrancar(HOY, '/por-enviar');
    await avanzar(1000);
    await seLee('Falta enviar 1 venta');
    dice('S/ 17.00 · Fiado');
    noDice('Fiado a', 'undefined', 'null', idDeCliente(99));
    noEsPagada();
  });

  it('CA-22 · uno no aceptado sigue a la vista, con su nombre y el motivo', async () => {
    servidor.clientes = CLIENTES;
    await abrirInicio(servidor, TIENDA_POR_KILO);
    noAceptar();
    await fiar(CARMEN, ...CO_01_COMPLETO);
    expect(venta().noAceptadas).toHaveLength(1);
    await cerrar();
    await arrancar(HOY, '/por-enviar');
    await avanzar(1000);
    await seLee('1 venta de S/ 17.00 no entró a tus cuentas');
    dice('S/ 17.00 · Fiado a Sra. Carmen', T.noExiste);
  });

  it('CA-26 · tras «Salir» y volver a entrar, otra vez dice a quién, y entra una vez', async () => {
    servidor.clientes = CLIENTES;
    const app = await abrirInicio(servidor, TIENDA_POR_KILO);
    servidor.cortado = true;
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    servidor.trabadas.add(id);
    servidor.cortado = false;
    await pulsar('Ajustes');
    // El segundo toque confirma que sale con una venta por enviar.
    await pulsar('Salir');
    await avanzar(3000);
    await pulsar('Salir');
    await tocable('Empezar');
    await pulsar('Ya tengo cuenta');
    await llenarIngreso();
    await tocar('Ingresar');
    await avanzar(1000);
    expect(app.getPathname()).toBe('/inicio');
    irA(Date.now() + 2 * MINUTO);
    await avanzar(31_000);
    await pulsar(/Falta enviar 1 venta/);
    dice('S/ 17.00 · Fiado a Sra. Carmen');
    servidor.trabadas.clear();
    await pulsar('Enviar ahora');
    await avanzar(1000);
    expect(servidor.cuentas(CARMEN.id)).toMatchObject([{ venta_id: id, cambio: 1700 }]);
    expect(servidor.cliente(CARMEN.id).deuda).toBe(2950);
  });
});

it('CA-30 · de «Inicio» a «Ventas» y a «Venta», también se ofrece anularla', async () => {
  await recienFiada();
  await pulsar('Volver al inicio');
  await pulsar(/^Última venta/);
  await pulsar(/^Leche Gloria 400 g y 3 más/);
  await seLee('Fiaste');
  await seOfreceAnular();
});
