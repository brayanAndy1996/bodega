// Lista sencilla con la tarjeta de 09-productos.
import {
  listarProductos,
  type Producto,
  salir,
  type SesionAbierta,
  SIN_CONEXION,
} from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useRouter } from 'expo-router';
import { useCallback, useEffect, useRef, useState } from 'react';
import { ActivityIndicator, Image, Pressable, StyleSheet, Text, View } from 'react-native';

import canasta from '../../../docs/diseno/iconos/canasta.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Fondo } from '../acceso/Fondo';
import { irSinVuelta } from '../acceso/navegacion';
import { borrarSesion, leerSesion } from '../acceso/sesion';
import { centimos, escribirSoles } from '../calculo';
import { direccionDelServidor } from '../conexion/direccion';
import { color, conAlfa, degradado, letra, lineal, radio, tactil, tamanos } from '../diseno';

type Lista =
  | { estado: 'cargando' }
  | { estado: 'listo'; productos: Producto[] }
  | { estado: 'fallo'; mensaje: string };

const FONDO_IMAGEN = {
  angulo: 145,
  colores: [color.blanco, degradado.fondo.colores[2]!],
  posiciones: [0, 1],
};

export default function Productos() {
  const router = useRouter();
  const [sesion, setSesion] = useState<SesionAbierta | null>(null);
  const [lista, setLista] = useState<Lista>({ estado: 'cargando' });
  const [avisoSalir, setAvisoSalir] = useState<string | null>(null);
  const [saliendo, setSaliendo] = useState(false);
  const ocupado = useRef(false);

  const sesionCerrada = useCallback(
    async (mensaje: string) => {
      await borrarSesion();
      irSinVuelta(router, { pathname: '/ingreso', params: { aviso: mensaje } });
    },
    [router],
  );

  const cargar = useCallback(async () => {
    const guardada = await leerSesion();
    if (!guardada) return irSinVuelta(router, '/');
    setSesion(guardada);
    const resultado = await listarProductos(direccionDelServidor(), guardada.token);
    if (resultado.estado === 'listo') {
      setLista({ estado: 'listo', productos: resultado.datos });
    } else if (resultado.estado === 'sin_conexion') {
      setLista({ estado: 'fallo', mensaje: SIN_CONEXION });
    } else if (resultado.codigo === 'sesion_cerrada') {
      await sesionCerrada(resultado.mensaje);
    } else {
      setLista({ estado: 'fallo', mensaje: resultado.mensaje });
    }
  }, [router, sesionCerrada]);

  useEffect(() => {
    void cargar();
  }, [cargar]);

  const reintentar = () => {
    setAvisoSalir(null);
    setLista({ estado: 'cargando' });
    void cargar();
  };

  async function cerrar() {
    if (ocupado.current || !sesion) return;
    ocupado.current = true;
    setSaliendo(true);
    setAvisoSalir(null);
    const resultado = await salir(direccionDelServidor(), sesion.token);
    if (resultado.estado === 'listo') {
      await borrarSesion();
      return irSinVuelta(router, '/');
    }
    if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
      return sesionCerrada(resultado.mensaje);
    }
    ocupado.current = false;
    setSaliendo(false);
    setAvisoSalir(resultado.estado === 'rechazado' ? resultado.mensaje : SIN_CONEXION);
  }

  const aviso = avisoSalir ?? (lista.estado === 'fallo' ? lista.mensaje : null);

  return (
    <Fondo>
      <View style={estilos.contenido}>
        <View style={estilos.encabezado}>
          <View style={estilos.titulos}>
            <Text style={estilos.titulo} accessibilityRole="header">
              Productos
            </Text>
            <Text style={estilos.bodega}>{sesion?.bodega.nombre}</Text>
          </View>
          <Pressable
            onPress={() => void cerrar()}
            disabled={saliendo}
            accessibilityRole="button"
            accessibilityLabel="Salir"
            accessibilityState={{ disabled: saliendo, busy: saliendo }}
            style={({ pressed }) => [estilos.salir, (pressed || saliendo) && estilos.apagado]}
          >
            <Text style={estilos.textoSalir}>Salir</Text>
          </Pressable>
        </View>

        {aviso ? <Aviso texto={aviso} /> : null}

        {lista.estado === 'cargando' ? (
          <View style={estilos.cargando}>
            <ActivityIndicator size="large" color={color.verde} />
            <Text style={estilos.nota}>Cargando tus productos…</Text>
          </View>
        ) : null}

        {lista.estado === 'fallo' ? <Boton texto="Probar de nuevo" alTocar={reintentar} /> : null}

        {lista.estado === 'listo' && lista.productos.length === 0 ? (
          <Text style={[estilos.nota, estilos.vacia]}>Todavía no tienes productos.</Text>
        ) : null}

        {lista.estado === 'listo'
          ? lista.productos.map((producto) => <Tarjeta key={producto.id} producto={producto} />)
          : null}
      </View>
    </Fondo>
  );
}

function Tarjeta({ producto }: { producto: Producto }) {
  return (
    <View style={estilos.tarjeta} accessible>
      <LinearGradient {...lineal(FONDO_IMAGEN, 56, 56)} style={estilos.marco}>
        <Image source={canasta} resizeMode="contain" style={estilos.imagen} />
      </LinearGradient>
      <View style={estilos.datos}>
        <Text style={estilos.nombre}>{producto.nombre}</Text>
        <Text style={estilos.forma}>
          {producto.se_vende_por === 'kilo' ? 'Por kilo' : 'Por unidad'}
        </Text>
      </View>
      <Text style={estilos.precio}>{escribirSoles(centimos(producto.precio))}</Text>
    </View>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 11, paddingBottom: 20 },
  encabezado: { flexDirection: 'row', alignItems: 'center', gap: 8 },
  titulos: { flex: 1 },
  titulo: { fontFamily: letra.negrita, fontSize: tamanos.titulo, color: color.tinta },
  bodega: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  salir: {
    minHeight: tactil.minimo,
    minWidth: 72,
    paddingHorizontal: 18,
    borderRadius: radio.boton,
    backgroundColor: color.tarjeta,
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoSalir: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  apagado: { opacity: 0.7 },
  cargando: { alignItems: 'center', gap: 12, paddingTop: 48 },
  nota: { fontFamily: letra.normal, fontSize: tamanos.cuerpo, color: color.tintaSuave },
  vacia: { textAlign: 'center', paddingTop: 48 },
  tarjeta: {
    paddingVertical: 9,
    paddingLeft: 9,
    paddingRight: 14,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
    borderRadius: radio.tarjeta,
    borderWidth: 1,
    borderColor: color.tarjetaBorde,
    backgroundColor: color.tarjeta,
    boxShadow: `0px 8px 22px ${conAlfa(color.tinta, 0.08)}`,
  },
  marco: {
    width: 56,
    height: 56,
    borderRadius: radio.imagen,
    alignItems: 'center',
    justifyContent: 'center',
  },
  imagen: { width: 42, height: 42 },
  datos: { flex: 1, minWidth: 0 },
  nombre: { fontFamily: letra.semi, fontSize: 15, lineHeight: 19.5, color: color.tinta },
  forma: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  precio: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
});
