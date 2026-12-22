import Svg, { Path } from 'react-native-svg';

/** Trazos copiados de docs/diseno/fuente/. */
const trazos = {
  escaner:
    'M3 8V5a2 2 0 0 1 2-2h3M16 3h3a2 2 0 0 1 2 2v3M21 16v3a2 2 0 0 1-2 2h-3M8 21H5a2 2 0 0 1-2-2v-3M7 8v8M10 8v8M13.5 8v8M17 8v8',
  flecha: 'M5 12h14M13 6l6 6-6 6',
  atras: 'M15 5l-7 7 7 7',
  bien: 'M4.5 12.5 10 18 20 6.5',
  adelante: 'M9 5l7 7-7 7',
  ajustes: 'M4 7h9M17 7h3M4 17h3M11 17h9M15 4.5v5M9 14.5v5',
  candado:
    'M6.5 11h11A1.5 1.5 0 0 1 19 12.5v6a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 5 18.5v-6A1.5 1.5 0 0 1 6.5 11ZM8 11V8a4 4 0 0 1 8 0v3M12 14.5v2',
  nube: 'M7 18a4.5 4.5 0 0 1-.6-8.9A6 6 0 0 1 18 10.5 3.8 3.8 0 0 1 17.5 18M12 20v-7M9 15.5l3-3 3 3',
  salida: 'M10 4H6a1.5 1.5 0 0 0-1.5 1.5v13A1.5 1.5 0 0 0 6 20h4M15 8l4 4-4 4M19 12H9.5',
};

export function Icono(props: {
  nombre: keyof typeof trazos;
  tamano: number;
  color: string;
  grosor: number;
}) {
  return (
    <Svg
      width={props.tamano}
      height={props.tamano}
      viewBox="0 0 24 24"
      fill="none"
      stroke={props.color}
      strokeWidth={props.grosor}
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <Path d={trazos[props.nombre]} />
    </Svg>
  );
}
