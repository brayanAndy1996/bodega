#!/usr/bin/env node
// Prueba del panel contra un servidor encendido: crea un administrador inventado con su orden,
// calcula el código de 6 cifras, entra y activa una bodega inventada. Después, con dos bodegas sin
// pagos: crea un código de PIN, lo usa y libera un número.
//
//   node infra/ci/panel.mjs docker compose -f infra/docker-compose.yml run --rm -T administrador
//
// Los argumentos son la orden que crea al administrador; el usuario se agrega al final.
// URL_API cambia la dirección del servidor.
//
// El registro del CI es público. Este guion nunca imprime lo que dice la orden, un cuerpo, una
// cabecera ni el texto de una excepción: solo sus propias frases, números de estado y códigos de
// error de la API.
import { spawn } from 'node:child_process';
import { createHmac } from 'node:crypto';
import { pathToFileURL } from 'node:url';

const URL_API = process.env.URL_API ?? 'http://127.0.0.1:8080';
const USUARIO = 'ejemplo';
const BODEGA = '0b0d0000-0000-4000-8000-000000000021';
const ACTIVACION = '0b0d0000-0000-4000-8000-000000000022';
const DISPOSITIVO = '0b0d0000-0000-4000-8000-000000000023';
const NOMBRE = 'Bodega inventada del panel';
// Las del PIN olvidado (spec 021), sin pagos. Cada una entra siempre desde su mismo celular.
const OLVIDADIZA = {
  id: '0b0d0000-0000-4000-8000-000000000024',
  nombre: 'Bodega inventada sin PIN',
  celular: '900000002',
  dispositivo: '0b0d0000-0000-4000-8000-000000000025',
};
const AJENA = {
  id: '0b0d0000-0000-4000-8000-000000000026',
  nombre: 'Bodega inventada por liberar',
  celular: '900000003',
  dispositivo: '0b0d0000-0000-4000-8000-000000000027',
};
// La que registra el mismo número cuando ya quedó libre.
const NUEVA_DUENA = {
  ...AJENA,
  id: '0b0d0000-0000-4000-8000-000000000028',
  dispositivo: '0b0d0000-0000-4000-8000-000000000029',
};
const PIN_DE_ANTES = '480216';
const PIN_NUEVO = '605318';
const PIDE_EL_CODIGO = 'escribe el código de 6 números que ves:';

/** Un fallo con una frase escrita aquí: la única clase de error que se imprime. */
export class Fallo extends Error {}

export function exigir(condicion, frase) {
  if (!condicion) throw new Fallo(frase);
}

function base32(texto) {
  const signos = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
  const bytes = [];
  let acumulado = 0;
  let bits = 0;
  for (const signo of texto) {
    acumulado = ((acumulado << 5) | signos.indexOf(signo)) & 0xfff;
    bits += 5;
    if (bits >= 8) {
      bits -= 8;
      bytes.push((acumulado >> bits) & 0xff);
    }
  }
  return Buffer.from(bytes);
}

/** TOTP (RFC 6238): SHA-1, 6 cifras, pasos de 30 segundos. */
function codigoDelPaso(clave, paso) {
  const contador = Buffer.alloc(8);
  contador.writeBigUInt64BE(BigInt(paso));
  const mac = createHmac('sha1', clave).update(contador).digest();
  const desde = mac[mac.length - 1] & 0x0f;
  const numero = mac.readUInt32BE(desde) & 0x7fffffff;
  return String(numero % 1_000_000).padStart(6, '0');
}

const pasoDeAhora = () => Math.floor(Date.now() / 30_000);

