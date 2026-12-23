// 04b Por kilo o monto: cuánto pesa o cuántos soles quiere (spec 008, RF-021 y RF-022).
import type { Producto } from '@mi-bodega/cliente';
import { useState } from 'react';
import { Keyboard, Pressable, StyleSheet, Text, View } from 'react-native';

import {
  ATAJOS_DE_PESO,
  atajosDe,
  centimos,
  conAtajo,
  enPalabras,
  escribirCantidad,
  escribirSoles,
  gramos,
  leerPeso,
  leerSoles,
  lineaPorMonto,
  lineaPorPeso,
  textoDeStock,
  type Gramos,
} from '../calculo';
import { color, conAlfa, letra } from '../diseno';
import { enCasilla, sinCortar } from '../productos/textos';
import {
  Atajo,
  avisoDeMonto,
  CampoMonto,
  Cifra,
  estilosDeAtajos,
  HojaDeVenta,
  Resultado,
  useCompacta,
} from './HojaDeVenta';
import type { Cuanto, Linea } from './lineas';
import { AVISO_DE_TOPE } from './textos';
import { guardarPesada } from './ventas';

type Lado = Cuanto['modo'];
type Unidad = 'gramos' | 'kilos';

const POR_UNIDAD = 'Ahora se vende por unidad. Cierra y agrégalo otra vez.';

const LADOS = [
  ['peso', 'Por peso'],
  ['monto', 'Por monto'],
] as const;

/** Cómo lee el lector de pantalla las fracciones. */
const EN_VOZ: Record<string, string> = {
  '¼ kilo': 'un cuarto de kilo',
  '½ kilo': 'medio kilo',
  '¾ kilo': 'tres cuartos de kilo',
};

/** «100 g», «¼ kilo», «2 kilos». */
function nombreDeAtajo(peso: number): string {
  if (peso < 250) return `${peso}\u00a0g`;
  if (peso < 1000) return `${{ 250: '¼', 500: '½', 750: '¾' }[peso]} kilo`;
  return `${peso / 1000} ${peso === 1000 ? 'kilo' : 'kilos'}`;
}

/** Los kilos como van en la casilla; con 0, vacía. */
const enKilos = (peso: Gramos) =>
  peso === 0 ? '' : escribirCantidad(peso, 'kilo').replace(' kg', '');

/** Cómo abre: vacía y por monto, o con el dato de la línea que se cambia. */
function inicio(linea: Linea | undefined) {
  const vacio = { lado: 'monto' as Lado, peso: '', monto: '', elegido: null as Unidad | null };
  if (linea?.modo === 'monto') return { ...vacio, monto: enCasilla(linea.monto) };
  if (linea?.modo !== 'peso') return vacio;
  const peso = enKilos(linea.gramos);
  // «25» se preguntaría: ya se contestó que son kilos.
  const elegido = typeof leerPeso(peso) === 'object' ? ('kilos' as const) : null;
  return { ...vacio, lado: 'peso' as Lado, peso, elegido };
}

