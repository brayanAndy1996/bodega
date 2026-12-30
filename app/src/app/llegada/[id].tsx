// 12c Llegó mercadería, como hoja sobre el detalle.
import { anotarLlegada, type Producto, recibirMercaderia } from '@mi-bodega/cliente';
import { useLocalSearchParams } from 'expo-router';
import { useState } from 'react';
import { StyleSheet, View } from 'react-native';

import { Campo } from '../../acceso/Campo';
import { esDueno } from '../../acceso/rol';
import { CampoFecha } from '../../avisos/CampoFecha';
import { leerFecha } from '../../avisos/fecha';
import { alRecibir, CUANDO_VENCE_LO_QUE_LLEGO } from '../../avisos/textos';
import {
  centimos,
  costoDe,
  escribirCantidad,
  escribirSoles,
  ganancia,
  leerCantidad,
  leerSoles,
  uno,
} from '../../calculo';
import { direccionDelServidor } from '../../conexion/direccion';
import { color, radio } from '../../diseno';
import { CampoCantidad } from '../../productos/CampoCantidad';
import { Hoja, useHoja } from '../../productos/Hoja';
import { Pista } from '../../productos/Pista';
import { SinProducto } from '../../productos/SinProducto';
import {
  AVISO_DE_COSTO,
  AVISO_DE_PRECIO,
  avisoDeCantidad,
  enCasilla,
  escribirCosto,
  resumenDeStock,
} from '../../productos/textos';
import { useCatalogo } from '../../productos/useCatalogo';
import { useCosto } from '../../productos/useCosto';

export default function Llegada() {
  const { id } = useLocalSearchParams<{ id: string }>();
  const deCatalogo = useCatalogo();
  const producto = deCatalogo.catalogo.productos.find((p) => p.id === id);
  return producto ? (
    <HojaDeLlegada key={producto.id} producto={producto} deCatalogo={deCatalogo} />
  ) : (
    <SinProducto titulo="Llegó mercadería" deCatalogo={deCatalogo} />
  );
}

