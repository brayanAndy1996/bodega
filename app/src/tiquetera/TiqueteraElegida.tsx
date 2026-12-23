// 27 «Tiquetera», elegida: el ancho, imprimir siempre, la prueba y quitarla (spec 028; plan.md,
// «Pantallas»; dibujos 27-tiquetera y 27-tiquetera-tras-la-prueba).
import { LinearGradient } from 'expo-linear-gradient';
import { useState } from 'react';
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { estiloTarjeta, Marco } from '../acceso/Tarjeta';
import { color, conAlfa, degradado, letra, lineal, tactil, tamanos } from '../diseno';
import { Pie } from '../ventas/Pie';
import { RecuadroDeFalla } from './AvisoImpresion';
import { guardarTiquetera, type Tiquetera } from './elegida';
import { imprimirPrueba } from './imprimir';
import type { Falla } from './nativo';
import type { Ancho, Letras } from './papel';
import { NO_SE_GUARDO, nombreDeAparato } from './textos';

const SIEMPRE = 'Imprimir siempre al cobrar';
const SI_APAGADO = 'Si está apagado, tocas «Imprimir» cuando el cliente lo pida.';
const LEYENDA =
  'Este papel no es boleta ni factura. Si te toca dar boleta, sigue dándola como hasta ahora.';
const LA_RAYA =
  'Si la raya salió partida en dos, tu papel es angosto. Si no salió nada, revisa que tenga papel; si tiene, puede que esa tiquetera no sirva con la app.';
const LISTO = 'Listo. Así saldrán tus papeles.';

const ANCHOS: { ancho: Ancho; nombre: string; medida: string }[] = [
  { ancho: 32, nombre: 'Angosto', medida: '58 mm' },
  { ancho: 48, nombre: 'Ancho', medida: '80 mm' },
];
const LETRAS: Letras[] = [1, 2, 3];

