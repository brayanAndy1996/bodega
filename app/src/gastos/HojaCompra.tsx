// 52 «Compra» (spec 023): escribir lo que se pagó o anularla. Una que ya tiene monto va sin casillas y
// no está dibujada: queda para que la revise el usuario. Lo escrito vive solo mientras está abierta.
import type { Compra } from '@mi-bodega/cliente';
import { type ComponentRef, useEffect, useRef, useState } from 'react';
import {
  Keyboard,
  Pressable,
  StyleSheet,
  Text,
  type TextInput,
  useWindowDimensions,
  View,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Aviso } from '../acceso/Aviso';
import { Boton, BotonClaro } from '../acceso/Boton';
import { Campo } from '../acceso/Campo';
import { BotonRedondo } from '../acceso/Encabezado';
import { estiloTarjeta, Marco } from '../acceso/Tarjeta';
import { leerSoles } from '../calculo';
import { color, letra, tactil, tamanos } from '../diseno';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { Ventana } from '../productos/Hoja';
import { Ilustracion } from '../productos/Ilustracion';
import { useSinVolver } from '../productos/useEnvio';
import { nombreDelDia } from '../ventas/textos';
import { completar } from './gastos';
import { PreguntaAnular } from './PreguntaAnular';
import {
  A_QUIEN,
  ANULAR,
  AVISO_DE_LO_PAGADO,
  cantidadDe,
  completada,
  COMPRA,
  CUANTO_PAGASTE,
  GUARDAR,
  laAnoto,
  NECESITA_INTERNET,
  pagadoDe,
  SIN_RESPUESTA_AL_GUARDAR,
  VALE_DESDE_AHORA,
  VER_EL_PRODUCTO,
} from './textos';
import { useAtras } from './useAtras';

