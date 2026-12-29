// El mensaje que arma el panel y que la persona pega en la app (spec 021, contrato/valores.md, «El
// mensaje»), escrito a mano y una sola vez: las pruebas del panel comprueban que arma este, y las de la
// app, que lo entiende. No es una prueba, y no importa nada: lo leen los dos programas.

export const mensajeDelPanel = (codigo = '1234 5678 9012', vence = '29/12/2026, 10:40') =>
  [
    'Hola. Este es tu código para crear un PIN nuevo en Mi Bodega:',
    codigo,
    `Vence el ${vence} y sirve una vez.`,
    'En la app toca «¿Olvidaste tu PIN?» y luego «Ya tengo mi código».',
    'No se lo des a nadie. Si no lo pediste, no hagas nada: tu PIN sigue igual.',
  ].join('\n');
