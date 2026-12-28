// La caja de la foto de «Producto nuevo» y «Editar» (11g; contrato/valores.md, «Textos en la app»), y
// lo que el formulario hace con ella. Nada sale del celular hasta guardar.
import { type Producto, ponerFoto, quitarFoto, type Resultado } from '@mi-bodega/cliente';
import { useEffect, useRef, useState } from 'react';
import { Image, Pressable, StyleSheet, Text, View } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { estiloTarjeta, Marco } from '../acceso/Tarjeta';
import { direccionDelServidor } from '../conexion/direccion';
import { color, letra, tactil, tamanos } from '../diseno';
import { guardarEnCatalogo } from '../productos/catalogo';
import { Ilustracion } from '../productos/Ilustracion';
import { cargarArchivos } from './disco';
import { FotoDeProducto } from './FotoDeProducto';
import { guardarPuesta } from './guardadas';
import { borrarElegida, type FotoElegida } from './reducir';
import {
  CAMBIAR,
  faltaLaFoto,
  FOTO,
  NO_SALIO,
  NO_SE_QUITO,
  QUITAR,
  SU_FOTO_ES_ESTA,
  TOMAR_OPCIONAL,
} from './textos';

const LADO = 104;

export type Envio =
  | { estado: 'listo' }
  | { estado: 'cerrada'; mensaje: string }
  | { estado: 'fallo'; aviso: string };

async function leer(uri: string): Promise<Uint8Array | null> {
  const archivos = await cargarArchivos();
  if (!archivos) return null;
  try {
    return await new archivos.File(uri).bytes();
  } catch {
    return null;
  }
}

/** La foto de un formulario: la que tiene el producto, la elegida o ninguna. */
export function useFotoDelFormulario(original?: Producto) {
  // La del servidor, según se vio aquí: es el `antes` al cambiarla y la que se quita.
  const [vista, setVista] = useState(original?.foto ?? undefined);
  const [elegida, setElegida] = useState<FotoElegida | null>(null);
  const [quitada, setQuitada] = useState(false);
  // Otro celular la cambió y aquí todavía se ve la elegida: la de ahora no se quita sin haberla visto.
  const [sinVer, setSinVer] = useState(false);
  /** Las que se enviaron desde aquí: una pudo entrar aunque la respuesta se perdiera. */
  const enviadas = useRef(new Set<string>());
  /** El archivo de la elegida mientras sea de este formulario. */
  const suyo = useRef<string | null>(null);

  function dejarElegida(nueva: FotoElegida | null) {
    if (suyo.current && suyo.current !== nueva?.uri) void borrarElegida(suyo.current);
    suyo.current = nueva?.uri ?? null;
    setElegida(nueva);
  }

  // Al salir sin guardar.
  useEffect(
    () => () => {
      if (suyo.current) void borrarElegida(suyo.current);
    },
    [],
  );

  /** Lo que dijo que no el servidor. */
  async function rechazo(token: string, resultado: Resultado<Producto>) {
    if (resultado.estado !== 'rechazado' || !resultado.producto) return;
    setVista(resultado.producto.foto ?? undefined);
    await guardarEnCatalogo(token, resultado.producto);
  }

  /** Con el producto ya guardado, como lo devolvió el servidor: pone la elegida, o quita la que se quitó. */
  async function enviar(token: string, { id: producto, foto }: Producto): Promise<Envio> {
    const url = direccionDelServidor();
    // La que hay ahora, si se vio aquí o se envió desde aquí.
    const suya = foto && enviadas.current.has(foto) ? foto : vista;
    if (elegida) {
      const jpeg = await leer(elegida.uri);
      if (!jpeg) {
        dejarElegida(null);
        return { estado: 'fallo', aviso: faltaLaFoto(NO_SALIO.no_se_abre) };
      }
      enviadas.current.add(elegida.id);
      // Si la que ya entró es esta misma, se repite el envío tal cual.
      const antes = suya === elegida.id ? vista : suya;
      const resultado = await ponerFoto(url, token, producto, elegida.id, antes ?? null, jpeg);
      if (resultado.estado === 'listo') {
        // Antes que el catálogo: si no, se bajaría la que ya está aquí.
        await guardarPuesta(token, elegida.id, elegida.uri);
        suyo.current = null;
        setElegida(null);
        setVista(elegida.id);
        setSinVer(false);
        await guardarEnCatalogo(token, resultado.datos);
        return { estado: 'listo' };
      }
      if (resultado.estado === 'sin_conexion') return { estado: 'fallo', aviso: faltaLaFoto() };
      if (resultado.codigo === 'sesion_cerrada') {
        return { estado: 'cerrada', mensaje: resultado.mensaje };
      }
      if (resultado.producto) setSinVer(true);
      await rechazo(token, resultado);
      return { estado: 'fallo', aviso: faltaLaFoto(resultado.mensaje) };
    }
    // Se descartó una que sí había entrado: se muestra, en vez de decir «Listo» con otra a la vista.
    if (!quitada && suya !== vista) {
      setVista(suya);
      return { estado: 'fallo', aviso: SU_FOTO_ES_ESTA };
    }
    if (!quitada || !suya) return { estado: 'listo' };
    const resultado = await quitarFoto(url, token, producto, suya);
    if (resultado.estado === 'listo') {
      setVista(undefined);
      setQuitada(false);
      await guardarEnCatalogo(token, resultado.datos);
      return { estado: 'listo' };
    }
    if (resultado.estado === 'rechazado') {
      if (resultado.codigo === 'sesion_cerrada') {
        return { estado: 'cerrada', mensaje: resultado.mensaje };
      }
      // Ya es otra: se muestra, y no se quita sin haberla visto.
      if (resultado.codigo === 'foto_cambiada') {
        setQuitada(false);
        await rechazo(token, resultado);
        return { estado: 'fallo', aviso: resultado.mensaje };
      }
    }
    return { estado: 'fallo', aviso: NO_SE_QUITO };
  }

  return {
    /** El archivo de la elegida. */
    elegida: elegida?.uri,
    /** La que tiene el producto y se sigue mostrando. */
    puesta: elegida || quitada ? undefined : vista,
    elegir: (foto: FotoElegida) => {
      dejarElegida(foto);
      setQuitada(false);
    },
    quitar: () => {
      // Con la de otro celular sin ver, solo se descarta la elegida: para quitar esa, otro toque.
      setQuitada(!(elegida && sinVer));
      setSinVer(false);
      dejarElegida(null);
    },
    enviar,
  };
}

