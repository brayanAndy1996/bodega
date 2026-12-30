// Lo que el servidor simulado de `apoyo.ts` sabe de vendedores (spec 023, contrato/valores.md: «Dar un
// código», «La lista», «Quitar» y «Errores nuevos»), y las tres personas de las imágenes. No es una prueba
// y no importa nada de la app.
//
// Se ponen como los clientes: `servidor.vendedores = [MARIA, …]`. Con alguno puesto, el servidor es el de la
// 023: al entrar dice el `rol`. Quien entra con el celular de un vendedor es un vendedor, y a su token las
// rutas de `/v1/dueno/` le dan 403. `servidor.pinDelDueno` es el que piden «Agregar» y «Dar un código».
import type { ListaVendedores, Vendedor, VendedorConCodigo } from '@mi-bodega/cliente';

import type { Respuesta } from './apoyo';

/** valores.md, «Errores nuevos», y lo que la app dice a un vendedor al cerrarle la sesión. */
export const MENSAJE_VENDEDOR = {
  nombreDeVendedorInvalido:
    'Escribe el nombre del vendedor con letras o números, 40 como máximo.',
  vendedorNoExiste: 'Ese vendedor no está en tu bodega.',
  vendedorYaGuardado: 'Ese vendedor ya se había guardado. Míralo en tu lista.',
  planSinVendedores: 'Tu plan Básico no incluye vendedores.',
  topeDeVendedores: 'Ya tienes 10 vendedores con acceso. Quítaselo a uno que ya no trabaje.',
  numeroDeOtraCuenta:
    'Ese número ya tiene cuenta en Mi Bodega. Usa otro, o que su otra bodega le quite primero el acceso.',
  retirado: 'El dueño de la bodega te quitó el acceso.',
  bajoAlBasico:
    'La bodega cambió de plan y sus vendedores ya no pueden entrar. Habla con el dueño.',
};

/** Las 10:40 a. m. del 28 de diciembre de 2026 en Lima: la hora de las imágenes. */
export const EL_28 = Date.parse('2026-12-28T15:40:00Z');
const UN_DIA_MS = 24 * 60 * 60 * 1000;

export const idDeVendedor = (n: number) =>
  `00000000-0000-4000-8e00-${String(n).padStart(12, '0')}`;

export const MARIA: Vendedor = {
  id: idDeVendedor(2),
  nombre: 'María',
  celular: '900000002',
  estado: 'con_acceso',
  codigo_vence: null,
  usado: EL_28,
};
export const MAXIMILIANO: Vendedor = {
  id: idDeVendedor(3),
  nombre: 'Maximiliano',
  celular: '900000003',
  estado: 'por_entrar',
  codigo_vence: EL_28 + UN_DIA_MS,
  usado: null,
};
export const ROSA: Vendedor = {
  id: idDeVendedor(4),
  nombre: 'Rosa',
  celular: '900000004',
  estado: 'sin_acceso',
  codigo_vence: null,
  usado: Date.parse('2026-12-20T21:00:00Z'),
};

/** Los que da el servidor, en orden. El primero, el de las imágenes. */
export const CODIGOS_DE_VENDEDOR = ['123456789012', '222233334444', '555566667777'];

/** Con acceso, por entrar y sin acceso: los de docs/diseno 48. */
export const LOS_VENDEDORES = [MARIA, MAXIMILIANO, ROSA];

export const tieneAcceso = ({ estado }: Vendedor) =>
  estado === 'con_acceso' || estado === 'por_entrar';

type Mundo = {
  lista: () => Vendedor[];
  poner: (vendedores: Vendedor[]) => void;
  tope: () => number;
  pin: () => string;
  pinErrado: () => Respuesta;
  /** Números con cuenta en otra bodega. */
  ajenos: Set<string>;
  soloVer: () => boolean;
  enSoloVer: () => Respuesta;
  crearCodigo: (celular: string, codigo: string) => void;
};

const mal = (status: number, codigo: string, mensaje: string): Respuesta => ({
  status,
  cuerpo: { codigo, mensaje },
});
const juntas = (celular: string) => celular.replace(/[ -]/g, '');

