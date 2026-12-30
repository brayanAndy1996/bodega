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
  ojo: 'M2.5 12s3.5-6.5 9.5-6.5 9.5 6.5 9.5 6.5-3.5 6.5-9.5 6.5S2.5 12 2.5 12ZM12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z',
  nube: 'M7 18a4.5 4.5 0 0 1-.6-8.9A6 6 0 0 1 18 10.5 3.8 3.8 0 0 1 17.5 18M12 20v-7M9 15.5l3-3 3 3',
  celular:
    'M8 3h8a1.5 1.5 0 0 1 1.5 1.5v15A1.5 1.5 0 0 1 16 21H8a1.5 1.5 0 0 1-1.5-1.5v-15A1.5 1.5 0 0 1 8 3ZM11 18h2',
  gente:
    'M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7ZM2.5 20a6.5 6.5 0 0 1 13 0M16 4.3a3.5 3.5 0 0 1 0 6.4M18 14.2a6.5 6.5 0 0 1 3.5 5.8',
  grafico: 'M4 20h16M7 16v-4M12 16V6M17 16V9',
  salida: 'M10 4H6a1.5 1.5 0 0 0-1.5 1.5v13A1.5 1.5 0 0 0 6 20h4M15 8l4 4-4 4M19 12H9.5',
  productos: 'M3.5 7.5 12 3l8.5 4.5v9L12 21l-8.5-4.5v-9ZM3.5 7.5 12 12l8.5-4.5M12 12v9',
  mas: 'M12 5v14M5 12h14',
  menos: 'M5 12h14',
  tacho:
    'M4.5 7h15M9.5 7V4.5h5V7M6.5 7l.8 12a1.5 1.5 0 0 0 1.5 1.5h6.4a1.5 1.5 0 0 0 1.5-1.5l.8-12M10 11v5.5M14 11v5.5',
  inicio: 'M4 11l8-7 8 7v8a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 19v-8ZM9.5 20.5V14h5v6.5',
  cerrar: 'M6 6l12 12M18 6 6 18',
  camion:
    'M2.5 6h11v10.5h-11zM13.5 10h4l3.5 3.5v3h-7.5M7 19.2a1.7 1.7 0 1 0 0-3.4 1.7 1.7 0 0 0 0 3.4ZM17 19.2a1.7 1.7 0 1 0 0-3.4 1.7 1.7 0 0 0 0 3.4Z',
  campana: 'M6 16V11a6 6 0 1 1 12 0v5l1.5 2h-15L6 16ZM10 21h4',
  lupa: 'M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14ZM20.5 20.5 16 16',
  etiqueta: 'M3 12V4a1 1 0 0 1 1-1h8l9 9-9 9-9-9ZM7.5 7.5h.01',
  lapiz: 'M4 20h4L19.5 8.5l-4-4L4 16v4ZM13 7l4 4',
  luz: 'M13 3 5 14h6l-1 7 8-11h-6l1-7Z',
  camara:
    'M4 8h3l1.6-2.5h6.8L17 8h3a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1ZM12 16.5a3.3 3.3 0 1 0 0-6.6 3.3 3.3 0 0 0 0 6.6Z',
  sinInternet:
    'M4 13a11 11 0 0 1 4-2.6M20 13a11 11 0 0 0-7-3M7.5 16.5a6.5 6.5 0 0 1 9 0M12 20h.01M4 4l16 16',
  impresora:
    'M7 9V3.5h10V9M7 17.5H5A1.5 1.5 0 0 1 3.5 16v-5.5A1.5 1.5 0 0 1 5 9h14a1.5 1.5 0 0 1 1.5 1.5V16a1.5 1.5 0 0 1-1.5 1.5h-2M7 14h10v7H7zM17 11.7h.01',
  fecha: 'M5.5 5.5h13A1.5 1.5 0 0 1 20 7v11.5a1.5 1.5 0 0 1-1.5 1.5h-13A1.5 1.5 0 0 1 4 18.5V7a1.5 1.5 0 0 1 1.5-1.5ZM4 10h16M8.5 3v4.5M15.5 3v4.5',
  galeria:
    'M5 4h14a1.5 1.5 0 0 1 1.5 1.5v13A1.5 1.5 0 0 1 19 20H5a1.5 1.5 0 0 1-1.5-1.5v-13A1.5 1.5 0 0 1 5 4ZM3.5 16.5l4.5-4.5 4 4 3-3 5.5 5.5M15.5 9h.01',
  compartir: 'M12 15V3.5M8 7l4-4 4 4M5 12v7a1.5 1.5 0 0 0 1.5 1.5h11A1.5 1.5 0 0 0 19 19v-7',
  chat: 'M4 20l1.3-4A8 8 0 1 1 8.2 19L4 20Z',
  cuaderno:
    'M6 3h12a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H6a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2ZM8.5 3v18M12 8h3.5M12 12h3.5',
  carrito:
    'M3 4h2.2l2.3 11.2a1.5 1.5 0 0 0 1.5 1.2h8.4a1.5 1.5 0 0 0 1.5-1.2L20.5 8H6M9.5 20.2h.01M17 20.2h.01',
};

export type NombreDeIcono = keyof typeof trazos;

export function Icono(props: {
  nombre: NombreDeIcono;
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
