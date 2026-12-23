// 23 Corregir el stock y, si nadie lo ha contado, Contar: una hoja sobre el detalle.
import { corregirStock, type MotivoCorreccion, type Producto } from '@mi-bodega/cliente';
import { useLocalSearchParams } from 'expo-router';
import { Keyboard, Pressable, StyleSheet, Text, View } from 'react-native';

import { estiloTarjeta } from '../../acceso/Tarjeta';
import { escribirCantidad, leerCantidad, uno } from '../../calculo';
import { direccionDelServidor } from '../../conexion/direccion';
import { color, conAlfa, letra, tactil, tamanos } from '../../diseno';
import { CampoCantidad } from '../../productos/CampoCantidad';
import { Hoja, useHoja } from '../../productos/Hoja';
import { Pista } from '../../productos/Pista';
import { SinProducto } from '../../productos/SinProducto';
import { avisoDeCantidad, resumenDeStock } from '../../productos/textos';
import { useCatalogo } from '../../productos/useCatalogo';

const MOTIVOS: [MotivoCorreccion, string][] = [
  ['conteo', 'Conté y no coincidía'],
  ['se_malogro', 'Se malogró o se venció'],
  ['se_perdio', 'Se perdió o se lo llevaron'],
  ['uso_propio', 'Lo usamos en casa'],
  ['mal_anotado', 'Me equivoqué al anotar'],
];

export default function Corregir() {
  const { id } = useLocalSearchParams<{ id: string }>();
  const deCatalogo = useCatalogo();
  const producto = deCatalogo.catalogo.productos.find((p) => p.id === id);
  return producto ? (
    <HojaDeCorregir key={producto.id} producto={producto} deCatalogo={deCatalogo} />
  ) : (
    <SinProducto titulo="Corregir el stock" deCatalogo={deCatalogo} />
  );
}

