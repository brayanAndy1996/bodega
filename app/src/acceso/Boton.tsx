import { LinearGradient } from 'expo-linear-gradient';
import { ActivityIndicator, Pressable, StyleSheet, Text, View } from 'react-native';

import { color, conAlfa, degradado, letra, lineal, radio, tactil, tamanos } from '../diseno';
import { Icono, type NombreDeIcono } from './Iconos';

/** El botón principal del diseño: texto y flecha en un círculo o, con `icono`, centrado. */
export function Boton({
  texto,
  alTocar,
  ocupado = false,
  apagado = false,
  anchoMinimo,
  icono,
  sinFlecha = false,
  conNombre = false,
  menor = false,
}: {
  texto: string;
  alTocar: () => void;
  ocupado?: boolean;
  /** No se puede tocar todavía: falta internet. */
  apagado?: boolean;
  anchoMinimo?: number;
  icono?: NombreDeIcono;
  /** El texto solo, al centro. */
  sinFlecha?: boolean;
  /** Lleva el nombre de una persona: va en un renglón, y el lector de pantalla lo dice entero. */
  conNombre?: boolean;
  /** Un texto largo, con la letra del cuerpo. */
  menor?: boolean;
}) {
  return (
    <Pressable
      onPress={alTocar}
      disabled={ocupado || apagado}
      accessibilityRole="button"
      accessibilityLabel={texto}
      accessibilityState={{ disabled: ocupado || apagado, busy: ocupado }}
      style={({ pressed }) => [
        estilos.boton,
        { minWidth: anchoMinimo },
        (pressed || ocupado) && estilos.apagado,
        apagado && estilos.sinUso,
      ]}
    >
      <LinearGradient
        {...lineal(degradado.boton, 350, tactil.boton)}
        style={[estilos.relleno, (icono || sinFlecha) && estilos.centrado]}
      >
        {icono && ocupado ? (
          <ActivityIndicator color={color.blanco} />
        ) : icono ? (
          <Icono nombre={icono} tamano={21} color={color.blanco} grosor={1.9} />
        ) : null}
        <Text
          style={[estilos.texto, (icono || conNombre || menor) && estilos.textoMenor]}
          numberOfLines={conNombre ? 1 : undefined}
        >
          {texto}
        </Text>
        {icono || sinFlecha ? null : (
          <View style={estilos.circulo}>
            {ocupado ? (
              <ActivityIndicator color={color.verde} />
            ) : (
              <Icono nombre="flecha" tamano={20} color={color.verde} grosor={2.2} />
            )}
          </View>
        )}
      </LinearGradient>
    </Pressable>
  );
}

/** El botón blanco: «Escribir el número». `suave`: verde claro, para ir dentro de una tarjeta. */
export function BotonClaro({
  texto,
  icono,
  alTocar,
  alto = false,
  suave = false,
  ocupado = false,
  apagado = false,
  compacto = false,
  encima = false,
  etiqueta = texto,
}: {
  texto: string;
  icono?: NombreDeIcono;
  alTocar: () => void;
  ocupado?: boolean;
  apagado?: boolean;
  /** Dos a la par dentro de una tarjeta. */
  compacto?: boolean;
  /** Chico, con el dibujo encima del texto: tres a la par. */
  encima?: boolean;
  /** Lo que dice el lector de pantalla, si el texto va recortado. */
  etiqueta?: string;
  /** Del alto del principal, para ir a su lado. */
  alto?: boolean;
  suave?: boolean;
}) {
  return (
    <Pressable
      onPress={alTocar}
      disabled={ocupado || apagado}
      accessibilityRole="button"
      accessibilityLabel={etiqueta}
      accessibilityState={{ disabled: ocupado || apagado, busy: ocupado }}
      style={({ pressed }) => [
        estilos.claro,
        alto && estilos.alto,
        suave && estilos.suave,
        compacto && estilos.compacto,
        encima && estilos.encima,
        (pressed || ocupado) && estilos.apagado,
        apagado && estilos.sinUso,
      ]}
    >
      {ocupado ? (
        <ActivityIndicator color={color.verde} />
      ) : icono ? (
        <Icono nombre={icono} tamano={encima ? 21 : 20} color={color.verde} grosor={1.9} />
      ) : null}
      <Text
        style={[
          estilos.textoEnlace,
          compacto && estilos.textoCompacto,
          encima && estilos.textoEncima,
          // «Imprimiendo…» no entra en un tercio con la letra de siempre.
          encima && ocupado && estilos.textoLargo,
        ]}
        numberOfLines={encima ? 1 : undefined}
        adjustsFontSizeToFit={encima}
      >
        {texto}
      </Text>
    </Pressable>
  );
}

