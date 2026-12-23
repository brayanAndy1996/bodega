import { Image } from 'react-native';

import arroz from '../../../docs/diseno/iconos/arroz.webp';
import baguette from '../../../docs/diseno/iconos/baguette.webp';
import canasta from '../../../docs/diseno/iconos/canasta.webp';
import chocolate from '../../../docs/diseno/iconos/chocolate.webp';
import galleta from '../../../docs/diseno/iconos/galleta.webp';
import gaseosa from '../../../docs/diseno/iconos/gaseosa.webp';
import huevo from '../../../docs/diseno/iconos/huevo.webp';
import jabon from '../../../docs/diseno/iconos/jabon.webp';
import jugo from '../../../docs/diseno/iconos/jugo.webp';
import lata from '../../../docs/diseno/iconos/lata.webp';
import leche from '../../../docs/diseno/iconos/leche.webp';
import lechuga from '../../../docs/diseno/iconos/lechuga.webp';
import limon from '../../../docs/diseno/iconos/limon.webp';
import manzana from '../../../docs/diseno/iconos/manzana.webp';
import monedas from '../../../docs/diseno/iconos/monedas.webp';
import naranja from '../../../docs/diseno/iconos/naranja.webp';
import palta from '../../../docs/diseno/iconos/palta.webp';
import papa from '../../../docs/diseno/iconos/papa.webp';
import papelh from '../../../docs/diseno/iconos/papelh.webp';
import pimiento from '../../../docs/diseno/iconos/pimiento.webp';
import platano from '../../../docs/diseno/iconos/platano.webp';
import queso from '../../../docs/diseno/iconos/queso.webp';
import tomate from '../../../docs/diseno/iconos/tomate.webp';
import zanahoria from '../../../docs/diseno/iconos/zanahoria.webp';
import { dibujoDe } from './dibujo';

const IMAGENES: Record<string, number> = {
  arroz, baguette, canasta, chocolate, galleta, gaseosa, huevo, jabon, jugo, lata, leche,
  lechuga, limon, manzana, naranja, palta, papa, papelh, pimiento, platano, queso, tomate,
  zanahoria,
};

/** El dibujo que le toca a un producto por su nombre; `null`: «Otro monto», sin producto. */
export function Ilustracion({ nombre, lado }: { nombre: string | null; lado: number }) {
  return (
    <Image
      source={nombre === null ? monedas : IMAGENES[dibujoDe(nombre)]}
      resizeMode="contain"
      style={{ width: lado, height: lado }}
    />
  );
}
