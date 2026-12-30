// 28 Corregir cliente.
import { useLocalSearchParams, useRouter } from 'expo-router';
import { useState } from 'react';
import { ActivityIndicator, View } from 'react-native';

import { Aviso } from '../../acceso/Aviso';
import { Encabezado } from '../../acceso/Encabezado';
import { Fondo } from '../../acceso/Fondo';
import { esDueno } from '../../acceso/rol';
import { SoloDueno } from '../../acceso/SoloDueno';
import { FormularioCliente, SinCliente } from '../../clientes/FormularioCliente';
import { CORREGIR_CLIENTE, NO_EXISTE, VER_MIS_FIADOS } from '../../clientes/textos';
import { useClientes } from '../../clientes/useClientes';
import { useCatalogo } from '../../productos/useCatalogo';
import { color } from '../../diseno';

export default function Corregir() {
  const router = useRouter();
  const { id } = useLocalSearchParams<{ id: string }>();
  const deCatalogo = useCatalogo();
  const { de, estado } = useClientes();
  const cliente = de(id.toLowerCase());
  // El formulario se queda con el de la primera vez: una bajada no pisa lo que se escribe, y
  // guardar sobre alguien que cambió mientras tanto se avisa.
  const [original, setOriginal] = useState(cliente);
  if (!original && cliente) setOriginal(cliente);

  // Por un enlace, a un vendedor: ni el formulario ni los datos del cliente.
  if (deCatalogo.sesion && !esDueno(deCatalogo.sesion)) {
    return <SoloDueno titulo={CORREGIR_CLIENTE} />;
  }

  if (original) return <FormularioCliente original={original} deCatalogo={deCatalogo} />;

  const { fallo } = deCatalogo.catalogo;
  return (
    <Fondo>
      <View>
        <Encabezado titulo={CORREGIR_CLIENTE} />
        {estado === 'lista' ? (
          <SinCliente
            texto={NO_EXISTE}
            boton={VER_MIS_FIADOS}
            alTocar={() => router.dismissTo('/fiados')}
          />
        ) : estado === 'sin_lista' && fallo?.estado === 'rechazado' ? (
          <Aviso texto={fallo.mensaje} />
        ) : (
          <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
        )}
      </View>
    </Fondo>
  );
}