export function HojaPorKilo({
  clave,
  producto,
  cambia,
  alCerrar,
  alAgregar,
}: {
  clave: string;
  /** El del catálogo de ahora. */
  producto: Producto;
  /** La línea que se cambia, como estaba al abrir. */
  cambia?: Linea;
  alCerrar: () => void;
  alAgregar: () => void;
}) {
  const [{ lado, peso, monto, elegido, aviso }, setEstado] = useState(() => ({
    ...inicio(cambia),
    aviso: null as string | null,
  }));
  const cambiar = (cambios: Partial<ReturnType<typeof inicio>>) =>
    setEstado((antes) => ({ ...antes, ...cambios, aviso: null }));
  const avisar = (texto: string) => setEstado((antes) => ({ ...antes, aviso: texto }));
  const compacta = useCompacta();
  // Otro celular pudo cambiarlo con la hoja abierta. Una línea que se cambia sigue como estaba.
  const yaNoVa = !cambia && producto.se_vende_por === 'unidad';

  // Al cambiar una línea vale el precio que tenía.
  const precio = centimos(
    cambia && cambia.modo !== 'otro' ? cambia.precio : producto.precio,
  );

  const leido = leerPeso(peso);
  const dudoso = typeof leido === 'object' ? leido : null;
  const pesa =
    typeof leido === 'number' ? leido : dudoso && elegido ? dudoso[elegido] : null;
  const importeDe = (cuanto: Gramos) => {
    const sale = lineaPorPeso(cuanto, precio);
    return escribirSoles(sale === 'cero' || sale === 'alto' ? centimos(0) : sale);
  };

  const soles = leerSoles(monto);
  const salen = typeof soles === 'number' ? lineaPorMonto(soles, precio) : null;

  /** Lo que se va a guardar, o por qué no se puede. */
  function pedido(): Cuanto | string {
    if (lado === 'monto') {
      if (typeof soles !== 'number') return avisoDeMonto(soles, 'Escribe cuántos soles quiere.');
      return { modo: 'monto', monto: soles };
    }
    if (dudoso && !elegido) {
      // Con el teclado abierto, en un celular bajo el aviso taparía esos dos botones.
      Keyboard.dismiss();
      return 'Toca si son gramos o kilos.';
    }
    if (pesa !== null) return { modo: 'peso', gramos: pesa };
    if (leido === 'forma') return 'Escribe los kilos con números. Medio kilo es 0.5';
    if (leido === 'alto') return 'Lo más que puedes vender de una vez es 999.999 kilos.';
    return 'Escribe cuánto pesa.';
  }

  function guardar() {
    const cuanto = pedido();
    if (typeof cuanto === 'string') return avisar(cuanto);
    const resultado = guardarPesada(clave, producto, cuanto);
    if (resultado === 'listo') return alAgregar();
    // La pantalla muestra la pregunta o el bloqueo en su lugar.
    if (resultado === 'olvidada' || resultado === 'sin_permiso') return alCerrar();
    if (resultado === 'por_unidad') return avisar(POR_UNIDAD);
    avisar(AVISO_DE_TOPE[resultado]);
  }

  const puestos = pesa === null ? [] : atajosDe(pesa);

  return (
    <HojaDeVenta
      dibujo={producto.nombre}
      titulo={producto.nombre}
      detalle={sinCortar(
        `${escribirSoles(precio)}${yaNoVa ? '' : ' el kilo'} · ${textoDeStock(producto).texto.toLowerCase()}`,
      )}
      boton={cambia ? 'Guardar cambio' : 'Agregar a la venta'}
      aviso={yaNoVa ? POR_UNIDAD : aviso}
      alTocar={guardar}
      alCerrar={alCerrar}
    >
      <View style={[estilos.lados, compacta && estilos.ladosCompactos]}>
        {LADOS.map(([valor, texto]) => (
          <Pressable
            key={valor}
            onPress={() => cambiar({ lado: valor })}
            accessibilityRole="button"
            accessibilityLabel={texto}
            accessibilityState={{ selected: lado === valor }}
            hitSlop={{ top: 2, bottom: 2 }}
            style={[estilos.lado, lado === valor && estilos.puesto]}
          >
            <Text style={[estilos.textoLado, lado === valor && estilos.textoPuesto]}>{texto}</Text>
          </Pressable>
        ))}
      </View>

      {lado === 'monto' ? (
        <CampoMonto
          key="monto"
          pregunta="¿Cuántos soles quiere?"
          valor={monto}
          alCambiar={(texto) => cambiar({ monto: texto })}
          resultado={
            typeof salen === 'number' && !yaNoVa
              ? `Pesa ${sinCortar(escribirCantidad(salen, 'kilo'))}`
              : null
          }
        />
      ) : (
        <>
          <Cifra
            key="peso"
            pregunta="¿Cuánto pesa?"
            vacia="0"
            sufijo={dudoso ? undefined : 'kilos'}
            valor={peso}
            alCambiar={(texto) => cambiar({ peso: texto, elegido: null })}
          >
            {dudoso ? (
              <>
                <Text
                  style={[estilos.pregunta, compacta && estilos.preguntaCompacta]}
                  accessibilityLiveRegion="polite"
                >
                  {`¿${peso.trim()} gramos o ${peso.trim()} kilos?`}
                </Text>
                <View style={compacta ? estilos.aLaPar : estilos.opciones}>
                  {(['gramos', 'kilos'] as const).map((unidad) => (
                    <Atajo
                      key={unidad}
                      suave
                      lado={compacta}
                      texto={`${peso.trim()} ${unidad} · ${importeDe(dudoso[unidad])}`}
                      elegido={elegido === unidad}
                      alTocar={() => {
                        // Ya terminó de escribir: que se vea lo que sale.
                        Keyboard.dismiss();
                        cambiar({ elegido: unidad });
                      }}
                    />
                  ))}
                </View>
              </>
            ) : null}
            {pesa === null || yaNoVa ? null : (
              <Resultado texto={`${enPalabras(pesa)} · ${importeDe(pesa)}`} />
            )}
          </Cifra>
          <View style={estilosDeAtajos.filas}>
            {ATAJOS_DE_PESO.map((fila, i) => (
              <View key={i} style={estilosDeAtajos.fila}>
                {fila.map((atajo) => {
                  const nombre = nombreDeAtajo(atajo);
                  return (
                    <Atajo
                      key={atajo}
                      texto={nombre}
                      etiqueta={EN_VOZ[nombre] ?? nombre.replace('\u00a0', ' ')}
                      elegido={puestos.includes(atajo)}
                      alTocar={() =>
                        cambiar({
                          peso: enKilos(conAtajo(pesa ?? gramos(0), atajo)),
                          elegido: null,
                        })
                      }
                    />
                  );
                })}
              </View>
            ))}
          </View>
        </>
      )}
    </HojaDeVenta>
  );
}

const estilos = StyleSheet.create({
  lados: {
    flexDirection: 'row',
    gap: 4,
    padding: 4,
    borderRadius: 26,
    backgroundColor: conAlfa(color.blanco, 0.6),
  },
  ladosCompactos: { padding: 2 },
  lado: {
    flex: 1,
    minHeight: 44,
    borderRadius: 22,
    alignItems: 'center',
    justifyContent: 'center',
  },
  puesto: {
    backgroundColor: color.blanco,
    boxShadow: `0px 4px 12px ${conAlfa(color.tinta, 0.12)}`,
  },
  textoLado: { fontFamily: letra.semi, fontSize: 15, color: color.tinta },
  textoPuesto: { color: color.verde },
  pregunta: {
    paddingVertical: 4,
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: 17,
    color: color.tinta,
  },
  preguntaCompacta: { paddingVertical: 0, lineHeight: 22 },
  opciones: { alignSelf: 'stretch', gap: 8 },
  aLaPar: { alignSelf: 'stretch', flexDirection: 'row', gap: 8 },
});
