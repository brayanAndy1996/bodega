// El formulario de Producto nuevo y Editar producto.
import {
  type DatosProducto,
  guardarProducto,
  guardarProductoDueno,
  type Producto,
} from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { randomUUID } from 'expo-crypto';
import { Stack, useIsFocused, useRouter } from 'expo-router';
import { type ComponentRef, useEffect, useRef, useState } from 'react';
import { Pressable, StyleSheet, Text, type TextInput, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Campo } from '../acceso/Campo';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { cerradaPorElServidor, NO_PUDO_CERRAR } from '../acceso/navegacion';
import { esDueno } from '../acceso/rol';
import { usePreferencias } from '../acceso/preferencias';
import { CampoFecha } from '../avisos/CampoFecha';
import { casillasDe, leerFecha } from '../avisos/fecha';
import { CUANDO_VENCE } from '../avisos/textos';
import {
  costoDe,
  escribirCantidad,
  escribirSoles,
  ganancia,
  leerCantidad,
  leerSoles,
  uno,
} from '../calculo';
import { direccionDelServidor } from '../conexion/direccion';
import { color, conAlfa, degradado, letra, lineal, tamanos } from '../diseno';
import { Buscando, DeDonde, NoEncontrado } from '../etiquetas/NombreDeFuera';
import { CajaDeFoto, useFotoDelFormulario } from '../fotos/CajaDeFoto';
import { SU_FOTO_ES_ESTA } from '../fotos/textos';
import { CampoCantidad } from './CampoCantidad';
import { guardarEnCatalogo, verCatalogo } from './catalogo';
import { leerCodigo, sinSeparadores } from './codigo';
import { Destacado, NotaSinInternet } from './Destacado';
import { faltaEnviar, VENTA_POR_ENVIAR } from './Hoja';
import {
  avisosDeAhora,
  leerMinimo,
  MINIMO,
  minimoEnCasilla,
  OTRA_VEZ_EL_MINIMO,
  SIN_MINIMO,
  UNIDAD_DEL_MINIMO,
} from './minimo';
import { Pista } from './Pista';
import { dejar, useRecado } from './recados';
import { precioDe } from './TarjetaProducto';
import {
  AVISO_DE_COSTO,
  AVISO_DE_PRECIO,
  avisoDeCantidad,
  enCasilla,
  escribirCosto,
  resumenDeStock,
} from './textos';
import type { useCatalogo } from './useCatalogo';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { useCosto } from './useCosto';
import { useReintento, useSinVolver } from './useEnvio';
import { useNombre } from './useNombre';
import { MONTADO, Pie } from '../ventas/Pie';
import { enviarConPlazo } from '../ventas/useVentas';

const SIN_RESPUESTA =
  'No hay conexión con el servidor. Toca «Guardar producto» otra vez: no se va a repetir.';

const FORMAS = [
  ['unidad', 'Por unidad'],
  ['kilo', 'Por kilo'],
] as const;

