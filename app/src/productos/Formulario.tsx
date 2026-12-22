// El formulario de Producto nuevo y Editar producto.
import { guardarProducto, type Producto } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { randomUUID } from 'expo-crypto';
import { Stack, useFocusEffect, useIsFocused, useRouter } from 'expo-router';
import { useCallback, useEffect, useRef, useState } from 'react';
import { BackHandler, Pressable, StyleSheet, Text, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Campo } from '../acceso/Campo';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { cerradaPorElServidor, NO_PUDO_CERRAR } from '../acceso/navegacion';
import { centimos, escribirSoles, leerSoles } from '../calculo';
import { direccionDelServidor } from '../conexion/direccion';
import { color, conAlfa, degradado, letra, lineal, tamanos } from '../diseno';
import { actualizarCatalogo, guardarEnCatalogo, verCatalogo } from './catalogo';
import { leerCodigo, sinSeparadores } from './codigo';
import { dejar, useRecado } from './recados';
import { precioDe } from './TarjetaProducto';
import type { useCatalogo } from './useCatalogo';

const SIN_RESPUESTA =
  'No hay conexión con el servidor. Toca «Guardar producto» otra vez: no se va a repetir.';

const AVISO_DE_PRECIO = {
  vacio: 'Escribe el precio.',
  cero: 'El precio debe ser de S/ 0.01 o más.',
  alto: 'El precio más alto es S/ 99999.99.',
  forma: 'Escribe el precio así: 4.50',
};

const FORMAS = [
  ['unidad', 'Por unidad'],
  ['kilo', 'Por kilo'],
] as const;

