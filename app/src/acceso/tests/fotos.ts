// Lo que el servidor simulado de `apoyo.ts` sabe de las fotos (spec 019; contrato/valores.md, «Poner y
// quitar» y «Qué se acepta»). No es una prueba y no importa nada de la app.
import type { Producto } from '@mi-bodega/cliente';

import type { Respuesta } from './apoyo';

export const MENSAJE_FOTO = {
  fotoInvalida: 'Esa foto no sirve. Toma otra o elige otra.',
  fotoNoExiste: 'Esa foto ya no está.',
  fotoCambiada:
    'La foto de este producto cambió mientras elegías la tuya. Si guardas otra vez, queda la tuya.',
  fotoCambiadaAlQuitar: 'La foto de este producto ya es otra. Mírala antes de quitarla.',
  topeDeFotos: 'Tu bodega ya tiene 3000 fotos. Quita una para poner otra.',
  sinLugarParaFotos: 'Por ahora no se pueden guardar más fotos.',
};

const error = (status: number, codigo: string, mensaje: string, producto?: Producto): Respuesta => ({
  status,
  cuerpo: { codigo, mensaje, ...(producto ? { producto } : {}) },
});

/** Por qué no se acepta. Lo que mide solo se ve al abrirla: eso lo mira `reducir.test.ts`. */
export function noEsUnaFoto(bytes: Uint8Array): string | null {
  if (bytes.length < 1 || bytes.length > 153_600) return `una foto de ${bytes.length} bytes`;
  const empieza = bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff;
  const termina = bytes.at(-2) === 0xff && bytes.at(-1) === 0xd9;
  return empieza && termina ? null : 'no es un JPEG entero';
}

export function libroDeFotos({
  productos,
  poner: guardar,
  fotos,
  tope,
}: {
  productos: () => Producto[];
  /** Lo guarda con una `version` nueva y la misma `edicion`. */
  poner: (producto: Producto) => Producto;
  fotos: Map<string, Uint8Array>;
  tope: () => number;
}) {
  const buscar = (id: string) => productos().find((p) => p.id === id);
  const noEsta = error(404, 'producto_no_existe', 'Ese producto ya no está en tu bodega.');
  return {
    poner(id: string, foto: string, antes: string | null, bytes: Uint8Array): Respuesta {
      if (noEsUnaFoto(bytes)) return error(422, 'foto_invalida', MENSAJE_FOTO.fotoInvalida);
      const producto = buscar(id);
      if (!producto) return noEsta;
      if (producto.foto === foto) return { status: 200, cuerpo: producto };
      const suya = producto.foto ?? null;
      if (suya !== antes) return error(409, 'foto_cambiada', MENSAJE_FOTO.fotoCambiada, producto);
      if (productos().some((p) => p.foto === foto)) {
        return error(400, 'pedido_invalido', 'Esa foto es de otro producto.');
      }
      if (!suya && productos().filter((p) => p.foto).length >= tope()) {
        return error(409, 'tope_de_fotos', MENSAJE_FOTO.topeDeFotos, producto);
      }
      if (suya) fotos.delete(suya);
      fotos.set(foto, bytes);
      return { status: 200, cuerpo: guardar({ ...producto, foto }) };
    },
    quitar(id: string, foto: string): Respuesta {
      const producto = buscar(id);
      if (!producto) return noEsta;
      if (!producto.foto) return { status: 200, cuerpo: producto };
      if (producto.foto !== foto) {
        return error(409, 'foto_cambiada', MENSAJE_FOTO.fotoCambiadaAlQuitar, producto);
      }
      fotos.delete(foto);
      const sinFoto = { ...producto };
      delete sinFoto.foto;
      return { status: 200, cuerpo: guardar(sinFoto) };
    },
    ver(foto: string): Respuesta {
      const bytes = productos().some((p) => p.foto === foto) ? fotos.get(foto) : undefined;
      return bytes
        ? { status: 200, bytes }
        : error(404, 'foto_no_existe', MENSAJE_FOTO.fotoNoExiste);
    },
  };
}