/** El botón blanco que va dentro de un aviso: «Pedir otro código». `rojo`: en uno de algo que salió mal. */
export function BotonDeAviso({
  texto,
  icono,
  rojo = false,
  alTocar,
}: {
  texto: string;
  icono?: NombreDeIcono;
  rojo?: boolean;
  alTocar: () => void;
}) {
  const suColor = rojo ? color.rojo : color.verde;
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={texto}
      style={({ pressed }) => [estilos.deAviso, pressed && estilos.apagado]}
    >
      {icono ? <Icono nombre={icono} tamano={20} color={suColor} grosor={1.9} /> : null}
      <Text style={[estilos.textoEnlace, estilos.textoDeAviso, { color: suColor }]}>{texto}</Text>
    </Pressable>
  );
}

/** «Ya tengo cuenta», «Crear mi bodega». */
export function Enlace({ texto, alTocar }: { texto: string; alTocar: () => void }) {
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="link"
      accessibilityLabel={texto}
      style={({ pressed }) => [estilos.enlace, pressed && estilos.apagado]}
    >
      <Text style={estilos.textoEnlace}>{texto}</Text>
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  boton: {
    minHeight: tactil.boton,
    borderRadius: radio.boton,
    boxShadow: `0px 10px 22px ${conAlfa(degradado.boton.colores[1]!, 0.28)}`,
  },
  apagado: { opacity: 0.7 },
  sinUso: { opacity: 0.5, boxShadow: 'none' },
  claro: {
    minHeight: 52,
    paddingVertical: 8,
    paddingHorizontal: 16,
    borderRadius: radio.boton,
    backgroundColor: color.tarjeta,
    borderWidth: 1,
    borderColor: color.blanco,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 9,
  },
  alto: { minHeight: tactil.boton },
  deAviso: {
    minHeight: tactil.minimo,
    paddingVertical: 4,
    paddingHorizontal: 16,
    borderRadius: tactil.minimo / 2,
    backgroundColor: color.blanco,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 9,
  },
  textoDeAviso: { flexShrink: 1, textAlign: 'center' },
  compacto: { paddingHorizontal: 4, gap: 6 },
  textoCompacto: { flexShrink: 1, textAlign: 'center', fontSize: tamanos.detalle },
  encima: {
    minHeight: 58,
    paddingVertical: 6,
    paddingHorizontal: 2,
    borderRadius: radio.tarjeta,
    flexDirection: 'column',
    gap: 2,
  },
  // Con menos alto de renglón se cortan las letras que bajan.
  textoEncima: { fontSize: 15, lineHeight: 22 },
  textoLargo: { fontSize: tamanos.detalle },
  suave: { backgroundColor: color.verdeSuave, borderColor: color.verdeSuave },
  centrado: { paddingLeft: 16, paddingRight: 16, justifyContent: 'center', gap: 9 },
  textoMenor: { fontSize: tamanos.cuerpo },
  relleno: {
    minHeight: tactil.boton,
    paddingVertical: 8,
    paddingRight: 8,
    paddingLeft: 24,
    borderRadius: radio.boton,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 10,
  },
  texto: { flexShrink: 1, fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.blanco },
  circulo: {
    width: 40,
    height: 40,
    borderRadius: 20,
    backgroundColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
  enlace: { minHeight: tactil.minimo, alignItems: 'center', justifyContent: 'center' },
  textoEnlace: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.verde },
});