/** Con `original` se edita ese producto; sin él se crea uno. */
export function Formulario({
  original,
  deCatalogo: { catalogo, sesion, sinInternet, noPudoCerrar },
}: {
  original?: Producto;
  deCatalogo: ReturnType<typeof useCatalogo>;
}) {
  const router = useRouter();
  const enfocada = useIsFocused();
  const soloVer = useSoloVer();
  /** A un vendedor no se le pregunta ni se le enseña el costo, y guarda por la ruta de todos. */
  const dueno = sesion !== null && esDueno(sesion);
  const delEscaner = useRecado('nuevo');
  // El mismo en cada reintento: el servidor no lo repite.
  const [id] = useState(() => original?.id ?? randomUUID());
  const [codigo, setCodigo] = useState(original?.codigo ?? delEscaner?.codigo ?? '');
  const [nombre, setNombre] = useState(original?.nombre ?? '');
  const [forma, setForma] = useState<Producto['se_vende_por']>(original?.se_vende_por ?? 'unidad');
  const [precio, setPrecio] = useState(original ? enCasilla(original.precio) : '');
  // `null`: la persona no ha tocado «Te costó», que muestra el de ahora.
  const [costoEscrito, setCostoEscrito] = useState<string | null>(null);
  const [stock, setStock] = useState('');
  const [minimo, setMinimo] = useState(
    minimoEnCasilla(original?.minimo, original?.se_vende_por ?? 'unidad'),
  );
  // El mínimo se vació al cambiar de unidad a kilo, o al revés.
  const [minimoBorrado, setMinimoBorrado] = useState(false);
  const casillaDeMinimo = useRef<ComponentRef<typeof TextInput>>(null);
  const [vence, setVence] = useState(() => casillasDe(original?.vence));
  const [fechaMal, setFechaMal] = useState<{ texto: string | null; intento: number }>({
    texto: null,
    intento: 0,
  });
  const [edicion, setEdicion] = useState(original?.edicion);
  const [aviso, setAviso] = useState(delEscaner?.aviso ?? null);
  const [repetido, setRepetido] = useState<Producto | null>(null);
  const [cambiado, setCambiado] = useState<Producto | null>(null);
  const [enviando, setEnviando] = useState(false);
  const [guardado, setGuardado] = useState(false);
  // Cada vez que cambia, se vuelve arriba, donde está la foto.
  const [verLaFoto, setVerLaFoto] = useState(0);
  const ocupado = useRef(false);
  // El código que se terminó de poner: leído con la cámara, o escrito al salir de su casilla.
  const [confirmado, setConfirmado] = useState(delEscaner?.codigo ?? '');
  // Lo que pasó con el nombre que llegó para ese código: sigue como llegó, la persona lo cambió,
  // o ya no está (lo vació, o ya tenía escrito otro).
  const [puesto, setPuesto] = useState<{
    codigo: string;
    como: 'solo' | 'tocado' | 'quitado';
  } | null>(null);
  const [preferencias] = usePreferencias();

  const foto = useFotoDelFormulario(original);

  useSinVolver(enviando);
  useReintento(sinInternet);

  // Uno nuevo no tiene costo que pedir, salvo que ya se hubiera creado.
  const yaExiste = Boolean(original || edicion);
  const [visto, volverAPedir] = useCosto(
    yaExiste ? id : null,
    sesion?.token,
    undefined,
    costoEscrito !== null,
  );
  // El par que se muestra, si es de la forma elegida.
  const par = typeof visto === 'object' && visto.forma === forma ? visto.par : null;
  const costoVisto = par ? costoDe(uno(forma), par) : null;
  const textoVisto = costoVisto === null ? '' : enCasilla(costoVisto);
  const buscando = dueno && yaExiste && visto === undefined && costoEscrito === null;
  const montoPrecio = leerSoles(precio);
  const montoCosto = costoEscrito === null ? costoVisto : leerSoles(costoEscrito);
  const gana =
    typeof montoPrecio === 'number' && typeof montoCosto === 'number'
      ? ganancia(montoPrecio, montoCosto)
      : null;
  const kilo = forma === 'kilo';
  const actual = catalogo.productos.find((p) => p.id === id);

  const leido = leerCodigo(codigo);
  const aBuscar = leerCodigo(confirmado);
  const vigente = aBuscar !== null && aBuscar === leido;
  const sinNombre = !nombre.trim();
  const buscado = useNombre(
    aBuscar ?? '',
    !yaExiste &&
      sesion !== null &&
      !sinInternet &&
      preferencias?.nombres === true &&
      vigente &&
      !aBuscar.startsWith('2') &&
      sinNombre &&
      !catalogo.productos.some((p) => p.codigo === aBuscar),
  );
  if (puesto && puesto.codigo !== leido) {
    // Cambió el código: lo que llegó solo y nadie tocó se borra.
    if (puesto.como === 'solo') setNombre('');
    setPuesto(null);
  } else if (!puesto && vigente && !yaExiste && buscado.estado === 'llego') {
    // Nunca reemplaza lo escrito.
    if (sinNombre) setNombre(buscado.nombre);
    setPuesto({ codigo: aBuscar, como: sinNombre ? 'solo' : 'quitado' });
  }

  useEffect(() => {
    if (!guardado || !enfocada) return;
    // Si lo pidió «Escanear», se vuelve a la cámara para escanearlo.
    if (delEscaner) return router.back();
    dejar('guardado', { id, aviso: 'Listo. Guardamos tu producto.' });
    // Al editar se vuelve a su detalle; al crear, el detalle reemplaza al formulario.
    if (original) router.dismissTo(`/producto/${id}`);
    else router.replace(`/producto/${id}`);
  }, [guardado, enfocada, id, original, delEscaner, router]);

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
      setConfirmado(leido);
      setRepetido(conEse(leido));
      setAviso(null);
    });
    router.navigate('/escanear');
  }

  function tomarFoto() {
    dejar('alElegirFoto', (elegida) => {
      foto.elegir(elegida);
      corregir();
    });
    router.navigate('/foto');
  }

  async function guardar() {
    if (ocupado.current || !sesion) return;
    setRepetido(null);
    setCambiado(null);
    const monto = leerSoles(precio);
    if (typeof monto !== 'number') return setAviso(AVISO_DE_PRECIO[monto]);
    // El stock se escribe solo al crear.
    const cuantos = yaExiste ? 'vacio' : leerCantidad(stock, forma, 'hay');
    if (typeof cuantos !== 'number' && cuantos !== 'vacio') {
      return setAviso(avisoDeCantidad(cuantos, forma, 'hay'));
    }
    const leidoMinimo = leerMinimo(minimo, forma);
    if ('aviso' in leidoMinimo) {
      casillaDeMinimo.current?.focus();
      return setAviso(leidoMinimo.aviso);
    }
    const fecha = leerFecha(vence.dia, vence.mes, vence.anio);
    if ('aviso' in fecha) {
      setAviso(null);
      return setFechaMal(({ intento }) => ({ texto: fecha.aviso, intento: intento + 1 }));
    }
    let costo: number | undefined;
    if (costoEscrito !== null && costoEscrito !== textoVisto) {
      const leido = leerSoles(costoEscrito);
      if (leido === 'vacio') {
        if (par) return setAviso('Escribe cuánto te costó.');
      } else if (typeof leido !== 'number') return setAviso(AVISO_DE_COSTO[leido]);
      else costo = leido;
    }

    ocupado.current = true;
    setEnviando(true);
    setAviso(null);
    const fallar = (texto: string | null) => {
      ocupado.current = false;
      setEnviando(false);
      setAviso(texto);
    };

    // La venta por enviar se hizo con la forma de antes: entra antes de que cambie.
    if (actual && forma !== actual.se_vende_por && faltaEnviar(id)) {
      await enviarConPlazo();
      if (faltaEnviar(id)) return fallar(VENTA_POR_ENVIAR);
    }

    const escrito = sinSeparadores(codigo);
    const datos: DatosProducto = {
      ...(escrito ? { codigo: escrito } : {}),
      nombre,
      se_vende_por: forma,
      precio: monto,
      ...(edicion ? { edicion } : {}),
      ...(typeof cuantos === 'number' ? { stock: cuantos } : {}),
      // Vacíos no viajan.
      ...(leidoMinimo.minimo === null ? {} : { minimo: leidoMinimo.minimo }),
      ...(fecha.fecha ? { vence: fecha.fecha } : {}),
    };
    const resultado = dueno
      ? await guardarProductoDueno(direccionDelServidor(), sesion.token, id, {
          datos,
          ...(costo === undefined ? {} : { costo, ...(par ? { costo_visto: par } : {}) }),
        })
      : await guardarProducto(direccionDelServidor(), sesion.token, id, datos);

    /** El servidor ya no admite la sesión: se vuelve a «Ingreso». */
    const cerrar = async (mensaje: string) => {
      const cierre = await cerradaPorElServidor(router, sesion.token, mensaje);
      if (cierre !== 'borrada') fallar(cierre === 'fallo' ? NO_PUDO_CERRAR : null);
    };

    if (resultado.estado === 'listo') {
      const producto = 'producto' in resultado.datos ? resultado.datos.producto : resultado.datos;
      await guardarEnCatalogo(sesion.token, producto);
      const envio = await foto.enviar(sesion.token, producto);
      if (envio.estado === 'listo') return setGuardado(true);
      if (envio.estado === 'cerrada') return cerrar(envio.mensaje);
      // El producto ya entró: el próximo toque lo edita, con su código, y manda lo que falta.
      setEdicion(producto.edicion);
      if (!escrito) setCodigo(producto.codigo);
      if (costo !== undefined) {
        setCostoEscrito(null);
        volverAPedir();
      }
      // El aviso habla de la foto que se ve arriba.
      if (envio.aviso === SU_FOTO_ES_ESTA) setVerLaFoto((veces) => veces + 1);
      return fallar(envio.aviso);
    }
    if (resultado.estado === 'sin_conexion') return fallar(SIN_RESPUESTA);
    if (resultado.codigo === 'sesion_cerrada') return cerrar(resultado.mensaje);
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
    // El costo pudo ser lo que cambió.
    volverAPedir();
    fallar(resultado.mensaje);
  }

  /** «Te cuesta…», del producto con el que se chocó, cuando ya llegó. */
  function costoDeAhora(producto: Producto): string {
    if (typeof visto !== 'object' || visto.forma !== producto.se_vende_por || !visto.par) {
      return '';
    }
    const cuesta = escribirCosto(costoDe(uno(visto.forma), visto.par));
    return ` Te cuesta ${cuesta}${visto.forma === 'kilo' ? ' el kilo' : ''}.`;
  }

  /** Cambiar de forma uno contado borra la cuenta: se dice antes de guardar. */
  function notaDeForma() {
    if (!actual?.contado || actual.se_vende_por === forma || actual.stock < 0) return null;
    const cuanto = escribirCantidad(actual.stock, actual.se_vende_por);
    const anotado =
      actual.se_vende_por === 'kilo'
        ? `${cuanto} ${actual.stock === 1000 ? 'anotado' : 'anotados'}`
        : `${cuanto} ${actual.stock === 1 ? 'unidad anotada' : 'unidades anotadas'}`;
    const despues = kilo ? 'cuántos kilos' : 'cuántas unidades';
    return (
      <Destacado style={estilos.nota}>
        <Text style={estilos.textoNota}>
          {`Hay ${anotado}. Al guardar, queda sin contar. Después toca «Contar» y escribe ${despues} hay.`}
        </Text>
      </Destacado>
    );
  }

  const nota = notaDeForma();

  // Fijo abajo: en un celular bajo, el aviso empujaba el botón fuera de la vista.
  const pie = (
    <Pie conFondo={soloVer}>
      {noPudoCerrar ? <Aviso texto={NO_PUDO_CERRAR} /> : null}
      {aviso ? (
        <Aviso texto={aviso}>
          {cambiado ? (
            <Text style={estilos.ahora}>
              {`Ahora está así: ${cambiado.nombre}, por ${cambiado.se_vende_por}, ${precioDe(cambiado)}${original ? '' : `, ${resumenDeStock(cambiado)}`}${avisosDeAhora(cambiado)}.${costoDeAhora(cambiado)}`}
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
      <NoSeAnota />
      <Boton
        texto="Guardar producto"
        alTocar={() => void guardar()}
        ocupado={enviando}
        apagado={sinInternet || soloVer}
      />
    </Pie>
  );

  return (
    <Fondo
      barra={pie}
      // Con la fecha mal se muestra el final, donde están sus casillas y su aviso.
      bajarSi={fechaMal.texto ? fechaMal.intento + 1 : nota !== null}
      alFinal={fechaMal.texto !== null}
      subirSi={verLaFoto}
    >
      <Stack.Screen options={{ gestureEnabled: !enviando }} />
      <View style={[estilos.formulario, soloVer && estilos.bajoElPie]}>
        <Encabezado titulo={original ? 'Editar producto' : 'Producto nuevo'} sinVolver={enviando} />
        {sinInternet && !soloVer ? <NotaSinInternet texto="Necesitas internet para guardar." /> : null}
        <CajaDeFoto nombre={nombre} foto={foto} alTomar={tomarFoto} apagado={enviando} />
        <View style={estilos.conAyuda}>
          <Campo
            rotulo="Código de barras"
            value={codigo}
            onChangeText={(texto) => {
              setCodigo(texto);
              setRepetido(null);
              corregir();
            }}
            onBlur={() => {
              setRepetido(conEse(codigo));
              setConfirmado(codigo);
            }}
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
          <Pista>¿No tiene código? Déjalo vacío y la app crea uno.</Pista>
        </View>
        <View style={estilos.conAyuda}>
          <Campo
            rotulo="Nombre"
            value={nombre}
            onChangeText={(texto) => {
              setNombre(texto);
              if (puesto && puesto.como !== 'quitado') {
                setPuesto({ ...puesto, como: texto.trim() ? 'tocado' : 'quitado' });
              }
              corregir();
            }}
          />
          {puesto && puesto.como !== 'quitado' ? (
            <DeDonde codigo={puesto.codigo} />
          ) : puesto || !vigente || !sinNombre || yaExiste ? null : buscado.estado ===
            'buscando' ? (
            <Buscando />
          ) : buscado.estado === 'no_esta' ? (
            <NoEncontrado />
          ) : null}
        </View>
        <View style={estilos.formas} accessibilityRole="radiogroup">
          {FORMAS.map(([valor, texto]) => {
            const elegida = forma === valor;
            return (
              <Pressable
                key={valor}
                onPress={() => {
                  setForma(valor);
                  corregir();
                  if (!elegida && minimo.trim()) {
                    setMinimo('');
                    setMinimoBorrado(true);
                  }
                  // Lo que costaba era de la otra forma: al editar, la casilla se vacía.
                  if (original && !elegida) setCostoEscrito(null);
                }}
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
        <View style={estilos.conAyuda}>
          <View style={estilos.montos}>
            <View style={estilos.monto}>
              <Campo
                rotulo={kilo ? 'Precio del kilo' : 'Precio de venta'}
                prefijo="S/"
                value={precio}
                onChangeText={(texto) => {
                  setPrecio(texto);
                  corregir();
                }}
                keyboardType="decimal-pad"
              />
            </View>
            {dueno ? (
              <View style={estilos.monto}>
                <Campo
                  rotulo={kilo ? 'Te costó el kilo' : 'Te costó'}
                  prefijo="S/"
                  value={costoEscrito ?? textoVisto}
                  onChangeText={(texto) => {
                    setCostoEscrito(texto);
                    corregir();
                  }}
                  // Hasta que llegue no se escribe encima: así siempre se vio lo que se cambia.
                  editable={!buscando}
                  placeholder={buscando ? 'Buscando…' : undefined}
                  placeholderTextColor={color.tintaSuave}
                  keyboardType="decimal-pad"
                />
              </View>
            ) : null}
          </View>
          {gana ? (
            <Pista tono={gana.tipo === 'pierde' ? color.rojo : color.verde}>
              {gana.tipo === 'igual'
                ? 'No ganas ni pierdes.'
                : `${gana.tipo === 'gana' ? 'Ganas' : 'Pierdes'} ${escribirSoles(gana.monto)} por ${forma}.`}
            </Pista>
          ) : null}
          {visto === 'fallo' ? (
            <Pista>No pudimos ver lo que te costó. Si lo dejas vacío, queda igual.</Pista>
          ) : null}
        </View>
        {nota}
        {original ? null : edicion ? (
          <Pista>Para cambiar cuánto hay, guarda y toca «Corregir».</Pista>
        ) : (
          <CampoCantidad
            rotulo={kilo ? '¿Cuántos kilos tienes ahora?' : '¿Cuántos tienes ahora?'}
            forma={forma}
            para="hay"
            value={stock}
            alCambiar={(texto) => {
              setStock(texto);
              corregir();
            }}
            editable={!enviando}
          >
            <Pista>
              Si no lo sabes, déjalo vacío y cuéntalo después. Si no queda nada, escribe 0.
            </Pista>
          </CampoCantidad>
        )}
        <View style={estilos.conAyuda}>
          <Campo
            ref={casillaDeMinimo}
            rotulo={MINIMO}
            sufijo={UNIDAD_DEL_MINIMO[forma]}
            value={minimo}
            onChangeText={(texto) => {
              setMinimo(texto);
              setMinimoBorrado(false);
              corregir();
            }}
            editable={!enviando}
            keyboardType={kilo ? 'decimal-pad' : 'number-pad'}
          />
          {minimoBorrado ? (
            <Pista tono={color.tinta}>{OTRA_VEZ_EL_MINIMO[forma]}</Pista>
          ) : minimo.trim() ? null : (
            <Pista>{SIN_MINIMO}</Pista>
          )}
        </View>
        <CampoFecha
          titulo={CUANDO_VENCE}
          valor={vence}
          alCambiar={(cambios) => {
            setVence((antes) => ({ ...antes, ...cambios }));
            setFechaMal((mal) => ({ ...mal, texto: null }));
            corregir();
          }}
          aviso={fechaMal.texto}
          intento={fechaMal.intento}
          editable={!enviando}
        />
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  formulario: { gap: 15, paddingBottom: 8 },
  bajoElPie: { paddingBottom: MONTADO + 8 },
  conAyuda: { gap: 8 },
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
  montos: { flexDirection: 'row', gap: 12 },
  monto: { flex: 1, minWidth: 0 },
  nota: { paddingVertical: 12, paddingHorizontal: 16 },
  textoNota: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
  ahora: { fontFamily: letra.media, fontSize: 15, color: color.rojo },
  // Con esto el aviso queda con su aire de abajo, como en el diseño.
  ver: { minHeight: 48, marginBottom: -12, flexDirection: 'row', alignItems: 'center', gap: 8 },
  textoVer: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.verde },
});
