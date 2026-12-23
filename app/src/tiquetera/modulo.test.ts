// Lo que la app da por hecho del módulo de Android (spec 028, CA-16 y CA-23). El Kotlin no tiene
// pruebas propias: aquí se mira que sus números y sus permisos sigan siendo los del plan.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const MODULO = join(__dirname, '../../modules/tiquetera/android/src/main');
const kotlin = readFileSync(join(MODULO, 'java/com/mibodega/tiquetera/TiqueteraModule.kt'), 'utf8');
const manifiesto = readFileSync(join(MODULO, 'AndroidManifest.xml'), 'utf8');

it('CA-16 · corta el papel en trozos de 512: con otro tamaño, el tope de la app no alcanza', () => {
  expect(/const val TROZO = (\d+)/.exec(kotlin)?.[1]).toBe('512');
});

it('CA-23 · pide `BLUETOOTH` hasta Android 11 y `BLUETOOTH_CONNECT`, y nada más', () => {
  const permisos = [...manifiesto.matchAll(/<uses-permission[^>]*>/g)].map(([pedido]) => [
    /android\.permission\.(\w+)/.exec(pedido)?.[1],
    /maxSdkVersion="(\d+)"/.exec(pedido)?.[1],
  ]);
  expect(permisos).toEqual([
    ['BLUETOOTH', '30'],
    ['BLUETOOTH_CONNECT', undefined],
  ]);
});

it('CA-14 · contesta solo las fallas que la app sabe explicar', () => {
  const enviar = kotlin.slice(kotlin.indexOf('private suspend fun enviar'), kotlin.indexOf('private suspend fun conPlazo'));
  const contesta = new Set([...enviar.matchAll(/"([a-z_]+)"/g)].map(([, palabra]) => palabra));
  expect([...contesta].sort()).toEqual([
    'apagado',
    'enviado',
    'no_conecta',
    'olvidada',
    'se_corto',
    'sin_permiso',
  ]);
});