/** Corre la orden, contesta el código y devuelve la contraseña, la clave y el paso usado. */
function crearAdministrador([programa, ...argumentos]) {
  return new Promise((resolver, rechazar) => {
    const orden = spawn(programa, [...argumentos, USUARIO], { stdio: ['pipe', 'pipe', 'pipe'] });
    let salida = '';
    let errores = '';
    let cuenta = null;
    const plazo = setTimeout(() => orden.kill('SIGKILL'), 180_000);

    orden.stdout.setEncoding('utf8');
    orden.stderr.setEncoding('utf8');
    orden.stderr.on('data', (trozo) => (errores += trozo));
    orden.stdin.on('error', () => {});
    orden.stdout.on('data', (trozo) => {
      salida += trozo;
      if (cuenta || !salida.includes(PIDE_EL_CODIGO)) return;
      const contrasena = /^Contraseña:\s+(\S+)\s*$/m.exec(salida)?.[1];
      const letras = /^\s+((?:[A-Z2-7]{4} ){7}[A-Z2-7]{4})\s*$/m.exec(salida)?.[1];
      if (!contrasena || !letras) {
        orden.kill('SIGKILL');
        return;
      }
      const clave = base32(letras.replaceAll(' ', ''));
      const paso = pasoDeAhora();
      cuenta = { contrasena, clave, paso };
      orden.stdin.end(`${codigoDelPaso(clave, paso)}\n`);
    });

    orden.on('error', () => {
      clearTimeout(plazo);
      rechazar(new Fallo('no se pudo correr la orden del administrador'));
    });
    orden.on('close', (estado) => {
      clearTimeout(plazo);
      if (estado === 0 && cuenta && salida.includes('Listo. Ya puedes entrar al panel.')) {
        resolver(cuenta);
        return;
      }
      // Si la orden no llegó a mostrar una contraseña, sus errores no llevan secretos y ayudan.
      if (!salida.includes('Contraseña:')) process.stderr.write(errores);
      rechazar(new Fallo(`la orden del administrador no guardó la cuenta (salió con ${estado})`));
    });
  });
}

/** Un pedido a la API. Si el estado no es el esperado, dice solo el estado y el código de error. */
export async function pedir(que, metodo, ruta, esperado, { token, cuerpo } = {}) {
  const cabeceras = {};
  if (token) cabeceras.Authorization = `Bearer ${token}`;
  if (cuerpo) cabeceras['Content-Type'] = 'application/json';
  let respuesta;
  let datos = null;
  try {
    respuesta = await fetch(`${URL_API}${ruta}`, {
      method: metodo,
      headers: cabeceras,
      body: cuerpo && JSON.stringify(cuerpo),
      signal: AbortSignal.timeout(20_000),
    });
    const texto = await respuesta.text();
    if (texto) datos = JSON.parse(texto);
  } catch {
    throw new Fallo(`${que}: el servidor no respondió como se esperaba`);
  }
  if (respuesta.status !== esperado) {
    const conocido = typeof datos?.codigo === 'string' && /^[a-z_]{1,40}$/.test(datos.codigo);
    const codigo = conocido ? ` ${datos.codigo}` : '';
    throw new Fallo(`${que}: se esperaba ${esperado} y llegó ${respuesta.status}${codigo}`);
  }
  if (ruta.startsWith('/v1/panel/')) {
    exigir(respuesta.headers.get('cache-control') === 'no-store', `${que}: falta no-store`);
  }
  return datos;
}

/** Registra una bodega inventada y devuelve el token de su sesión. */
export async function registrar({ id, nombre, celular, dispositivo }) {
  const { token } = await pedir('registrar la bodega', 'PUT', `/v1/bodegas/${id}`, 201, {
    cuerpo: { nombre, celular, pin: PIN_DE_ANTES, dispositivo },
  });
  return token;
}

/** Crea un código, lo usa y ve que solo entra el PIN nuevo. El código no sale de esta función. */
async function crearPinConCodigo(token) {
  const { celular, dispositivo } = OLVIDADIZA;
  const deAntes = await registrar(OLVIDADIZA);
  const ruta = `/v1/panel/bodegas/${OLVIDADIZA.id}/codigos-de-pin`;
  const { codigo } = await pedir('crear el código de PIN', 'POST', ruta, 201, { token });
  exigir(/^[0-9]{12}$/.test(codigo), 'el código de PIN no tiene 12 números');
  console.log('Creó un código de PIN');

  await pedir('crear el PIN nuevo', 'POST', '/v1/pin/olvidado', 201, {
    cuerpo: { celular, codigo, nuevo: PIN_NUEVO, dispositivo },
  });
  await pedir('usar la sesión de antes', 'GET', '/v1/dueno/celulares', 401, { token: deAntes });
  await pedir('entrar con el PIN de antes', 'POST', '/v1/sesiones', 401, {
    cuerpo: { celular, pin: PIN_DE_ANTES, dispositivo },
  });
  await pedir('entrar con el PIN nuevo', 'POST', '/v1/sesiones', 201, {
    cuerpo: { celular, pin: PIN_NUEVO, dispositivo },
  });
  console.log('Entra el PIN nuevo y no el de antes');
}