/** Con `original` se edita ese producto; sin él se crea uno. */
export function Formulario({
  original,
  deCatalogo: { sesion, sinInternet, noPudoCerrar },
}: {
  original?: Producto;
  deCatalogo: ReturnType<typeof useCatalogo>;
}) {
  const router = useRouter();
  const enfocada = useIsFocused();
  const delEscaner = useRecado('nuevo');
  // El mismo en cada reintento: el servidor no lo repite.
  const [id] = useState(() => original?.id ?? randomUUID());
  const [codigo, setCodigo] = useState(original?.codigo ?? delEscaner?.codigo ?? '');
  const [nombre, setNombre] = useState(original?.nombre ?? '');
  const [forma, setForma] = useState<Producto['se_vende_por']>(original?.se_vende_por ?? 'unidad');
  const [precio, setPrecio] = useState(
    // Sin el «S/», que ya está en la casilla.
    original ? escribirSoles(centimos(original.precio)).slice(3) : '',
  );
  const [edicion, setEdicion] = useState(original?.edicion);
  const [aviso, setAviso] = useState(delEscaner?.aviso ?? null);
  const [repetido, setRepetido] = useState<Producto | null>(null);
  const [cambiado, setCambiado] = useState<Producto | null>(null);
  const [enviando, setEnviando] = useState(false);
  const [guardado, setGuardado] = useState(false);
  const ocupado = useRef(false);

  // Mientras se guarda no se puede volver atrás: la persona siempre ve en qué quedó.
  useEffect(() => {
    if (!enviando) return;
    const atras = BackHandler.addEventListener('hardwareBackPress', () => true);
    return () => atras.remove();
  }, [enviando]);

  useEffect(() => {
    if (!guardado || !enfocada) return;
    dejar('guardado', id);
    // Al editar se vuelve a su detalle; al crear, el detalle reemplaza al formulario.
    if (original) router.dismissTo(`/producto/${id}`);
    else router.replace(`/producto/${id}`);
  }, [guardado, enfocada, id, original, router]);

  // Sin internet se comprueba cada 5 segundos, para habilitar el botón solo.
  useFocusEffect(
    useCallback(() => {
      if (!sinInternet) return;
      const reloj = setInterval(() => void actualizarCatalogo(), 5000);
      return () => clearInterval(reloj);
    }, [sinInternet]),
  );

  /** El otro producto que el celular sabe que tiene ese código. */
  function conEse(texto: string): Producto | null {
    const leido = leerCodigo(texto);
    return verCatalogo().productos.find((p) => p.codigo === leido && p.id !== id) ?? null;
  }

  /** Al corregir, el aviso ya no viene al caso. El de «cambió» sigue: falta el segundo toque. */
  function corregir() {
    if (!cambiado) setAviso(null);
  }

  function escanear() {
    dejar('alLeer', (leido) => {
      setCodigo(leido);
      setRepetido(conEse(leido));
      setAviso(null);
    });
    router.navigate('/escanear');
  }

  async function guardar() {
    if (ocupado.current || !sesion) return;
    setRepetido(null);
    setCambiado(null);
    const monto = leerSoles(precio);
    if (typeof monto !== 'number') return setAviso(AVISO_DE_PRECIO[monto]);

    ocupado.current = true;
    setEnviando(true);
    setAviso(null);
    const fallar = (texto: string | null) => {
      ocupado.current = false;
      setEnviando(false);
      setAviso(texto);
    };

    const escrito = sinSeparadores(codigo);
    const resultado = await guardarProducto(direccionDelServidor(), sesion.token, id, {
      ...(escrito ? { codigo: escrito } : {}),
      nombre,
      se_vende_por: forma,
      precio: monto,
      ...(edicion ? { edicion } : {}),
    });

    if (resultado.estado === 'listo') {
      await guardarEnCatalogo(sesion.token, resultado.datos);
      return setGuardado(true);
    }
    if (resultado.estado === 'sin_conexion') return fallar(SIN_RESPUESTA);
    if (resultado.codigo === 'sesion_cerrada') {
      const cierre = await cerradaPorElServidor(router, sesion.token);
      if (cierre !== 'borrada') fallar(cierre === 'fallo' ? NO_PUDO_CERRAR : null);
      return;
    }
    const { producto } = resultado;
    if (!producto) return fallar(resultado.mensaje);
    void guardarEnCatalogo(sesion.token, producto);
    if (resultado.codigo === 'codigo_repetido') {
      setRepetido(producto);
      return fallar(null);
    }
    // Cambió mientras tanto: el próximo toque guarda lo escrito sobre lo de ahora.
    setCambiado(producto);
    setEdicion(producto.edicion);
    fallar(resultado.mensaje);
  }

  return (
    <Fondo>
      <Stack.Screen options={{ gestureEnabled: !enviando }} />
      <View style={estilos.formulario}>
        <Encabezado titulo={original ? 'Editar producto' : 'Producto nuevo'} sinVolver={enviando} />
        <View style={estilos.conAyuda}>
          <Campo
            rotulo="Código de barras"
            value={codigo}
            onChangeText={(texto) => {
              setCodigo(texto);
              setRepetido(null);
              corregir();
            }}
            onBlur={() => setRepetido(conEse(codigo))}
            placeholder="Escanea o escribe"
            placeholderTextColor={color.tintaSuave}
            keyboardType="number-pad"
            boton={
              <Pressable
                onPress={escanear}
                disabled={enviando}
                accessibilityRole="button"
                accessibilityLabel="Escanear código"
                style={({ pressed }) => [estilos.escanear, pressed && estilos.apagado]}
              >
                <LinearGradient {...lineal(degradado.boton, 48, 48)} style={estilos.relleno}>
                  <Icono nombre="escaner" tamano={23} color={color.blanco} grosor={1.9} />
                </LinearGradient>
              </Pressable>
            }
          />
          <Text style={estilos.ayuda}>¿No tiene código? Déjalo vacío y la app crea uno.</Text>
        </View>
        <Campo
          rotulo="Nombre"
          value={nombre}
          onChangeText={(texto) => {
            setNombre(texto);
            corregir();
          }}
        />
        <View style={estilos.formas} accessibilityRole="radiogroup">
          {FORMAS.map(([valor, texto]) => {
            const elegida = forma === valor;
            return (
              <Pressable
                key={valor}
                onPress={() => setForma(valor)}
                hitSlop={2}
                accessibilityRole="radio"
                accessibilityLabel={texto}
                accessibilityState={{ checked: elegida }}
                style={[estilos.forma, elegida && estilos.elegida]}
              >
                <Text style={[estilos.textoForma, elegida && estilos.textoElegida]}>{texto}</Text>
              </Pressable>
            );
          })}
        </View>
        <Campo
          rotulo="Precio de venta"
          prefijo="S/"
          sufijo={forma === 'kilo' ? 'el kilo' : 'cada uno'}
          grande
          value={precio}
          onChangeText={(texto) => {
            setPrecio(texto);
            corregir();
          }}
          keyboardType="decimal-pad"
        />
      </View>

      <View style={estilos.abajo}>
        {noPudoCerrar ? <Aviso texto={NO_PUDO_CERRAR} /> : null}
        {sinInternet ? <Aviso texto="Necesitas internet para guardar." /> : null}
        {aviso ? (
          <Aviso texto={aviso}>
            {cambiado ? (
              <Text style={estilos.ahora}>
                {`Ahora está así: ${cambiado.nombre}, por ${cambiado.se_vende_por}, ${precioDe(cambiado)}.`}
              </Text>
            ) : null}
          </Aviso>
        ) : null}
        {repetido ? (
          <Aviso texto={`Ese código ya es de «${repetido.nombre}».`}>
            <Pressable
              onPress={() => router.navigate(`/producto/${repetido.id}`)}
              disabled={enviando}
              accessibilityRole="link"
              accessibilityLabel="Ver ese producto"
              style={({ pressed }) => [estilos.ver, pressed && estilos.apagado]}
            >
              <Text style={estilos.textoVer}>Ver ese producto</Text>
              <Icono nombre="flecha" tamano={18} color={color.verde} grosor={2.2} />
            </Pressable>
          </Aviso>
        ) : null}
        <Boton
          texto="Guardar producto"
          alTocar={() => void guardar()}
          ocupado={enviando}
          apagado={sinInternet}
        />
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  formulario: { gap: 18 },
  conAyuda: { gap: 8 },
  ayuda: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  escanear: { width: 48, height: 48, borderRadius: 14 },
  relleno: { flex: 1, borderRadius: 14, alignItems: 'center', justifyContent: 'center' },
  apagado: { opacity: 0.7 },
  formas: {
    flexDirection: 'row',
    gap: 4,
    padding: 4,
    borderRadius: 26,
    backgroundColor: color.tarjeta,
  },
  forma: {
    flex: 1,
    minHeight: 44,
    borderRadius: 22,
    alignItems: 'center',
    justifyContent: 'center',
  },
  elegida: {
    backgroundColor: color.blanco,
    boxShadow: `0px 4px 12px ${conAlfa(color.tinta, 0.12)}`,
  },
  textoForma: { fontFamily: letra.semi, fontSize: 15, color: color.tinta },
  textoElegida: { color: color.verde },
  abajo: { marginTop: 'auto', paddingTop: 16, paddingBottom: 20, gap: 12 },
  ahora: { fontFamily: letra.media, fontSize: 15, color: color.rojo },
  // Con esto el aviso queda con su aire de abajo, como en el diseño.
  ver: { minHeight: 48, marginBottom: -12, flexDirection: 'row', alignItems: 'center', gap: 8 },
  textoVer: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.verde },
});
