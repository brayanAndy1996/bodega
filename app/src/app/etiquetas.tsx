// 13b Etiquetas (spec 018). Se abre desde «Productos», desde «Detalle» con `?producto=` y desde
// «Ajustes».
import { crearEtiquetas, type Producto, type TamanoEtiquetas } from '@mi-bodega/cliente';
import { useLocalSearchParams, useRouter } from 'expo-router';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  ActivityIndicator,
  FlatList,
  Image,
  Pressable,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';

import impresora from '../../../docs/diseno/iconos/impresora.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { cerradaPorElServidor, NO_PUDO_CERRAR } from '../acceso/navegacion';
import { usePreferencias } from '../acceso/preferencias';
import { sesionGuardada } from '../acceso/sesion';
import { direccionDelServidor } from '../conexion/direccion';
import { color, conAlfa, espacio, letra, tamanos } from '../diseno';
import { compartirPdf } from '../etiquetas/compartir';
import { pedidas, TOPE } from '../etiquetas/cuantas';
import { esAngosto, FilaEtiqueta } from '../etiquetas/FilaEtiqueta';
import { Muestra } from '../etiquetas/Muestra';
import * as textos from '../etiquetas/textos';
import { buscar } from '../productos/buscar';
import { NotaSinInternet } from '../productos/Destacado';
import { SinTarjetas } from '../productos/SinTarjetas';
import { useCatalogo } from '../productos/useCatalogo';
import { useReintento } from '../productos/useEnvio';
import { Pie } from '../ventas/Pie';

type Elemento = { id: string; titulo: string } | { id: string; producto: Producto };