export function CajaDeFoto({
  nombre,
  foto,
  alTomar,
  apagado,
}: {
  /** El escrito, para el dibujo mientras la foto no llega. */
  nombre: string;
  foto: ReturnType<typeof useFotoDelFormulario>;
  alTomar: () => void;
  apagado: boolean;
}) {
  const { elegida, puesta } = foto;
  if (!elegida && !puesta) {
    return (
      <Pressable
        onPress={alTomar}
        disabled={apagado}
        accessibilityRole="button"
        accessibilityLabel={TOMAR_OPCIONAL}
        style={({ pressed }) => [estilos.tomar, pressed && estilos.apagado]}
      >
        <Icono nombre="camara" tamano={28} color={color.verde} grosor={1.9} />
        <Text style={estilos.textoTomar}>{TOMAR_OPCIONAL}</Text>
      </Pressable>
    );
  }
  return (
    <View style={estilos.fila}>
      <View accessible accessibilityRole="image" accessibilityLabel={FOTO}>
        {elegida ? (
          <Image source={{ uri: elegida }} resizeMethod="resize" style={estilos.foto} />
        ) : (
          <FotoDeProducto id={puesta} lado={LADO} esquina={20}>
            <Marco lado={LADO} esquina={20}>
              <Ilustracion nombre={nombre} lado={76} />
            </Marco>
          </FotoDeProducto>
        )}
      </View>
      <View style={estilos.botones}>
        <Pressable
          onPress={alTomar}
          disabled={apagado}
          accessibilityRole="button"
          accessibilityLabel={CAMBIAR}
          style={({ pressed }) => [estilos.cambiar, pressed && estilos.apagado]}
        >
          <Icono nombre="camara" tamano={20} color={color.verde} grosor={1.9} />
          <Text style={estilos.textoCambiar}>{CAMBIAR}</Text>
        </Pressable>
        <Pressable
          onPress={foto.quitar}
          disabled={apagado}
          accessibilityRole="button"
          accessibilityLabel={QUITAR}
          style={({ pressed }) => [estilos.quitar, pressed && estilos.apagado]}
        >
          <Text style={estilos.textoQuitar}>{QUITAR}</Text>
        </Pressable>
      </View>
    </View>
  );
}

const estilos = StyleSheet.create({
  tomar: {
    ...estiloTarjeta,
    minHeight: LADO,
    paddingHorizontal: 16,
    borderWidth: 1.5,
    borderStyle: 'dashed',
    borderColor: color.verde,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 12,
  },
  textoTomar: { flexShrink: 1, fontFamily: letra.semi, fontSize: 15, color: color.verde },
  apagado: { opacity: 0.7 },
  fila: { flexDirection: 'row', alignItems: 'center', gap: 14 },
  foto: { width: LADO, height: LADO, borderRadius: 20 },
  botones: { flex: 1, minWidth: 0, gap: 8 },
  cambiar: {
    minHeight: tactil.minimo,
    paddingVertical: 4,
    paddingHorizontal: 12,
    borderRadius: 24,
    borderWidth: 1,
    borderColor: color.blanco,
    backgroundColor: color.tarjeta,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 9,
  },
  textoCambiar: {
    flexShrink: 1,
    fontFamily: letra.semi,
    fontSize: tamanos.cuerpo,
    color: color.verde,
  },
  quitar: { minHeight: tactil.minimo, alignItems: 'center', justifyContent: 'center' },
  textoQuitar: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.rojo },
});
