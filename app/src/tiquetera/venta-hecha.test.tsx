// «Imprimir» en 26b «Venta» (spec 028, CA-5, CA-14 y CA-19; plan.md, «Pantallas» y «Si no sale»;
// docs/diseno/pantallas/26b-*).
import { avanzar, montosQueSeCortan } from '../acceso/tests/apoyo';
import { hasta, hayBoton, noDice, nombresEnOrden } from '../ventas/tests/anular';
import { escribirVentasDeLa006, idDeVenta, ventaDeLa008 } from '../ventas/tests/archivos';
import { yaVendida } from '../ventas/tests/hechas';
import { boton, botones, pulsar, seLee } from '../ventas/tests/pantallas';
import { CO_01_COMPLETO, efectivo } from '../ventas/tests/ventas';
import {
  abrirRuta,
  anunciado,
  BOTONES_DE_FALLA,
  dejarElegida,
  imprimiendo,
  PAPEL_CO_01,
  papel,
  preparar,
  seDice,
  SI_NO_SALE,
  terminar,
  TEXTO,
  type Todo,
} from './tests/pantallas';
import { muchoDespues } from './tests/tiquetera';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);
jest.mock('expo', () =>
  jest.requireActual<typeof import('./tests/expo')>('./tests/expo').expoConTiquetera(),
);