/** Libera el número de una bodega sin pagos, que otra registra, y no el de la que pagó. */
async function liberarNumeros(token) {
  const deAntes = await registrar(AJENA);
  const liberacion = (id) => `/v1/panel/bodegas/${id}/liberacion`;
  const quedo = await pedir('liberar el número', 'PUT', liberacion(AJENA.id), 200, { token });
  exigir(!quedo.bodega.celular, 'la bodega liberada todavía tiene celular');
  await pedir('usar la sesión liberada', 'GET', '/v1/dueno/celulares', 401, { token: deAntes });
  await registrar(NUEVA_DUENA);
  console.log('Liberó un número sin pagos y se pudo registrar otra vez');

  const con = await pedir('liberar la que pagó', 'PUT', liberacion(BODEGA), 409, { token });
  exigir(con.codigo === 'bodega_activada', 'no dijo que la bodega ya tuvo un pago');
  console.log('El número de la bodega con un pago no se libera');
}

/** Crea al administrador inventado con su orden, entra al panel y devuelve el token. */
export async function entrarAlPanel(orden) {
  const { contrasena, clave, paso } = await crearAdministrador(orden);
  console.log('Administrador inventado creado');

  // Un código sirve una vez: se usa el de un paso mayor que el de la orden. El servidor acepta el
  // que sigue al de ahora, así que no hay que esperar.
  const codigo = codigoDelPaso(clave, Math.max(pasoDeAhora(), paso + 1));
  const { token } = await pedir('entrar al panel', 'POST', '/v1/panel/sesiones', 201, {
    cuerpo: { usuario: USUARIO, clave: contrasena, codigo },
  });
  console.log('Entró al panel');
  return token;
}

async function principal(orden) {
  exigir(orden.length > 0, 'uso: node infra/ci/panel.mjs ORDEN_DEL_ADMINISTRADOR...');

  const registro = await pedir('registrar la bodega', 'PUT', `/v1/bodegas/${BODEGA}`, 201, {
    cuerpo: { nombre: NOMBRE, celular: '900000001', pin: '480216', dispositivo: DISPOSITIVO },
  });
  const tokenDeBodega = registro.token;
  const antes = await pedir('ver los celulares', 'GET', '/v1/dueno/celulares', 200, {
    token: tokenDeBodega,
  });
  exigir(antes.tope === 5, 'la bodega nueva no empezó en Negocio');

  const token = await entrarAlPanel(orden);

  const lista = await pedir('buscar la bodega', 'POST', '/v1/panel/bodegas/buscar', 200, {
    token,
    cuerpo: { filtro: 'todas', texto: NOMBRE },
  });
  exigir(lista.bodegas.length === 1 && lista.bodegas[0].id === BODEGA, 'no se halló la bodega');

  const ruta = `/v1/panel/bodegas/${BODEGA}`;
  const ficha = await pedir('ver la bodega', 'GET', ruta, 200, { token });
  exigir(ficha.bodega.plan === 'negocio', 'la ficha no dice Negocio');
  const hasta = ficha.si_activas[0];
  await pedir('activar en Básico', 'PUT', `${ruta}/activaciones/${ACTIVACION}`, 200, {
    token,
    cuerpo: { plan: 'basico', meses: 1, monto: 3000, ultimo_dia: hasta },
  });

  const quedo = await pedir('ver cómo quedó', 'GET', ruta, 200, { token });
  exigir(quedo.bodega.plan === 'basico', 'la bodega no quedó en Básico');
  exigir(quedo.bodega.estado === 'activa', 'la bodega no quedó activa');
  exigir(quedo.bodega.ultimo_dia === hasta, 'la bodega no quedó pagada hasta el día ofrecido');
  exigir(
    quedo.activaciones.length === 1 && quedo.activaciones[0].id === ACTIVACION,
    'el pago no quedó anotado',
  );
  // El celular de la bodega sigue abierto, por ser el único del dueño, y ya ve su plan.
  const despues = await pedir('ver los celulares', 'GET', '/v1/dueno/celulares', 200, {
    token: tokenDeBodega,
  });
  exigir(despues.tope === 1, 'el celular de la bodega no ve el plan Básico');
  console.log('La bodega quedó en Básico y el pago anotado');

  await crearPinConCodigo(token);
  await liberarNumeros(token);

  await pedir('salir del panel', 'DELETE', '/v1/panel/sesiones/actual', 204, { token });
  await pedir('usar el panel tras salir', 'GET', ruta, 401, { token });
  console.log('Salió del panel');
}

/** Corre un guion y, si falla, dice solo una frase escrita aquí. */
export async function correr(guion) {
  try {
    await guion();
  } catch (error) {
    // El texto de otra excepción puede llevar datos de una respuesta: no se imprime.
    const frase = error instanceof Fallo ? error.message : 'algo inesperado en la prueba';
    console.error(`Falló: ${frase}`);
    process.exit(1);
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  await correr(() => principal(process.argv.slice(2)));
}