export function TiqueteraElegida({
  tiquetera,
  bodega,
  alCambiar,
}: {
  tiquetera: Tiquetera;
  bodega: string;
  alCambiar: () => void;
}) {
  const { nombre, ancho, letras, siempre } = tiquetera;
  const [prueba, setPrueba] = useState<'sin_probar' | 'imprimiendo' | 'enviado' | Falla>(
    'sin_probar',
  );
  /** Ya dijo qué número se lee mejor. */
  const [listo, setListo] = useState(false);
  const [noGuardo, setNoGuardo] = useState(false);
  const ocupado = prueba === 'imprimiendo';

  async function guardar(como: Tiquetera | null) {
    const salio = await guardarTiquetera(como);
    setNoGuardo(salio === 'fallo');
    return salio;
  }

  async function probar() {
    setPrueba('imprimiendo');
    setListo(false);
    setPrueba(await imprimirPrueba(bodega));
  }

  async function elegirLetras(n: Letras) {
    setListo((await guardar({ ...tiquetera, letras: n })) === 'listo');
  }

  return (
    <Fondo
      barra={
        <Pie>
          {noGuardo ? <Aviso texto={NO_SE_GUARDO} /> : null}
          <Boton
            texto={ocupado ? 'Imprimiendo…' : 'Imprimir una prueba'}
            icono="impresora"
            ocupado={ocupado}
            alTocar={() => void probar()}
          />
          <Pressable
            onPress={() => void guardar(null)}
            accessibilityRole="button"
            accessibilityLabel="Quitar la tiquetera"
            style={({ pressed }) => [estilos.quitar, pressed && estilos.apretado]}
          >
            <Text style={estilos.textoQuitar}>Quitar la tiquetera</Text>
          </Pressable>
        </Pie>
      }
    >
      <View style={estilos.contenido}>
        <Encabezado titulo="Tiquetera" />

        <View style={estilos.esta}>
          <Marco lado={44} esquina={14}>
            <Icono nombre="impresora" tamano={23} color={color.verde} grosor={1.9} />
          </Marco>
          <View style={estilos.textos} accessible>
            <Text style={estilos.nombre}>{nombreDeAparato(nombre)}</Text>
            <Text style={estilos.detalle}>Tu tiquetera</Text>
          </View>
          <Pressable
            onPress={alCambiar}
            accessibilityRole="button"
            accessibilityLabel="Cambiar"
            style={({ pressed }) => [estilos.cambiar, pressed && estilos.apretado]}
          >
            <Text style={estilos.textoCambiar}>Cambiar</Text>
          </Pressable>
        </View>

        {prueba === 'enviado' ? (
          <LinearGradient {...lineal(degradado.destacado, 350, 300)} style={estilos.mira}>
            <Text style={estilos.pregunta} accessibilityRole="header">
              Mira el papel. ¿Qué número se lee mejor?
            </Text>
            <View style={estilos.fila} accessibilityRole="radiogroup">
              {LETRAS.map((n) => (
                <Pressable
                  key={n}
                  onPress={() => void elegirLetras(n)}
                  accessibilityRole="radio"
                  accessibilityLabel={`${n}`}
                  accessibilityState={{ checked: letras === n }}
                  style={[estilos.opcion, letras === n && estilos.elegida]}
                >
                  <Text style={[estilos.numero, letras === n && estilos.numeroElegido]}>{n}</Text>
                </Pressable>
              ))}
            </View>
            {listo ? (
              <Text style={estilos.listo} accessibilityLiveRegion="polite">
                {LISTO}
              </Text>
            ) : null}
            <Text style={estilos.decir}>
              Tiene que decir: <Text style={estilos.frase}>¿Compró maíz, piña y café?</Text>
            </Text>
            <Text style={estilos.raya}>{LA_RAYA}</Text>
          </LinearGradient>
        ) : null}
        {prueba !== 'sin_probar' && prueba !== 'imprimiendo' && prueba !== 'enviado' ? (
          <RecuadroDeFalla falla={prueba} nombre={nombre} />
        ) : null}

        <Text style={estilos.titulo} accessibilityRole="header">
          ¿Qué ancho tiene el papel?
        </Text>
        <View style={estilos.fila} accessibilityRole="radiogroup">
          {ANCHOS.map((opcion) => (
            <Pressable
              key={opcion.ancho}
              onPress={() => void guardar({ ...tiquetera, ancho: opcion.ancho })}
              accessibilityRole="radio"
              accessibilityLabel={`${opcion.nombre} · ${opcion.medida}`}
              accessibilityState={{ checked: ancho === opcion.ancho }}
              style={[estilos.opcion, ancho === opcion.ancho && estilos.elegida]}
            >
              <Text style={estilos.ancho}>{opcion.nombre}</Text>
              <Text style={estilos.detalle}>{opcion.medida}</Text>
            </Pressable>
          ))}
        </View>

        <Pressable
          onPress={() => void guardar({ ...tiquetera, siempre: !siempre })}
          accessibilityRole="switch"
          accessibilityLabel={SIEMPRE}
          accessibilityHint={SI_APAGADO}
          accessibilityState={{ checked: siempre }}
          style={estilos.siempre}
        >
          <View style={estilos.textos}>
            <Text style={estilos.ancho}>{SIEMPRE}</Text>
            <Text style={estilos.detalle}>{SI_APAGADO}</Text>
          </View>
          <View style={[estilos.llave, siempre && estilos.llaveEncendida]}>
            <View style={[estilos.perilla, siempre && estilos.perillaEncendida]} />
          </View>
        </Pressable>

        <Text style={estilos.leyenda}>{LEYENDA}</Text>
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 14, paddingBottom: 20 },
  esta: {
    ...estiloTarjeta,
    paddingVertical: 12,
    paddingHorizontal: 14,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 14,
  },
  textos: { flex: 1 },
  nombre: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  detalle: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  cambiar: {
    minHeight: tactil.minimo,
    minWidth: tactil.minimo,
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoCambiar: { fontFamily: letra.semi, fontSize: tamanos.detalle, color: color.verde },
  mira: {
    paddingVertical: 16,
    paddingHorizontal: 18,
    borderRadius: 22,
    borderWidth: 1,
    borderColor: color.blanco,
    gap: 12,
  },
  pregunta: { fontFamily: letra.semi, fontSize: 18, lineHeight: 24, color: color.tinta },
  fila: { flexDirection: 'row', gap: 10 },
  opcion: {
    flex: 1,
    minHeight: 64,
    paddingVertical: 8,
    borderRadius: 18,
    borderWidth: 1,
    borderColor: color.blanco,
    backgroundColor: conAlfa(color.blanco, 0.7),
    alignItems: 'center',
    justifyContent: 'center',
  },
  elegida: { borderWidth: 2, borderColor: color.verde, backgroundColor: color.blanco },
  numero: { fontFamily: letra.negrita, fontSize: tamanos.titulo, color: color.tinta },
  numeroElegido: { color: color.verde },
  listo: { fontFamily: letra.semi, fontSize: 15, color: color.verde },
  decir: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
  frase: { fontFamily: letra.semi },
  raya: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  titulo: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  ancho: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  siempre: {
    ...estiloTarjeta,
    minHeight: tactil.minimo,
    paddingVertical: 14,
    paddingHorizontal: 16,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 14,
  },
  llave: {
    width: 52,
    height: 32,
    padding: 3,
    borderRadius: 16,
    backgroundColor: conAlfa(color.tinta, 0.35),
  },
  llaveEncendida: { backgroundColor: color.verde },
  perilla: { width: 26, height: 26, borderRadius: 13, backgroundColor: color.blanco },
  perillaEncendida: { alignSelf: 'flex-end' },
  leyenda: {
    paddingHorizontal: 6,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  quitar: {
    minHeight: tactil.minimo,
    marginBottom: -10,
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoQuitar: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.rojo },
  apretado: { opacity: 0.7 },
});