let todo: Todo;
beforeEach(() => {
  todo = preparar();
});
afterEach(async () => {
  expect(todo.servidor.violaciones).toEqual([]);
  todo.servidor.cortado = false;
  await terminar(todo);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** CO-01 ya guardada en el servidor. */
const vendida = () =>
  yaVendida(todo.servidor, 1, 1700, CO_01_COMPLETO, { pago: efectivo(2000) });

async function abrirVenta(id: string) {
  await abrirRuta(todo.servidor, `/ventas/${id}`);
  await seLee('Cobraste');
}

/** CO-01 en la cola, sin llegar; con `rechazo`, no aceptada. Sin internet. */
async function enElCelular(rechazo: string | null = null) {
  todo.servidor.cortado = true;
  escribirVentasDeLa006({
    cola: [ventaDeLa008(9, 1700, CO_01_COMPLETO, { pago: efectivo(2000), rechazo })],
  });
  await abrirRuta(todo.servidor, `/ventas/${idDeVenta(9)}`);
  await avanzar(4000);
  await seLee('S/ 17.00');
}

async function anular() {
  await pulsar('Anular venta');
  await hasta(() => hayBoton('Sí, anular'));
  await avanzar(700);
}

const imprimir = async () => {
  await pulsar('Imprimir');
  await avanzar(3000);
};

/** El papel de CO-01 anulada a las 10:42 a. m. */
const ANULADO = [
  ...PAPEL_CO_01.slice(0, 2),
  '',
  '         VENTA ANULADA  [negrita]',
  '    22/12/2026   10:42 a. m.',
  ...PAPEL_CO_01.slice(2, 12),
  '    No es boleta ni factura.',
];

describe('sin tiquetera elegida nada cambia', () => {
  beforeEach(() => dejarElegida(null));

  // 012: además de «Anular venta», el detalle por WhatsApp; sin «Imprimir».
  it('una venta hecha no tiene «Imprimir»: solo WhatsApp y «Anular venta»', async () => {
    await abrirVenta(vendida());
    expect(nombresEnOrden()).toEqual(['Volver', 'Enviar detalle por WhatsApp', 'Anular venta']);
    noDice(TEXTO.noSePudo);
  });

  it('una por enviar solo tiene «Ver ventas por enviar»', async () => {
    await enElCelular();
    expect(nombresEnOrden()).toEqual(['Volver', 'Ver ventas por enviar']);
  });

  it('una recién anulada solo tiene «Listo»', async () => {
    await abrirVenta(vendida());
    await anular();
    await pulsar('Sí, anular');
    await seLee('Venta anulada');
    expect(nombresEnOrden()).toEqual(['Volver', 'Listo']);
  });
});

describe('26b · «Imprimir»', () => {
  beforeEach(() => dejarElegida());

  it('va sobre «Anular venta» y saca el papel de la venta del servidor', async () => {
    await abrirVenta(vendida());
    await boton('Imprimir');
    // 012, plan «Venta»: WhatsApp, «Imprimir» y «Anular venta», de arriba abajo.
    expect(nombresEnOrden()).toEqual(['Volver', 'Enviar detalle por WhatsApp', 'Imprimir', 'Anular venta']);
    await imprimir();
    expect(papel(todo.bluetooth)).toEqual(PAPEL_CO_01);
  });

  it('CA-5 · una anulada antes solo tiene «Imprimir», y su papel lo dice', async () => {
    const id = vendida();
    todo.servidor.otroCelularAnula(id);
    await abrirVenta(id);
    await boton('Imprimir');
    expect(nombresEnOrden()).toEqual(['Volver', 'Imprimir']);
    await imprimir();
    expect(papel(todo.bluetooth)).toEqual(ANULADO);
  });

  it('al anularla se va el «Enviado» del papel de antes: el de anulada todavía no salió', async () => {
    await abrirVenta(vendida());
    await imprimir();
    await seDice(TEXTO.enviado);
    await anular();
    await pulsar('Sí, anular');
    await seLee('Venta anulada');
    noDice(TEXTO.enviado);
  });

  it('si otro celular ya la había anulado, también se va el «Enviado» de antes', async () => {
    const id = vendida();
    await abrirVenta(id);
    await imprimir();
    await seDice(TEXTO.enviado);
    todo.servidor.otroCelularAnula(id);
    await anular();
    await pulsar('Sí, anular');
    await seLee('ya estaba anulada');
    noDice(TEXTO.enviado);
  });

  it('recién anulada: «Listo» y debajo «Imprimir», con el papel de anulada', async () => {
    await abrirVenta(vendida());
    await anular();
    await pulsar('Sí, anular');
    await seLee('Venta anulada');
    await boton('Imprimir');
    expect(nombresEnOrden()).toEqual(['Volver', 'Listo', 'Imprimir']);
    await imprimir();
    expect(papel(todo.bluetooth)).toEqual(ANULADO);
  });

  it('con la pregunta de anular abierta, «Imprimir» no se ve', async () => {
    await abrirVenta(vendida());
    await boton('Imprimir');
    await anular();
    expect(botones('Imprimir')).toHaveLength(0);
    await pulsar('No');
    await boton('Imprimir');
  });

  it('CA-19 · una por enviar se imprime sin internet, con lo que hay en el celular', async () => {
    await enElCelular();
    await boton('Imprimir');
    expect(nombresEnOrden()).toEqual(['Volver', 'Ver ventas por enviar', 'Imprimir']);
    await imprimir();
    expect(papel(todo.bluetooth)).toEqual(PAPEL_CO_01);
  });

  it('CA-19 · una no aceptada también', async () => {
    await enElCelular('Esta venta no entró.');
    await boton('Imprimir');
    await imprimir();
    expect(papel(todo.bluetooth)).toEqual(PAPEL_CO_01);
  });

  it('CA-19 · una que no está en el celular no se abre sin internet: no hay «Imprimir»', async () => {
    const id = vendida();
    todo.servidor.cortado = true;
    await abrirRuta(todo.servidor, `/ventas/${id}`);
    await avanzar(4000);
    await seLee('Necesitas internet para ver esta venta.');
    expect(botones('Imprimir')).toHaveLength(0);
  });

  it('«Imprimiendo…» apagado y después «Enviado»', async () => {
    await abrirVenta(vendida());
    await pulsar('Imprimir');
    const ocupado = await boton(TEXTO.imprimiendo);
    expect(imprimiendo(ocupado)).toEqual({ apagado: true, ocupado: true });
    await avanzar(3000);
    await seDice(TEXTO.enviado);
    expect(anunciado(TEXTO.enviado)).toBe(true);
    await boton('Imprimir');
  });
});

describe('CA-14 · si no sale desde «Venta»', () => {
  beforeEach(() => dejarElegida());

  it.each(SI_NO_SALE)('«%s»: el mismo recuadro y su botón, encima de «Imprimir»', async (falla, texto, conBoton) => {
    await abrirVenta(vendida());
    await boton('Imprimir');
    todo.bluetooth.pasa = falla;
    await imprimir();
    await seDice(TEXTO.noSePudo, `${texto} ${TEXTO.guardada}`);
    for (const nombre of BOTONES_DE_FALLA) {
      expect(botones(nombre)).toHaveLength(nombre === conBoton ? 1 : 0);
    }
    const nombres = nombresEnOrden();
    if (conBoton) expect(nombres.indexOf(conBoton)).toBeLessThan(nombres.indexOf('Imprimir'));
    expect(montosQueSeCortan()).toEqual([]);
    await muchoDespues();
    expect(todo.bluetooth.envios).toHaveLength(1);
    expect(todo.servidor.anulaciones()).toHaveLength(0);
  });

  it('en una no aceptada no dice que ya está guardada', async () => {
    await enElCelular('Esta venta no entró.');
    await boton('Imprimir');
    todo.bluetooth.pasa = 'no_conecta';
    await imprimir();
    await seDice(TEXTO.noSePudo, SI_NO_SALE[3]![1]);
    noDice(TEXTO.guardada);
  });
});
