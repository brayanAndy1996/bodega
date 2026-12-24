// 28 Cliente nuevo. De la dirección no se toma nada: lo que viene de «Cobrar» llega por recados.
import { FormularioCliente } from '../../clientes/FormularioCliente';
import { useRecado } from '../../productos/recados';
import { useCatalogo } from '../../productos/useCatalogo';

export default function ClienteNuevo() {
  const deCatalogo = useCatalogo();
  const nombreEscrito = useRecado('nombreEscrito');
  return <FormularioCliente nombreEscrito={nombreEscrito} deCatalogo={deCatalogo} />;
}
