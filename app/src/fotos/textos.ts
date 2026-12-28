// Lo que dicen las fotos de los productos (spec 019; contrato/valores.md, «Textos en la app»).

/** El título de «Foto» y, para el lector de pantalla, la foto del detalle y del formulario. */
export const FOTO = 'Foto del producto';

export const TOMAR_OPCIONAL = 'Tomar foto (opcional)';
export const CAMBIAR = 'Cambiar foto';
export const QUITAR = 'Quitar foto';

export const DENTRO_DEL_CUADRO = 'Pon el producto dentro del cuadro';
export const SOLO_TU_BODEGA = 'Solo la ve tu bodega.';
export const TOMAR = 'Tomar foto';
export const DE_LA_GALERIA = 'Elegir de tu galería';
export const PREPARANDO = 'Preparando la foto…';

export const FALTA_PERMISO = 'Para tomar la foto, permite usar la cámara.';
export const PERMITIR = 'Permitir cámara';
export const NEGADO_SIEMPRE = 'Abre los ajustes de tu celular y permite la cámara a esta app.';
export const ABRIR_AJUSTES = 'Abrir ajustes';
export const CAMARA_FALLA = 'No pudimos abrir la cámara.';
export const PROBAR = 'Probar de nuevo';

/** Por qué `reducir` no dio una foto. */
export const NO_SALIO = {
  no_se_abre: 'No pudimos abrir esa foto. Elige otra.',
  sin_espacio: 'Tu celular no pudo guardar la foto. Revisa que tenga espacio.',
  sin_modulo: 'Esta app no puede poner fotos. Instala otra vez «Mi Bodega» con su archivo nuevo.',
};

/** El producto entró y la foto no. `porque`: el mensaje del servidor, si contestó. */
export const faltaLaFoto = (porque = 'Toca «Guardar producto» otra vez.') =>
  `Tu producto ya está guardado, pero la foto no. ${porque}`;
export const NO_SE_QUITO =
  'Tu producto ya está guardado, pero la foto sigue ahí. Toca «Guardar producto» otra vez.';
/** Se descartó una que ya había entrado, y la caja la vuelve a mostrar. */
export const SU_FOTO_ES_ESTA =
  'Tu producto ya está guardado, pero su foto es esta. Si no la quieres, toca «Quitar foto» y guarda otra vez.';
