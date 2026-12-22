// 11b Editar producto.
import { useLocalSearchParams } from 'expo-router';
import { useState } from 'react';

import { Formulario } from '../../productos/Formulario';
import { SinProducto } from '../../productos/SinProducto';
import { useCatalogo } from '../../productos/useCatalogo';

export default function Editar() {
  const { id } = useLocalSearchParams<{ id: string }>();
  const deCatalogo = useCatalogo();
  const producto = deCatalogo.catalogo.productos.find((p) => p.id === id);
  // El formulario se queda con el de la primera vez: una bajada no pisa lo que se escribe, y
  // guardar sobre un producto que cambió mientras tanto se avisa.
  const [original, setOriginal] = useState(producto);
  if (!original && producto) setOriginal(producto);

  return original ? (
    <Formulario original={original} deCatalogo={deCatalogo} />
  ) : (
    <SinProducto titulo="Editar producto" deCatalogo={deCatalogo} />
  );
}
