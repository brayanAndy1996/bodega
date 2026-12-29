// Todo inventado. Las cuatro primeras son las de la pantalla 40; Rosita, la de la 41 y la 42.
import type { Activacion, BodegaDelPanel } from '@mi-bodega/cliente/panel';

export const HOY = '2026-12-28';
export const USUARIO = 'ejemplo';
export const CLAVE = 'clave-de-mentira';
/** El 26 de diciembre de 2026 a las 21:40 de Lima: 02:40 del 27 en UTC. */
export const INGRESO_ANTERIOR = Date.UTC(2026, 11, 27, 2, 40);

export const idDeBodega = (n: number) =>
  `00000000-0000-4000-8000-${String(n).padStart(12, '0')}`;
export const idDePago = (n: number) => `00000000-0000-4000-9000-${String(n).padStart(12, '0')}`;

const bodega = (n: number, otros: Partial<BodegaDelPanel>): BodegaDelPanel => ({
  id: idDeBodega(n),
  nombre: 'Bodega inventada',
  celular: `90000000${n}`,
  plan: 'negocio',
  estado: 'prueba',
  ultimo_dia: '2027-01-06',
  registrada: '2026-12-22',
  ...otros,
});

/** 40 letras. */
export const NOMBRE_LARGO = 'Bodega y Librería Santa Rosa de la Unión';

export const ROSITA = bodega(1, { nombre: 'Bodega Rosita' });
export const NANDU = bodega(2, {
  nombre: 'Bodega Ñandú',
  estado: 'gracia',
  ultimo_dia: '2026-12-24',
});
export const LARGA = bodega(3, {
  nombre: NOMBRE_LARGO,
  estado: 'gracia',
  ultimo_dia: '2026-12-27',
});
export const SOL = bodega(4, {
  nombre: 'Minimarket El Sol',
  plan: 'basico',
  estado: 'activa',
  ultimo_dia: '2026-12-30',
});
export const CARMEN = bodega(5, { nombre: 'Bodega Doña Carmen', ultimo_dia: '2027-01-02' });
export const ESQUINA = bodega(6, {
  nombre: 'Bodega La Esquina',
  estado: 'solo_ver',
  ultimo_dia: '2026-12-10',
});
export const TODAS = [ROSITA, NANDU, LARGA, SOL, CARMEN, ESQUINA];

/** Lo que cubren uno o más meses desde el 06/01/2027, hasta 24 meses después de `HOY`. A mano. */
export const FECHAS = [
  ...['2027-02-06', '2027-03-06', '2027-04-06', '2027-05-06', '2027-06-06', '2027-07-06'],
  ...['2027-08-06', '2027-09-06', '2027-10-06', '2027-11-06', '2027-12-06', '2028-01-06'],
  ...['2028-02-06', '2028-03-06', '2028-04-06', '2028-05-06', '2028-06-06', '2028-07-06'],
  ...['2028-08-06', '2028-09-06', '2028-10-06', '2028-11-06', '2028-12-06'],
];

export const pago = (n: number, otros: Partial<Activacion> = {}): Activacion => ({
  id: idDePago(n),
  dia: '2026-12-28',
  administrador: USUARIO,
  plan: 'basico',
  meses: 1,
  monto: 3000,
  ultimo_dia: '2027-02-06',
  deshecha: false,
  ...otros,
});

/** Los textos de «Errores», en `valores.md`. */
export const MENSAJE = {
  credenciales_invalidas:
    'El usuario, la contraseña o el código no son correctos. Cada código sirve una sola vez: espera el siguiente.',
  sesion_cerrada: 'Vuelve a entrar con tu usuario, tu contraseña y tu código.',
  conexion_frenada: 'Hay muchos errores desde tu internet. Por seguridad, hay que esperar.',
  demasiados_intentos:
    'El código se escribió mal varias veces. Si no fuiste tú, alguien sabe tu contraseña: crea otra desde el servidor.',
  bodega_no_existe: 'Esa bodega ya no está.',
  activacion_no_existe: 'Ese pago no está en esta bodega.',
  bodega_cambiada:
    'Esta bodega cambió mientras la mirabas. Revisa cómo está y hazlo otra vez si hace falta.',
  activacion_ya_guardada: 'Este pago ya se había guardado con otros datos. Vale el primero.',
  meses_invalidos:
    'Elige de 1 a 12 meses. Una bodega no puede quedar pagada a más de 24 meses de hoy.',
  monto_invalido: 'El monto va de S/ 0.00 a S/ 99999.99.',
  no_disponible: 'El servidor está ocupado. Prueba de nuevo.',
  pedido_invalido: 'Ese pedido no se entiende.',
  // 021.
  bodega_sin_dueno: 'El número de esta bodega se liberó. Nadie entra con ella.',
  bodega_activada:
    'Esta bodega ya tuvo un pago anotado. Su número no se puede liberar.',
  demasiados_codigos: 'Hoy se crearon 20 códigos. Por seguridad, hay que esperar.',
} as const;

export const SIN_CONEXION =
  'No hay conexión con el servidor. Revisa tu internet y prueba de nuevo.';
export const EN_DUDA = 'No sabemos si se guardó. Toca «Probar de nuevo»: no se anotará dos veces.';
export const DESHECHO_LISTO = 'Listo. Ese pago ya no cuenta.';
export const YA_DESHECHO = 'Ese pago ya se deshizo. Mira cómo quedó la bodega.';
export const SE_CERRARA = 'Se cerrará en sus celulares, menos en el último que usó el dueño.';
export const MONTO_MAL = 'Escribe cuánto te pagó, por ejemplo 30 o 30.50.';

/** Los que da el servidor simulado, en orden: el primero, el de los dibujos 45 (021). */
export const CODIGOS = ['123456789012', '222233334444', '001234567890'];
/** «29/12/2026, 10:40» en Lima. No son 24 horas desde que se crea en las pruebas: el panel no suma. */
export const VENCE = Date.UTC(2026, 11, 29, 15, 40);
