// «¿Cuándo vence?»: tres casillas de números y, debajo, lo entendido o lo que está mal (dibujos 11e
// y 12d). La misma en el formulario y en «Llegó mercadería».
import { type ComponentRef, useEffect, useRef } from 'react';
import { StyleSheet, Text, TextInput, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { estilosDeCampo } from '../acceso/Campo';
import { color, letra, radio, tamanos } from '../diseno';
import { AVISO_DE_FECHA, leerFecha } from './fecha';
import { CASILLAS_DE_FECHA, loEntendido } from './textos';
import { useHoy } from './useAvisos';

type Casillas = { dia: string; mes: string; anio: string };
const CUALES = ['dia', 'mes', 'anio'] as const;

/** A qué casilla va el cursor con cada aviso. */
function laQueFalla(aviso: string): keyof Casillas {
  if (aviso === AVISO_DE_FECHA.dia) return 'dia';
  if (aviso === AVISO_DE_FECHA.formaDelAnio || aviso === AVISO_DE_FECHA.anio) return 'anio';
  return 'mes';
}

export function CampoFecha({
  titulo,
  antes,
  valor,
  alCambiar,
  aviso,
  intento,
  editable,
}: {
  titulo: string;
  /** Lo que hay que saber antes de escribir. */
  antes?: string | null;
  valor: Casillas;
  alCambiar: (cambios: Partial<Casillas>) => void;
  aviso: string | null;
  /** Cuántas veces se tocó el botón con la fecha mal. */
  intento: number;
  editable: boolean;
}) {
  const hoy = useHoy();
  const dia = useRef<ComponentRef<typeof TextInput>>(null);
  const mes = useRef<ComponentRef<typeof TextInput>>(null);
  const anio = useRef<ComponentRef<typeof TextInput>>(null);
  const casillas = { dia, mes, anio };
  // Solo al tocar el botón: al corregir, el aviso se va y la persona elige dónde escribir.
  const atendido = useRef(0);
  useEffect(() => {
    if (!aviso || intento === atendido.current) return;
    atendido.current = intento;
    ({ dia, mes, anio })[laQueFalla(aviso)].current?.focus();
  }, [intento, aviso]);

  const leida = leerFecha(valor.dia, valor.mes, valor.anio);
  const entendida = 'fecha' in leida ? leida.fecha : null;
  return (
    <View style={estilos.grupo}>
      <Text style={estilos.titulo}>{titulo}</Text>
      {antes ? <Text style={estilos.antes}>{antes}</Text> : null}
      <View style={estilos.casillas}>
        {CUALES.map((cual) => (
          <View key={cual} style={[estilos.casilla, cual === 'anio' && estilos.ancha]}>
            <Text style={estilos.rotulo}>{CASILLAS_DE_FECHA[cual]}</Text>
            <TextInput
              ref={casillas[cual]}
              value={valor[cual]}
              onChangeText={(texto) => alCambiar({ [cual]: texto })}
              editable={editable}
              accessibilityLabel={CASILLAS_DE_FECHA[cual]}
              keyboardType="number-pad"
              maxLength={cual === 'anio' ? 4 : 2}
              style={estilos.entrada}
            />
          </View>
        ))}
      </View>
      {aviso ? (
        <Aviso texto={aviso} />
      ) : entendida ? (
        <Text style={estilos.entendido}>{loEntendido(entendida, hoy)}</Text>
      ) : null}
    </View>
  );
}

const estilos = StyleSheet.create({
  grupo: { gap: 6 },
  titulo: estilosDeCampo.rotulo,
  antes: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  casillas: { flexDirection: 'row', gap: 10 },
  casilla: { flex: 1, minWidth: 0, gap: 3 },
  ancha: { flex: 1.3 },
  rotulo: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  entrada: {
    // En la web una casilla no se achica sola.
    width: '100%',
    height: 52,
    padding: 0,
    borderRadius: radio.imagen,
    borderWidth: 1,
    borderColor: color.blanco,
    backgroundColor: color.tarjeta,
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: 18,
    color: color.tinta,
  },
  entendido: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tinta,
  },
});