function HojaDeLlegada({
  producto,
  deCatalogo,
}: {
  producto: Producto;
  deCatalogo: ReturnType<typeof useCatalogo>;
}) {
  const hoja = useHoja(
    'llegada',
    producto.id,
    () => ({
      forma: producto.se_vende_por,
      cantidad: '',
      pagado: '',
      proveedor: '',
      dia: '',
      mes: '',
      anio: '',
      precio: enCasilla(producto.precio),
      // El precio viaja solo si se cambia el que se mostró.
      precioAntes: producto.precio,
    }),
    deCatalogo,
  );
  const { borrador: b, escribir, enviando } = hoja;
  /** A un vendedor no se le pregunta cuánto se pagó ni a quién. */
  const dueno = deCatalogo.sesion !== null && esDueno(deCatalogo.sesion);
  const [costo] = useCosto(producto.id, deCatalogo.sesion?.token, producto.version);
  const cantidad = leerCantidad(b.cantidad, b.forma, 'llega');
  const kilo = b.forma === 'kilo';
  const [fechaMal, setFechaMal] = useState<{ texto: string | null; intento: number }>({
    texto: null,
    intento: 0,
  });

  /** Lo que cuesta cada uno con lo escrito, o lo que queda si no se escribe lo pagado. */
  function nota(): { texto: string; pierde?: boolean } | null {
    const cada = kilo ? 'cada kilo' : 'cada uno';
    const pagado = leerSoles(b.pagado);
    if (pagado === 'vacio') {
      const par = costo && costo !== 'fallo' && costo.forma === b.forma ? costo.par : null;
      if (par) {
        const antes = escribirCosto(costoDe(uno(b.forma), par));
        return {
          texto: `Si no escribes cuánto pagaste, queda lo que te costaba: ${antes} ${cada}.`,
        };
      }
      return costo === undefined
        ? null
        : { texto: 'Escribe cuánto pagaste para saber cuánto ganas.' };
    }
    if (typeof pagado !== 'number' || typeof cantidad !== 'number') return null;
    const deUno = costoDe(uno(b.forma), { pagado, cantidad });
    const te = `${kilo ? 'Cada kilo' : 'Cada uno'} te costó ${escribirCosto(deUno)}`;
    const precio = leerSoles(b.precio);
    if (typeof precio !== 'number') return { texto: `${te}.` };
    const { tipo, monto } = ganancia(precio, deUno);
    if (tipo === 'igual') return { texto: `${te}. No ganas ni pierdes.` };
    if (tipo === 'gana') return { texto: `${te} y ganas ${escribirSoles(monto)}.` };
    return {
      texto: `${te} y lo vendes a ${escribirSoles(precio)}: pierdes ${escribirSoles(monto)}.`,
      pierde: true,
    };
  }

  function sumar() {
    if (typeof cantidad !== 'number') {
      return hoja.avisar(avisoDeCantidad(cantidad, b.forma, 'llega'));
    }
    const precio = leerSoles(b.precio);
    if (typeof precio !== 'number') return hoja.avisar(AVISO_DE_PRECIO[precio]);
    const pagado = dueno ? leerSoles(b.pagado) : 'vacio';
    if (typeof pagado !== 'number' && pagado !== 'vacio') {
      return hoja.avisar(AVISO_DE_COSTO[pagado]);
    }
    const proveedor = b.proveedor.trim();
    const fecha = leerFecha(b.dia, b.mes, b.anio);
    if ('aviso' in fecha) {
      hoja.avisar(null);
      return setFechaMal(({ intento }) => ({ texto: fecha.aviso, intento: intento + 1 }));
    }
    const { fecha: vence } = fecha;

    const llegada = {
      producto_id: producto.id,
      se_vende_por: b.forma,
      cantidad,
      ...(precio === centimos(b.precioAntes) ? {} : { precio }),
      ...(vence ? { vence } : {}),
    };
    void hoja.enviar(
      async (token) => {
        if (!dueno) return anotarLlegada(direccionDelServidor(), token, b.id, llegada);
        const resultado = await recibirMercaderia(direccionDelServidor(), token, b.id, {
          llegada,
          ...(pagado === 'vacio' ? {} : { pagado }),
          ...(proveedor ? { proveedor } : {}),
        });
        return resultado.estado === 'listo'
          ? { ...resultado, datos: resultado.datos.producto }
          : resultado;
      },
      // Solo choca por la forma: el precio de antes era de la otra.
      (_, ahora, mensaje) => ({
        forma: ahora.se_vende_por,
        cantidad: '',
        precio: enCasilla(ahora.precio),
        precioAntes: ahora.precio,
        aviso: mensaje,
      }),
    );
  }

  const costaba = nota();
  return (
    <Hoja
      hoja={hoja}
      producto={producto}
      titulo="Llegó mercadería"
      detalle={`${producto.nombre} · ${resumenDeStock(producto)}`}
      boton={
        typeof cantidad === 'number'
          ? `Sumar ${escribirCantidad(cantidad, b.forma)} al stock`
          : 'Sumar al stock'
      }
      alTocar={sumar}
      bajarSi={fechaMal.texto ? fechaMal.intento : 0}
    >
      <View style={estilos.casillas}>
        <CampoCantidad
          rotulo="¿Cuánto llegó?"
          forma={b.forma}
          para="llega"
          grande
          value={b.cantidad}
          alCambiar={(texto) => escribir({ cantidad: texto })}
          editable={!enviando}
        >
          {producto.contado ? null : (
            <Pista>Nadie lo ha contado. Si ya tenías algunos, corrígelo después.</Pista>
          )}
        </CampoCantidad>
        {dueno ? (
          <>
            <Campo
              rotulo="¿Cuánto pagaste por todo? (opcional)"
              prefijo="S/"
              grande
              value={b.pagado}
              onChangeText={(texto) => escribir({ pagado: texto })}
              editable={!enviando}
              keyboardType="decimal-pad"
            />
            {costaba ? (
              <View style={[estilos.nota, costaba.pierde && estilos.perdida]}>
                <Pista tono={costaba.pierde ? color.rojo : color.tinta}>{costaba.texto}</Pista>
              </View>
            ) : null}
            <Campo
              rotulo="¿A quién le compraste? (opcional)"
              value={b.proveedor}
              onChangeText={(texto) => escribir({ proveedor: texto })}
              editable={!enviando}
            />
          </>
        ) : null}
        <CampoFecha
          titulo={CUANDO_VENCE_LO_QUE_LLEGO}
          antes={alRecibir(producto)}
          valor={{ dia: b.dia, mes: b.mes, anio: b.anio }}
          alCambiar={(cambios) => {
            escribir(cambios);
            setFechaMal((mal) => ({ ...mal, texto: null }));
          }}
          aviso={fechaMal.texto}
          intento={fechaMal.intento}
          editable={!enviando}
        />
        <Campo
          rotulo={kilo ? 'Precio del kilo' : 'Precio de venta'}
          prefijo="S/"
          grande
          value={b.precio}
          onChangeText={(texto) => escribir({ precio: texto })}
          editable={!enviando}
          keyboardType="decimal-pad"
        />
      </View>
    </Hoja>
  );
}

const estilos = StyleSheet.create({
  casillas: { gap: 13 },
  nota: {
    paddingVertical: 12,
    paddingHorizontal: 16,
    borderRadius: radio.imagen,
    backgroundColor: color.verdeSuave,
  },
  perdida: { backgroundColor: color.rojoSuave },
});
