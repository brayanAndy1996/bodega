#!/usr/bin/env node
// Prueba de los vendedores (spec 023) contra un servidor encendido: registra una bodega inventada,
// el dueño agrega a una vendedora, ella crea su PIN con el código, vende, no ve el resumen del
// dueño, el dueño le quita el acceso y su pedido siguiente ya no entra.
//
//   node infra/ci/vendedores.mjs
//
// URL_API cambia la dirección del servidor. Se puede correr otra vez sobre la misma base. Como
// panel.mjs, no imprime cuerpos, códigos, PIN ni tokens, tampoco cuando falla.
import { randomUUID } from 'node:crypto';
import { correr, exigir, pedir, registrar } from './panel.mjs';

// Sin celular en común con las de panel.mjs, solo-ver.mjs ni el flujo: un número con cuenta no se
// puede dar a un vendedor. `registrar` usa este PIN.
const BODEGA = {
  id: '0b0d0000-0000-4000-8000-000000000041',
  nombre: 'Bodega inventada con vendedora',
  celular: '900000006',
  dispositivo: '0b0d0000-0000-4000-8000-000000000042',
};
const PIN_DEL_DUENO = '480216';
const VENDEDORA = {
  nombre: 'María',
  celular: '900000005',
  dispositivo: '0b0d0000-0000-4000-8000-000000000043',
};
const PIN_DE_ELLA = '605318';

/** La registra o, si ya estaba de una corrida anterior, entra con su PIN. */
async function entrarElDueno() {
  try {
    return await registrar(BODEGA);
  } catch {
    const { celular, dispositivo } = BODEGA;
    const { token } = await pedir('entrar como dueño', 'POST', '/v1/sesiones', 201, {
      cuerpo: { celular, pin: PIN_DEL_DUENO, dispositivo },
    });
    return token;
  }
}

/** El dueño la agrega y ella crea su PIN. El código no sale de esta función. */
async function darAcceso(dueno, id) {
  const { nombre, celular, dispositivo } = VENDEDORA;
  const { codigo } = await pedir('agregar al vendedor', 'PUT', `/v1/dueno/vendedores/${id}`, 201, {
    token: dueno,
    cuerpo: { nombre, celular, pin: PIN_DEL_DUENO },
  });
  exigir(/^[0-9]{12}$/.test(codigo), 'el código del vendedor no tiene 12 números');
  console.log('El dueño agregó a una vendedora');

  const sesion = await pedir('usar el código', 'POST', '/v1/pin/olvidado', 201, {
    cuerpo: { celular, codigo, nuevo: PIN_DE_ELLA, dispositivo },
  });
  exigir(sesion.rol === 'vendedor', 'quien usó el código no entró como vendedor');
  console.log('La vendedora creó su PIN con el código y entró');
  return sesion.token;
}

async function principal() {
  const dueno = await entrarElDueno();
  const producto = randomUUID();
  await pedir('crear el producto', 'PUT', `/v1/productos/${producto}`, 201, {
    token: dueno,
    cuerpo: { nombre: 'Pan de prueba', se_vende_por: 'unidad', precio: 50 },
  });
  const id = randomUUID();
  const token = await darAcceso(dueno, id);

  await pedir('vender como vendedor', 'PUT', `/v1/ventas/${randomUUID()}`, 201, {
    token,
    cuerpo: {
      lineas: [{ producto_id: producto, cantidad: 1, precio: 50, modo: 'unidad' }],
      pago: { medio: 'efectivo', paga_con: 100 },
      total: 50,
      hora: Date.now(),
      reloj: Date.now(),
    },
  });
  const negado = await pedir('ver el resumen del dueño', 'GET', '/v1/dueno/resumen', 403, { token });
  exigir(negado.codigo === 'solo_dueno', 'el 403 no es por ser del dueño');
  console.log('La vendedora vende y no ve el resumen del dueño');

  const quedo = await pedir('quitar el acceso', 'DELETE', `/v1/dueno/vendedores/${id}`, 200, {
    token: dueno,
  });
  exigir(quedo.estado === 'sin_acceso', 'la vendedora no quedó sin acceso');
  const cerrada = await pedir('pedir sin acceso', 'GET', '/v1/productos', 401, { token });
  exigir(
    cerrada.codigo === 'sesion_cerrada' &&
      cerrada.mensaje === 'El dueño de la bodega te quitó el acceso.',
    'el 401 no dice que el dueño le quitó el acceso',
  );
  console.log('El dueño le quitó el acceso y su pedido siguiente dio 401');
}

await correr(principal);
