// Buscar entre los productos guardados (spec 004, CA-11; valores.md, «Buscar»).
import { buscar } from './buscar';
import { CAFE, DE_LA_TABLA, FRANCES, GLORIA, PINA, unProducto } from './tests/datos';

const nombres = (texto: string, lista = DE_LA_TABLA) => buscar(lista, texto).map((p) => p.nombre);

const TODOS = [CAFE.nombre, GLORIA.nombre, FRANCES.nombre, PINA.nombre];

it.each(['', '   '])('CA-11 · «%s» da todos, por nombre', (texto) => {
  expect(nombres(texto)).toEqual(TODOS);
});

it.each<[string, string[]]>([
  ['leche', [GLORIA.nombre]],
  ['GLO lec', [GLORIA.nombre]],
  ['400', [GLORIA.nombre]],
  ['1975', [GLORIA.nombre]],
  ['775 1271 021975', [GLORIA.nombre]],
  ['775-1271', [GLORIA.nombre]],
  ['pina', [PINA.nombre]],
  ['036000291452', [PINA.nombre]],
  ['frances', [FRANCES.nombre]],
  ['CAFÉ', [CAFE.nombre]],
  ['197', []],
  ['xyz', []],
  // Todas las palabras, no una de ellas.
  ['leche frances', []],
])('CA-11 · «%s»', (texto, esperado) => {
  expect(nombres(texto)).toEqual(esperado);
});

it('CA-11 · devuelve los mismos productos y no cambia la lista que recibe', () => {
  const lista = [PINA, FRANCES, GLORIA, CAFE];
  const copia = [...lista];
  expect(buscar(lista, '')).toStrictEqual([CAFE, GLORIA, FRANCES, PINA]);
  expect(lista).toStrictEqual(copia);
});

it('CA-11 · ordena sin tildes ni mayúsculas, y a igual nombre por código', () => {
  const lista = [
    unProducto(1, { nombre: 'Zapallo' }),
    unProducto(2, { nombre: 'azúcar rubia', codigo: '96385074' }),
    unProducto(3, { nombre: 'Árbol de canela' }),
    unProducto(4, { nombre: 'Azucar rubia', codigo: '20000004' }),
  ];
  expect(buscar(lista, '').map((p) => p.codigo)).toEqual(
    [lista[2]!, lista[3]!, lista[1]!, lista[0]!].map((p) => p.codigo),
  );
});

describe('CA-11 · con 3 000 productos', () => {
  const MARCAS = ['Gloria', 'Ñandú', 'San José', 'El Ángel', 'Don Víctor'];
  const muchos = Array.from({ length: 3000 }, (_, i) =>
    unProducto(i + 1, { nombre: `Galleta ${MARCAS[i % 5]} número ${i + 1}` }),
  );

  it.each<[string, number]>([
    ['', 3000],
    ['galleta', 3000],
    ['angel', 600],
    ['NANDU galleta', 600],
    ['numero 2999', 1],
    ['no existe', 0],
    [muchos[1500]!.codigo, 1],
  ])('buscar «%s» da %i y toma menos de 50 ms', (texto, cuantos) => {
    // El mejor de siete, y lo menor entre el reloj y el tiempo de procesador: con las otras
    // pruebas corriendo a la vez, una vuelta puede esperar turno. Dentro de Jest todo va más
    // lento que en Node a secas.
    const tiempos = Array.from({ length: 7 }, () => {
      const lista = [...muchos];
      const procesador = process.cpuUsage();
      const antes = performance.now();
      const hallados = buscar(lista, texto);
      const reloj = performance.now() - antes;
      const { user, system } = process.cpuUsage(procesador);
      expect(hallados).toHaveLength(cuantos);
      return Math.min(reloj, (user + system) / 1000);
    });
    expect(Math.min(...tiempos)).toBeLessThan(50);
  });
});
