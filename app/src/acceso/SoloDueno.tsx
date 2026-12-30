// Lo que ve un vendedor si abre por un enlace una pantalla del dueño (spec 023): no se pide nada.
import { View } from 'react-native';

import { Aviso } from './Aviso';
import { Encabezado } from './Encabezado';
import { Fondo } from './Fondo';
import { SOLO_EL_DUENO } from './rol';

export function SoloDueno({ titulo, largo = false }: { titulo: string; largo?: boolean }) {
  return (
    <Fondo>
      <View style={{ gap: 14 }}>
        <Encabezado titulo={titulo} largo={largo} />
        <Aviso texto={SOLO_EL_DUENO} />
      </View>
    </Fondo>
  );
}