export function libroDeVendedores(mundo: Mundo) {
  let dados = 0;
  const buscar = (id: string) => mundo.lista().find((v) => v.id === id);
  const cambiar = (vendedor: Vendedor) =>
    mundo.poner([...mundo.lista().filter((v) => v.id !== vendedor.id), vendedor]);

  /** Con acceso primero, por nombre. */
  function ver(): ListaVendedores {
    const con = mundo.lista().filter(tieneAcceso).sort((a, b) => a.nombre.localeCompare(b.nombre));
    return {
      vendedores: [...con, ...mundo.lista().filter((v) => !tieneAcceso(v))],
      tope: mundo.tope(),
    };
  }

  function conCodigo(vendedor: Vendedor): Respuesta {
    const codigo = CODIGOS_DE_VENDEDOR[dados % CODIGOS_DE_VENDEDOR.length]!;
    dados += 1;
    const vence = Date.now() + UN_DIA_MS;
    // Quien ya tenía PIN sigue como estaba; quien no, espera a que lo cree.
    const tenia = vendedor.estado === 'con_acceso' || vendedor.usado != null;
    const quedo: Vendedor = {
      ...vendedor,
      estado: tenia ? 'con_acceso' : 'por_entrar',
      codigo_vence: vence,
    };
    cambiar(quedo);
    mundo.crearCodigo(vendedor.celular, codigo);
    return { status: 201, cuerpo: { vendedor: quedo, codigo, vence } satisfies VendedorConCodigo };
  }

  /** Lo que impide que alguien sin acceso lo tenga; `null`: puede. */
  function noPuede(celular: string): Respuesta | null {
    if (mundo.tope() === 0) return mal(409, 'plan_sin_vendedores', MENSAJE_VENDEDOR.planSinVendedores);
    if (mundo.lista().filter(tieneAcceso).length >= mundo.tope()) {
      return mal(409, 'tope_de_vendedores', MENSAJE_VENDEDOR.topeDeVendedores);
    }
    if (mundo.ajenos.has(celular)) {
      return mal(409, 'numero_de_otra_cuenta', MENSAJE_VENDEDOR.numeroDeOtraCuenta);
    }
    return mundo.soloVer() ? mundo.enSoloVer() : null;
  }

  return {
    ver: (): Respuesta => ({ status: 200, cuerpo: ver() }),
    agregar(id: string, { nombre = '', celular = '', pin }: Record<string, string>): Respuesta {
      const limpio = nombre.trim().replace(/\s+/g, ' ');
      const numero = juntas(celular);
      if (!/[\p{L}\p{N}]/u.test(limpio) || [...limpio].length > 40) {
        return mal(422, 'nombre_de_vendedor_invalido', MENSAJE_VENDEDOR.nombreDeVendedorInvalido);
      }
      if (!/^9[0-9]{8}$/.test(numero)) {
        return mal(422, 'celular_invalido', 'Escribe un celular de 9 números que empiece en 9.');
      }
      if (pin !== mundo.pin()) return mundo.pinErrado();
      const actual = buscar(id);
      if (actual) {
        return actual.nombre === limpio && actual.celular === numero && tieneAcceso(actual)
          ? conCodigo(actual)
          : mal(409, 'vendedor_ya_guardado', MENSAJE_VENDEDOR.vendedorYaGuardado);
      }
      return (
        noPuede(numero) ??
        conCodigo({ id, nombre: limpio, celular: numero, estado: 'por_entrar', codigo_vence: null, usado: null })
      );
    },
    darCodigo(id: string, { pin }: Record<string, string>): Respuesta {
      if (pin !== mundo.pin()) return mundo.pinErrado();
      const actual = buscar(id);
      if (!actual) return mal(404, 'vendedor_no_existe', MENSAJE_VENDEDOR.vendedorNoExiste);
      return (tieneAcceso(actual) ? null : noPuede(actual.celular)) ?? conCodigo(actual);
    },
    quitar(id: string): Respuesta {
      const actual = buscar(id);
      if (!actual) return mal(404, 'vendedor_no_existe', MENSAJE_VENDEDOR.vendedorNoExiste);
      const quedo: Vendedor = { ...actual, estado: 'sin_acceso', codigo_vence: null };
      cambiar(quedo);
      return { status: 200, cuerpo: quedo };
    },
    /** El que entra con ese celular, si es un vendedor con acceso. */
    de: (celular: string) =>
      mundo.lista().find((v) => v.celular === juntas(celular) && tieneAcceso(v)),
    /** Creó su PIN con el código. */
    entro(celular: string) {
      const suyo = mundo.lista().find((v) => v.celular === juntas(celular));
      if (suyo) cambiar({ ...suyo, estado: 'con_acceso', codigo_vence: null, usado: Date.now() });
    },
  };
}
