#!/usr/bin/env node
// Prueba del panel contra un servidor encendido: crea un administrador inventado con su orden,
// calcula el código de 6 cifras, entra y activa una bodega inventada.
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

const URL_API = process.env.URL_API ?? 'http://127.0.0.1:8080';
const USUARIO = 'ejemplo';
const BODEGA = '0b0d0000-0000-4000-8000-000000000021';
const ACTIVACION = '0b0d0000-0000-4000-8000-000000000022';
const DISPOSITIVO = '0b0d0000-0000-4000-8000-000000000023';
const NOMBRE = 'Bodega inventada del panel';
const PIDE_EL_CODIGO = 'escribe el código de 6 números que ves:';

/** Un fallo con una frase escrita aquí: la única clase de error que se imprime. */
class Fallo extends Error {}

function exigir(condicion, frase) {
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
async function pedir(que, metodo, ruta, esperado, { token, cuerpo } = {}) {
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

  const { contrasena, clave, paso } = await crearAdministrador(orden);
  console.log('Administrador inventado creado');

  // Un código sirve una vez: se usa el de un paso mayor que el de la orden. El servidor acepta el
  // que sigue al de ahora, así que no hay que esperar.
  const codigo = codigoDelPaso(clave, Math.max(pasoDeAhora(), paso + 1));
  const { token } = await pedir('entrar al panel', 'POST', '/v1/panel/sesiones', 201, {
    cuerpo: { usuario: USUARIO, clave: contrasena, codigo },
  });
  console.log('Entró al panel');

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

  await pedir('salir del panel', 'DELETE', '/v1/panel/sesiones/actual', 204, { token });
  await pedir('usar el panel tras salir', 'GET', ruta, 401, { token });
  console.log('Salió del panel');
}

try {
  await principal(process.argv.slice(2));
} catch (error) {
  // El texto de otra excepción puede llevar datos de una respuesta: no se imprime.
  const frase = error instanceof Fallo ? error.message : 'algo inesperado en la prueba del panel';
  console.error(`Falló: ${frase}`);
  process.exit(1);
}
