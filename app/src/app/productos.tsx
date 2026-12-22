// Lista sencilla con la tarjeta de 09-productos.
import {
  listarProductos,
  type Producto,
  type SesionAbierta,
  SIN_CONEXION,
} from '@mi-bodega/cliente';
import { useRouter } from 'expo-router';
import { useCallback, useEffect, useState } from 'react';
import { ActivityIndicator, Image, Pressable, StyleSheet, Text, View } from 'react-native';

import canasta from '../../../docs/diseno/iconos/canasta.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { cerradaPorElServidor, irSinVuelta, NO_PUDO_CERRAR } from '../acceso/navegacion';
import { leerSesion } from '../acceso/sesion';
import { estiloTarjeta, Marco } from '../acceso/Tarjeta';
import { centimos, escribirSoles } from '../calculo';
import { direccionDelServidor } from '../conexion/direccion';
import { color, letra, radio, tactil, tamanos } from '../diseno';

type Lista =
  | { estado: 'cargando' }
  | { estado: 'listo'; productos: Producto[] }
  | { estado: 'fallo'; mensaje: string };

export default function Productos() {
  const router = useRouter();
  const [sesion, setSesion] = useState<SesionAbierta | null>(null);
  const [lista, setLista] = useState<Lista>({ estado: 'cargando' });
  // Cambia para volver a pedir la lista.
  const [intento, setIntento] = useState(0);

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
      const cierre = await cerradaPorElServidor(router, guardada.token);
      // Si ya hay otra sesión, la lista se pide con esa.
      if (cierre === 'otra') setIntento((n) => n + 1);
      if (cierre === 'fallo') setLista({ estado: 'fallo', mensaje: NO_PUDO_CERRAR });
    } else {
      setLista({ estado: 'fallo', mensaje: resultado.mensaje });
    }
  }, [router]);

  useEffect(() => {
    void cargar();
  }, [cargar, intento]);

  const reintentar = () => {
    setLista({ estado: 'cargando' });
    setIntento((n) => n + 1);
  };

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
            onPress={() => router.push('/ajustes')}
            accessibilityRole="button"
            accessibilityLabel="Ajustes"
            style={({ pressed }) => [estilos.ajustes, pressed && estilos.apagado]}
          >
            <Icono nombre="ajustes" tamano={20} color={color.tinta} grosor={1.9} />
            <Text style={estilos.textoAjustes}>Ajustes</Text>
          </Pressable>
        </View>

        {lista.estado === 'fallo' ? <Aviso texto={lista.mensaje} /> : null}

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
      <Marco lado={56}>
        <Image source={canasta} resizeMode="contain" style={estilos.imagen} />
      </Marco>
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
  ajustes: {
    minHeight: tactil.minimo,
    paddingHorizontal: 18,
    borderRadius: radio.boton,
    backgroundColor: color.tarjeta,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
  },
  textoAjustes: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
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
    ...estiloTarjeta,
  },
  imagen: { width: 42, height: 42 },
  datos: { flex: 1, minWidth: 0 },
  nombre: { fontFamily: letra.semi, fontSize: 15, lineHeight: 19.5, color: color.tinta },
  forma: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  precio: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
});
