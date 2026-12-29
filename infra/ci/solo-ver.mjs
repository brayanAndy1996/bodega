#!/usr/bin/env node
// Prueba de «Solo ver» (spec 022) contra el entorno de Docker: registra una bodega inventada, la
// vence en la base, vende, ve que no deja anotar un gasto, la activa desde el panel y lo anota.
//
//   node infra/ci/solo-ver.mjs docker compose -f infra/docker-compose.yml
//
// Los argumentos son la orden de Docker Compose: aquí se le agrega cómo correr psql y cómo crear al
// administrador. URL_API cambia la dirección del servidor. Como panel.mjs, no imprime lo que dicen
// las órdenes, ni cuerpos, ni tokens.
import { spawnSync } from 'node:child_process';
import { correr, entrarAlPanel, exigir, pedir, registrar } from './panel.mjs';

// Sin pagos ni celular en común con las de panel.mjs ni con las del flujo.
const BODEGA = {
  id: '0b0d0000-0000-4000-8000-000000000031',
  nombre: 'Bodega inventada en solo ver',
  celular: '900000004',
  dispositivo: '0b0d0000-0000-4000-8000-000000000032',
};
const PRODUCTO = '0b0d0000-0000-4000-8000-000000000033';
const VENTA = '0b0d0000-0000-4000-8000-000000000034';
const GASTO = '0b0d0000-0000-4000-8000-000000000035';
const ACTIVACION = '0b0d0000-0000-4000-8000-000000000036';

// La prueba gratis acabó hace 6 días y «Solo ver» empezó hace 1: lo que se venda ahora todavía
// entra (hasta 3 días). `solo_ver_desde` la calcula la base.
const VENCER = `UPDATE bodegas
   SET prueba_hasta = ((now() AT TIME ZONE 'America/Lima')::date - 6)::timestamp AT TIME ZONE 'America/Lima',
       pago_hasta = NULL, suscripcion_en = now() - interval '1 day'
 WHERE id = '${BODEGA.id}'`;

function vencer([programa, ...argumentos]) {
  const psql = ['exec', '-T', 'db', 'psql', '-U', 'mb_migra', '-d', 'mi_bodega', '-v', 'ON_ERROR_STOP=1'];
  const { status, stdout } = spawnSync(programa, [...argumentos, ...psql, '-c', VENCER], {
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'inherit'],
    timeout: 60_000,
  });
  exigir(status === 0 && stdout.trim() === 'UPDATE 1', 'no se pudo vencer la bodega en la base');
}

async function soloVer(token) {
  return (await pedir('bajar los productos', 'GET', '/v1/productos', 200, { token })).solo_ver;
}

async function principal(compose) {
  exigir(compose.length > 0, 'uso: node infra/ci/solo-ver.mjs ORDEN_DE_DOCKER_COMPOSE...');

  const token = await registrar(BODEGA);
  await pedir('crear el producto', 'PUT', `/v1/productos/${PRODUCTO}`, 201, {
    token,
    cuerpo: { nombre: 'Pan de prueba', se_vende_por: 'unidad', precio: 50 },
  });
  vencer(compose);
  exigir((await soloVer(token)) === true, 'la bodega vencida no dice solo_ver');
  console.log('La bodega quedó en «Solo ver»');

  const ruta = `/v1/dueno/gastos/${GASTO}`;
  const gasto = {
    concepto: 'Luz',
    monto: 500,
    fecha: new Date(Date.now() - 5 * 3_600_000).toISOString().slice(0, 10),
  };
  const negado = await pedir('anotar un gasto vencida', 'PUT', ruta, 403, { token, cuerpo: gasto });
  exigir(negado.codigo === 'solo_ver', 'el 403 no es por «Solo ver»');
  await pedir('vender vencida', 'PUT', `/v1/ventas/${VENTA}`, 201, {
    token,
    cuerpo: {
      lineas: [{ producto_id: PRODUCTO, cantidad: 1, precio: 50, modo: 'unidad' }],
      pago: { medio: 'efectivo', paga_con: 100 },
      total: 50,
      hora: Date.now(),
      reloj: Date.now(),
    },
  });
  console.log('No deja anotar un gasto y sí entra la venta');

  const panel = await entrarAlPanel([...compose, 'run', '--rm', '-T', 'administrador']);
  const bodega = `/v1/panel/bodegas/${BODEGA.id}`;
  const ficha = await pedir('ver la bodega', 'GET', bodega, 200, { token: panel });
  await pedir('activar', 'PUT', `${bodega}/activaciones/${ACTIVACION}`, 200, {
    token: panel,
    cuerpo: { plan: 'negocio', meses: 1, monto: 0, ultimo_dia: ficha.si_activas[0] },
  });
  exigir((await soloVer(token)) === false, 'la bodega activada sigue en «Solo ver»');
  await pedir('anotar el gasto activada', 'PUT', ruta, 201, { token, cuerpo: gasto });
  console.log('Activada desde el panel, anota el mismo gasto');

  await pedir('salir del panel', 'DELETE', '/v1/panel/sesiones/actual', 204, { token: panel });
}

await correr(() => principal(process.argv.slice(2)));
