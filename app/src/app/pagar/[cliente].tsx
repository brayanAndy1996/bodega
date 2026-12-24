// 29 Registrar pago. De la dirección solo se usa a quién: el monto y el medio los pone la persona.
import { useLocalSearchParams, useRouter } from 'expo-router';
import { ActivityIndicator, StyleSheet, View } from 'react-native';

import { Aviso } from '../../acceso/Aviso';
import { Boton } from '../../acceso/Boton';
import { Encabezado } from '../../acceso/Encabezado';
import { Fondo } from '../../acceso/Fondo';
import { NO_PUDO_CERRAR } from '../../acceso/navegacion';
import { SinCliente } from '../../clientes/FormularioCliente';
import { RegistrarPago } from '../../clientes/RegistrarPago';
import { AVISO_DE_PAGO, NO_EXISTE, REGISTRAR_PAGO, VER_MIS_FIADOS } from '../../clientes/textos';
import { useClientes } from '../../clientes/useClientes';
import { color } from '../../diseno';
import { useCatalogo } from '../../productos/useCatalogo';
import { useReintento } from '../../productos/useEnvio';

export default function Pagar() {
  const router = useRouter();
  const { cliente: pedido } = useLocalSearchParams<{ cliente: string }>();
  const { catalogo, noPudoCerrar, reintentar } = useCatalogo();
  const { de, estado, sinInternet } = useClientes();
  useReintento(sinInternet);
  const cliente = de(pedido.toLowerCase());

  if (cliente) {
    return (
      <RegistrarPago
        key={cliente.id}
        cliente={cliente}
        sinInternet={sinInternet}
        noPudoCerrar={noPudoCerrar}
      />
    );
  }

  const { fallo } = catalogo;
  return (
    <Fondo>
      <View style={estilos.contenido}>
        <Encabezado titulo={REGISTRAR_PAGO} />
        {noPudoCerrar ? <Aviso texto={NO_PUDO_CERRAR} /> : null}
        {estado === 'lista' ? (
          <SinCliente
            texto={NO_EXISTE}
            boton={VER_MIS_FIADOS}
            alTocar={() => router.dismissTo('/fiados')}
          />
        ) : estado === 'cargando' ? (
          <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
        ) : (
          <>
            <Aviso
              texto={fallo?.estado === 'rechazado' ? fallo.mensaje : AVISO_DE_PAGO.sinInternet}
            />
            <Boton texto="Probar de nuevo" alTocar={reintentar} ocupado={catalogo.bajando} />
          </>
        )}
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({ contenido: { flexGrow: 1, gap: 14, paddingBottom: 20 } });
