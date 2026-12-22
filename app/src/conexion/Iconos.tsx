import Svg, { Path } from 'react-native-svg';

/** Trazos copiados de docs/diseno/fuente/. */
const trazos = {
  escaner:
    'M3 8V5a2 2 0 0 1 2-2h3M16 3h3a2 2 0 0 1 2 2v3M21 16v3a2 2 0 0 1-2 2h-3M8 21H5a2 2 0 0 1-2-2v-3M7 8v8M10 8v8M13.5 8v8M17 8v8',
  flecha: 'M5 12h14M13 6l6 6-6 6',
  bien: 'M4.5 12.5 10 18 20 6.5',
  aviso: 'M12 5v9M12 18.5v.5',
  mal: 'M6 6l12 12M18 6 6 18',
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
