import { Poppins_400Regular } from '@expo-google-fonts/poppins/400Regular';
import { Poppins_500Medium } from '@expo-google-fonts/poppins/500Medium';
import { Poppins_600SemiBold } from '@expo-google-fonts/poppins/600SemiBold';
import { Poppins_700Bold } from '@expo-google-fonts/poppins/700Bold';
import { useFonts } from 'expo-font';
import { StatusBar } from 'expo-status-bar';
import { SafeAreaProvider } from 'react-native-safe-area-context';

import { PantallaConexion } from './src/conexion/PantallaConexion';

export default function App() {
  const [cargada, fallo] = useFonts({
    Poppins_400Regular,
    Poppins_500Medium,
    Poppins_600SemiBold,
    Poppins_700Bold,
  });
  // Si la letra no carga, se sigue con la del celular.
  if (!cargada && !fallo) return null;

  return (
    <SafeAreaProvider>
      <StatusBar style="dark" />
      <PantallaConexion />
    </SafeAreaProvider>
  );
}