export function HojaCompra({
  compra,
  hoy,
  sinInternet,
  abajo,
  alCerrar,
  alListo,
  alCambiada,
  alSoloDueno,
  alVerProducto,
}: {
  compra: Compra;
  hoy: string;
  sinInternet: boolean;
  abajo: number;
  /** `duda`: algo se envió y no se sabe si entró. */
  alCerrar: (duda: boolean) => void;
  /** Se completó o se anuló. */
  alListo: (texto: string) => void;
  /** Ya no es la que se veía: la completaron o la anularon desde otro lado. */
  alCambiada: (mensaje: string) => void;
  alSoloDueno: (mensaje: string) => void;
  alVerProducto: () => void;
}) {
  const [monto, setMonto] = useState('');
  const [proveedor, setProveedor] = useState(compra.proveedor ?? '');
  const [aviso, setAviso] = useState<string | null>(null);
  const [enviando, setEnviando] = useState(false);
  const [preguntando, setPreguntando] = useState(false);
  const ocupado = useRef(false);
  const duda = useRef(false);
  const casillaDeProveedor = useRef<ComponentRef<typeof TextInput>>(null);
  const soloVer = useSoloVer();
  const { height } = useWindowDimensions();
  const { bottom } = useSafeAreaInsets();
  const teclado = useTeclado();
  // En un celular bajo y con el teclado, menos aire: tienen que verse la casilla y el botón.
  const compacta = height < 750 && teclado;

  const falta = compra.pagado == null;
  const apagado = sinInternet || soloVer;
  const cerrar = () => {
    if (!ocupado.current) alCerrar(duda.current);
  };
  useAtras(cerrar);
  // Después de `useAtras`: mientras se envía, este manda.
  useSinVolver(enviando);

  function escribir(cambiar: () => void) {
    if (ocupado.current) return;
    cambiar();
    setAviso(null);
  }

  async function guardar() {
    if (ocupado.current || apagado) return;
    // Antes de avisar: con el teclado abierto, en un celular bajo el aviso tapa la casilla.
    Keyboard.dismiss();
    const pagado = leerSoles(monto);
    if (typeof pagado !== 'number') return setAviso(AVISO_DE_LO_PAGADO[pagado]);
    ocupado.current = true;
    setEnviando(true);
    setAviso(null);
    const aQuien = proveedor.trim();
    const resultado = await completar(compra.id, {
      pagado,
      ...(aQuien ? { proveedor: aQuien } : {}),
    });
    ocupado.current = false;
    setEnviando(false);
    if (resultado.estado === 'cerrada') return;
    if (resultado.estado === 'listo') return alListo(completada(resultado.datos));
    if (resultado.estado === 'sin_conexion') {
      duda.current = true;
      return setAviso(SIN_RESPUESTA_AL_GUARDAR);
    }
    const { codigo, mensaje } = resultado;
    if (codigo === 'solo_dueno') return alSoloDueno(mensaje);
    if (['compra_ya_completada', 'compra_anulada', 'compra_no_existe'].includes(codigo)) {
      return alCambiada(mensaje);
    }
    // Un 503 no dice si entró.
    if (codigo === 'no_disponible') duda.current = true;
    setAviso(mensaje);
  }

  if (preguntando) {
    return (
      <PreguntaAnular
        compra={compra}
        hoy={hoy}
        sinInternet={sinInternet}
        abajo={abajo}
        alNo={(sinSaber) => (sinSaber ? alCerrar(true) : setPreguntando(false))}
        alAnular={alListo}
        alCambiada={alCambiada}
        alSoloDueno={alSoloDueno}
      />
    );
  }

  const sinAnular = enviando || apagado;
  const quien = laAnoto(compra);

  const pie = (
    <>
      {aviso ? <Aviso texto={aviso} /> : null}
      {falta ? (
        <Boton
          texto={GUARDAR}
          ocupado={enviando}
          apagado={apagado}
          alTocar={() => void guardar()}
        />
      ) : (
        <BotonClaro texto={VER_EL_PRODUCTO} alto alTocar={alVerProducto} />
      )}
      <NoSeAnota>
        {sinInternet ? <Text style={estilos.necesita}>{NECESITA_INTERNET}</Text> : null}
      </NoSeAnota>
      <Pressable
        onPress={() => {
          if (ocupado.current) return;
          Keyboard.dismiss();
          setAviso(null);
          setPreguntando(true);
        }}
        disabled={sinAnular}
        accessibilityRole="button"
        accessibilityLabel={ANULAR}
        accessibilityState={{ disabled: sinAnular }}
        style={({ pressed }) => [
          estilos.anular,
          // Como en el dibujo, más pegado al botón y al borde; con barra del sistema, al borde no.
          !compacta && !bottom && estilos.alBorde,
          (pressed || sinAnular) && estilos.apagado,
        ]}
      >
        <Text style={estilos.textoAnular}>{ANULAR}</Text>
      </Pressable>
    </>
  );

  return (
    <Ventana encima compacta={compacta} alCerrar={cerrar} bloqueada={enviando} pie={pie}>
      <View style={estilos.cabeza}>
        <Marco lado={50}>
          <Ilustracion nombre={compra.nombre} lado={38} />
        </Marco>
        <View style={estilos.titulos}>
          <Text style={estilos.titulo} accessibilityRole="header">
            {COMPRA}
          </Text>
          <Text style={estilos.detalle}>
            {`${compra.nombre} · ${cantidadDe(compra).replace(/ /g, '\u00a0')}`}
          </Text>
          <Text style={estilos.detalle}>{nombreDelDia(compra.dia, hoy)}</Text>
          {/* Si falta lo pagado, a quién se le compró va en su casilla. */}
          {!falta && compra.proveedor ? (
            <Text style={estilos.detalle}>{compra.proveedor}</Text>
          ) : null}
          {quien ? <Text style={estilos.detalle}>{quien}</Text> : null}
        </View>
        <BotonRedondo icono="cerrar" etiqueta="Cerrar" alTocar={cerrar} apagado={enviando} />
      </View>
      {falta ? (
        <>
          <Campo
            rotulo={CUANTO_PAGASTE}
            prefijo="S/"
            grande
            keyboardType="decimal-pad"
            returnKeyType="next"
            onSubmitEditing={() => casillaDeProveedor.current?.focus()}
            value={monto}
            editable={!enviando}
            onChangeText={(texto) => escribir(() => setMonto(texto))}
          />
          <Campo
            ref={casillaDeProveedor}
            rotulo={A_QUIEN}
            maxLength={60}
            value={proveedor}
            editable={!enviando}
            onChangeText={(texto) => escribir(() => setProveedor(texto))}
          />
          <Text style={estilos.vale}>{VALE_DESDE_AHORA}</Text>
        </>
      ) : (
        <View style={estilos.pagado}>
          <Text style={estilos.monto}>{pagadoDe(compra)}</Text>
        </View>
      )}
    </Ventana>
  );
}

function useTeclado(): boolean {
  const [abierto, setAbierto] = useState(() => Keyboard.isVisible?.() ?? false);
  useEffect(() => {
    const oyentes = [
      Keyboard.addListener('keyboardDidShow', () => setAbierto(true)),
      Keyboard.addListener('keyboardDidHide', () => setAbierto(false)),
    ];
    return () => oyentes.forEach((oyente) => oyente.remove());
  }, []);
  return abierto;
}

const estilos = StyleSheet.create({
  cabeza: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  titulos: { flex: 1, minWidth: 0 },
  titulo: {
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 26,
    color: color.tinta,
  },
  detalle: { fontFamily: letra.normal, fontSize: 15, lineHeight: 21, color: color.tintaSuave },
  vale: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tinta,
  },
  pagado: { ...estiloTarjeta, backgroundColor: color.blanco, paddingVertical: 14, marginBottom: 8 },
  monto: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: tamanos.total,
    lineHeight: 43,
    color: color.tinta,
  },
  necesita: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    color: color.tintaSuave,
  },
  anular: {
    minHeight: tactil.minimo,
    marginTop: -6,
    alignItems: 'center',
    justifyContent: 'center',
  },
  alBorde: { marginBottom: -14 },
  apagado: { opacity: 0.5 },
  textoAnular: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.rojo },
});