function HojaDeCorregir({
  producto,
  deCatalogo,
}: {
  producto: Producto;
  deCatalogo: ReturnType<typeof useCatalogo>;
}) {
  // Lo que se muestra se fija al abrir: la cuenta no cambia mientras se escribe.
  const hoja = useHoja(
    'correccion',
    producto.id,
    () => ({
      forma: producto.se_vende_por,
      habia: producto.stock,
      contado: producto.contado,
      /** La hoja se llama «Contar» aunque otro celular lo cuente mientras tanto. */
      contar: !producto.contado,
      cantidad: '',
      motivo: null as MotivoCorreccion | null,
    }),
    deCatalogo,
  );
  const { borrador: b, escribir, enviando } = hoja;
  const hay = leerCantidad(b.cantidad, b.forma, 'hay');
  const diferencia = b.contado && typeof hay === 'number' ? hay - b.habia : null;
  /** «46», «2.5 kg» y, si el stock está en negativo, «-2». */
  const escribirStock = (stock: number) =>
    `${stock < 0 ? '-' : ''}${escribirCantidad(Math.abs(stock), b.forma)}`;

  function dice() {
    if (b.habia < 0 || !b.contado) {
      return resumenDeStock({ stock: b.habia, contado: b.contado, se_vende_por: b.forma });
    }
    return `la app dice ${escribirStock(b.habia)}`;
  }

  function guardar() {
    if (typeof hay !== 'number') return hoja.avisar(avisoDeCantidad(hay, b.forma, 'hay'));
    if (b.contado && !b.motivo) {
      // Con el teclado abierto, en un celular bajo el aviso taparía las opciones.
      Keyboard.dismiss();
      return hoja.avisar('Elige por qué cambió.');
    }
    void hoja.enviar(
      (token) =>
        corregirStock(direccionDelServidor(), token, b.id, {
          producto_id: producto.id,
          se_vende_por: b.forma,
          habia: b.habia,
          hay,
          ...(b.contado && b.motivo ? { motivo: b.motivo } : {}),
        }),
      (codigo, ahora, mensaje) => {
        const lo = { habia: ahora.stock, contado: ahora.contado };
        if (codigo === 'forma_cambiada') {
          return { ...lo, forma: ahora.se_vende_por, cantidad: '', aviso: mensaje };
        }
        // Sigue sin contar porque alguien vendió: ningún número.
        if (!b.contado && !ahora.contado) return { ...lo, aviso: mensaje, fijo: true };
        const antes = b.contado
          ? `La app decía ${escribirStock(b.habia)} y ahora dice`
          : 'Ahora la app dice';
        return { ...lo, aviso: `${mensaje}\n${antes} ${escribirStock(ahora.stock)}.`, fijo: true };
      },
    );
  }

  return (
    <Hoja
      hoja={hoja}
      producto={producto}
      titulo={b.contar ? 'Contar' : 'Corregir el stock'}
      // Ya guardado, lo que se mostraba al abrir dejó de valer.
      detalle={`${producto.nombre} · ${hoja.yaGuardado ? resumenDeStock(producto) : dice()}`}
      boton={
        typeof hay === 'number' ? `Guardar: hay ${escribirCantidad(hay, b.forma)}` : 'Guardar'
      }
      apagado={diferencia === 0}
      alTocar={guardar}
    >
      <CampoCantidad
        rotulo={b.contar ? '¿Cuánto hay?' : '¿Cuánto hay de verdad?'}
        forma={b.forma}
        para="hay"
        grande
        value={b.cantidad}
        alCambiar={(texto) => escribir({ cantidad: texto })}
        editable={!enviando}
      >
        {diferencia === null ? null : (
          <Pista tono={color.tinta}>{fraseDe(diferencia, b.forma)}</Pista>
        )}
      </CampoCantidad>
      {b.contado ? (
        <View style={estilos.porque} accessibilityRole="radiogroup">
          <Text style={estilos.pregunta}>¿Por qué?</Text>
          <View style={estilos.motivos}>
            {MOTIVOS.map(([motivo, texto], i) => {
              const elegido = b.motivo === motivo;
              return (
                <Pressable
                  key={motivo}
                  onPress={() => escribir({ motivo })}
                  disabled={enviando}
                  accessibilityRole="radio"
                  accessibilityLabel={texto}
                  accessibilityState={{ checked: elegido, disabled: enviando }}
                  style={[estilos.motivo, i > 0 && estilos.raya]}
                >
                  <View style={[estilos.punto, elegido && estilos.puntoElegido]} />
                  <Text style={[estilos.texto, elegido && estilos.textoElegido]}>{texto}</Text>
                </Pressable>
              );
            })}
          </View>
        </View>
      ) : null}
    </Hoja>
  );
}

function fraseDe(diferencia: number, forma: Producto['se_vende_por']): string {
  if (diferencia === 0) return 'Es lo mismo que dice la app. No hay nada que corregir.';
  const cuanto = Math.abs(diferencia);
  const verbo = cuanto === uno(forma) ? 'Es' : 'Son';
  const lado = diferencia < 0 ? 'menos' : 'más';
  return `${verbo} ${escribirCantidad(cuanto, forma)} ${lado} de lo que dice la app.`;
}

const estilos = StyleSheet.create({
  porque: { gap: 6 },
  pregunta: { fontFamily: letra.media, fontSize: tamanos.detalle, color: color.tinta },
  motivos: { ...estiloTarjeta, paddingVertical: 4, paddingHorizontal: 14 },
  motivo: { minHeight: tactil.minimo, flexDirection: 'row', alignItems: 'center', gap: 12 },
  raya: { borderTopWidth: 1, borderTopColor: conAlfa(color.tinta, 0.08) },
  punto: {
    width: 22,
    height: 22,
    borderRadius: 11,
    borderWidth: 2,
    borderColor: conAlfa(color.tinta, 0.45),
    backgroundColor: color.blanco,
  },
  puntoElegido: { borderWidth: 7, borderColor: color.verde },
  texto: { flex: 1, fontFamily: letra.normal, fontSize: 15, color: color.tinta },
  textoElegido: { fontFamily: letra.semi },
});