export default function Etiquetas() {
  const { producto: pedido } = useLocalSearchParams<{ producto?: string }>();
  const router = useRouter();
  const deCatalogo = useCatalogo();
  const { sesion, catalogo, sinInternet, noPudoCerrar } = deCatalogo;
  useReintento(sinInternet);
  const angosta = esAngosto(useWindowDimensions().width);
  const [preferencias, cambiarPreferencias] = usePreferencias();
  // El de esta vez, aunque el celular no haya podido guardarlo.
  const [elegido, setElegido] = useState<TamanoEtiquetas | null>(null);
  const tamano = elegido ?? preferencias?.tamano ?? 'a4';
  // Lo escrito en cada casilla. No se guarda al salir.
  const [casillas, setCasillas] = useState<Record<string, string>>({});
  const [aviso, setAviso] = useState<{ texto: string; bueno?: boolean } | null>(null);
  const [creando, setCreando] = useState(false);
  const ocupado = useRef(false);
  const abierta = useRef(true);
  useEffect(() => {
    abierta.current = true;
    return () => {
      abierta.current = false;
    };
  }, []);

  // El que vino en la dirección; si el celular no lo tiene, se abre sin él.
  const este = catalogo.productos.find((p) => p.id === pedido);
  const propios = useMemo(
    () => buscar(catalogo.productos, '').filter((p) => p.codigo.startsWith('2') && p.id !== pedido),
    [catalogo.productos, pedido],
  );
  const lista = este ? [este, ...propios] : propios;
  // El que vino de «Detalle» empieza en 1.
  const valores =
    este && casillas[este.id] === undefined ? { ...casillas, [este.id]: '1' } : casillas;
  const etiquetas = pedidas(
    lista.map((p) => p.id),
    valores,
  );
  const total = etiquetas.reduce((suma, { cuantas }) => suma + cuantas, 0);

  const alCambiar = useCallback((id: string, casilla: string) => {
    setCasillas((antes) => ({ ...antes, [id]: casilla }));
    setAviso(null);
  }, []);

  function elegir(cual: TamanoEtiquetas) {
    setElegido(cual);
    setAviso(null);
    void cambiarPreferencias({ tamano: cual }).then((salio) => {
      if (salio === 'fallo') setAviso({ texto: textos.NO_SE_GUARDO });
    });
  }

  async function crear() {
    if (ocupado.current || !sesion) return;
    ocupado.current = true;
    setCreando(true);
    setAviso(null);
    const { token } = sesion;
    const terminar = (texto: string | null, bueno?: boolean) => {
      ocupado.current = false;
      setCreando(false);
      setAviso(texto ? { texto, bueno } : null);
    };

    const resultado = await crearEtiquetas(direccionDelServidor(), token, { tamano, etiquetas });
    if (!abierta.current) return;
    if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
      const cierre = await cerradaPorElServidor(router, token, resultado.mensaje);
      if (cierre !== 'borrada') terminar(cierre === 'fallo' ? NO_PUDO_CERRAR : null);
      return;
    }
    // Mientras tanto se salió, o entró otra persona: lo que llegó ya no es de nadie aquí.
    const cual = await sesionGuardada(token);
    if (cual === 'otra' || cual === 'ninguna') return terminar(null);
    if (resultado.estado === 'sin_conexion') return terminar(textos.SIN_RESPUESTA);
    if (resultado.estado === 'rechazado') return terminar(resultado.mensaje);
    const salio = await compartirPdf(resultado.datos);
    if (!abierta.current) return;
    if (salio === 'cerrado') return terminar(textos.LISTO, true);
    terminar(salio === 'sin_espacio' ? textos.SIN_ESPACIO : textos.SIN_MODULO);
  }

  if (noPudoCerrar || catalogo.productos.length === 0) {
    return (
      <Fondo>
        <View style={estilos.sola}>
          <Encabezado titulo={textos.TITULO} />
          <SinTarjetas
            deCatalogo={deCatalogo}
            alAgregar={() => router.navigate('/producto/nuevo')}
          />
        </View>
      </Fondo>
    );
  }

  if (lista.length === 0) {
    // Mientras baja la primera vez no se sabe si hay.
    const cargando = !catalogo.completo && !catalogo.fallo;
    return (
      <Fondo>
        <View style={estilos.sola}>
          <Encabezado titulo={textos.TITULO} />
          {cargando ? (
            <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
          ) : (
            <View style={estilos.nada}>
              <View style={estilos.sombra}>
                <Image source={impresora} resizeMode="contain" style={estilos.dibujo} />
              </View>
              <Text style={estilos.destacado}>{textos.SIN_CODIGOS}</Text>
              <Text style={estilos.detalle}>{textos.SIN_CODIGOS_DETALLE}</Text>
            </View>
          )}
        </View>
      </Fondo>
    );
  }

  const elementos: Elemento[] = [
    ...(este
      ? [
          { id: 'este', titulo: textos.ESTE },
          { id: este.id, producto: este },
        ]
      : []),
    ...(propios.length > 0
      ? [
          { id: 'propios', titulo: textos.PROPIOS },
          ...propios.map((producto) => ({ id: producto.id, producto })),
        ]
      : []),
  ];
  const pasa = total > TOPE;

  return (
    <Fondo
      fijo
      barra={
        <Pie>
          {sinInternet ? <NotaSinInternet texto={textos.SIN_INTERNET} compacta={angosta} /> : null}
          {pasa ? <Aviso texto={textos.MAS_DEL_TOPE} /> : null}
          {aviso ? <Aviso {...aviso} /> : null}
          <Boton
            texto={creando ? textos.CREANDO : textos.crear(total)}
            alTocar={() => void crear()}
            ocupado={creando}
            apagado={total === 0 || pasa || sinInternet}
          />
        </Pie>
      }
    >
      <FlatList
        data={elementos}
        keyExtractor={(elemento) => elemento.id}
        extraData={[casillas, creando]}
        renderItem={({ item }) =>
          'titulo' in item ? (
            <Text style={estilos.titulo} accessibilityRole="header">
              {item.titulo}
            </Text>
          ) : (
            <FilaEtiqueta
              producto={item.producto}
              casilla={valores[item.id] ?? '0'}
              alCambiar={alCambiar}
              editable={!creando}
            />
          )
        }
        ItemSeparatorComponent={angosta ? SeparadorCorto : Separador}
        initialNumToRender={8}
        maxToRenderPerBatch={8}
        windowSize={7}
        keyboardShouldPersistTaps="handled"
        contentContainerStyle={estilos.lista}
        ListHeaderComponent={
          <View style={estilos.cabeza}>
            <Encabezado titulo={textos.TITULO} />
            <Text style={estilos.intro}>{textos.INTRO}</Text>
            <Muestra productos={este ? [este] : propios.slice(0, 2)} />
            <View style={estilos.conNota}>
              <View style={estilos.tamanos} accessibilityRole="radiogroup">
                {textos.TAMANOS.map((opcion) => {
                  const marcado = opcion.tamano === tamano;
                  return (
                    <Pressable
                      key={opcion.tamano}
                      onPress={() => elegir(opcion.tamano)}
                      accessibilityRole="radio"
                      accessibilityLabel={opcion.nombre}
                      accessibilityState={{ checked: marcado }}
                      style={[estilos.tamano, marcado && estilos.marcado]}
                    >
                      <Text
                        style={[estilos.textoTamano, marcado && estilos.textoMarcado]}
                        numberOfLines={1}
                        adjustsFontSizeToFit
                      >
                        {opcion.nombre}
                      </Text>
                    </Pressable>
                  );
                })}
              </View>
              <Text style={estilos.intro}>
                {textos.TAMANOS.find((opcion) => opcion.tamano === tamano)!.nota}
              </Text>
            </View>
          </View>
        }
      />
    </Fondo>
  );
}

const Separador = () => <View style={estilos.separador} />;
const SeparadorCorto = () => <View style={estilos.separadorCorto} />;

const estilos = StyleSheet.create({
  sola: { gap: 16, paddingBottom: 20 },
  lista: { paddingTop: 26, paddingHorizontal: espacio.margen, paddingBottom: 20 },
  cabeza: { gap: 12, marginBottom: 12 },
  intro: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  conNota: { gap: 6 },
  tamanos: {
    flexDirection: 'row',
    gap: 4,
    padding: 4,
    borderRadius: 26,
    backgroundColor: conAlfa(color.blanco, 0.6),
  },
  tamano: {
    flex: 1,
    minHeight: 48,
    paddingHorizontal: 4,
    borderRadius: 22,
    alignItems: 'center',
    justifyContent: 'center',
  },
  marcado: {
    backgroundColor: color.blanco,
    boxShadow: `0px 4px 12px ${conAlfa(color.tinta, 0.12)}`,
  },
  textoTamano: { fontFamily: letra.semi, fontSize: 15, color: color.tinta },
  textoMarcado: { color: color.verde },
  titulo: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  separador: { height: 10 },
  separadorCorto: { height: 8 },
  nada: { paddingTop: 60, paddingHorizontal: 10, alignItems: 'center', gap: 18 },
  sombra: { filter: `drop-shadow(0px 16px 16px ${conAlfa(color.tinta, 0.2)})` },
  dibujo: { width: 150, height: 150 },
  destacado: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 28,
    color: color.tinta,
  },
  detalle: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tintaSuave,
  },
});
