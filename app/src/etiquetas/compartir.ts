// Guarda el PDF y abre el menú de compartir del celular. Los dos módulos se cargan al usarlos: en
// una app instalada antes de la 018 no están, y lo demás tiene que abrir igual (CA-22).

const ARCHIVO = 'Etiquetas.pdf';

async function cargar() {
  try {
    const archivos = await import('expo-file-system');
    const compartir = await import('expo-sharing');
    return (await compartir.isAvailableAsync()) ? { archivos, compartir } : null;
  } catch {
    return null;
  }
}

/**
 * Uno solo, en la carpeta de archivos pasajeros: el nuevo reemplaza al de antes. `cerrado`: el menú
 * se cerró, y no se sabe si se envió. Nunca lanza.
 */
export async function compartirPdf(
  pdf: Uint8Array,
): Promise<'cerrado' | 'sin_espacio' | 'sin_modulo'> {
  const modulos = await cargar();
  if (!modulos) return 'sin_modulo';
  let direccion: string;
  try {
    const { File, Paths } = modulos.archivos;
    const archivo = new File(Paths.cache, ARCHIVO);
    archivo.create({ overwrite: true });
    await archivo.write(pdf);
    direccion = archivo.uri;
  } catch {
    return 'sin_espacio';
  }
  try {
    await modulos.compartir.shareAsync(direccion, {
      mimeType: 'application/pdf',
      UTI: 'com.adobe.pdf',
    });
    return 'cerrado';
  } catch {
    return 'sin_modulo';
  }
}
