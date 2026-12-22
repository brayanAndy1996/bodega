// 11b Producto nuevo.
import { Formulario } from '../../productos/Formulario';
import { useCatalogo } from '../../productos/useCatalogo';

export default function ProductoNuevo() {
  return <Formulario deCatalogo={useCatalogo()} />;
}
