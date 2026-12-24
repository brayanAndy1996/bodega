// CA-17 (spec 013): el modelo que dice el propio celular, como en la tabla de contrato/valores.md,
// «El modelo». Que viaje al registrarse y al ingresar lo prueba `modelo-pantallas.test.tsx`.
import { conPlataforma } from './tests/plataforma';
import { elModelo } from './tests/celulares';

afterEach(() => jest.restoreAllMocks());

const conEste = (Brand?: unknown, Model?: unknown) => {
  conPlataforma({ Brand, Model });
  return elModelo().modeloDelCelular();
};

describe('CA-17 · el modelo', () => {
  it.each([
    ['samsung', 'SM-A145M', 'Samsung SM-A145M'],
    ['Redmi', '23053RN02A', 'Redmi 23053RN02A'],
    ['motorola', 'moto g54', 'Motorola moto g54'],
    ['OPPO', 'OPPO A17', 'OPPO A17'],
    ['Infinix', '', 'Infinix'],
  ])('%s y «%s» dan «%s»', (marca, modelo, esperado) => {
    expect(conEste(marca, modelo)).toBe(esperado);
  });

  it('la marca se omite aunque el modelo la escriba con otras mayúsculas', () => {
    expect(conEste('oppo', 'OPPO A17')).toBe('OPPO A17');
  });

  it('sin modelo, la marca; sin marca, el modelo', () => {
    expect(conEste('Infinix')).toBe('Infinix');
    expect(conEste(undefined, 'moto g54')).toBe('moto g54');
  });

  it('si el celular no lo sabe, como en la versión web, no hay nada que enviar', () => {
    expect(conEste()).toBeUndefined();
    expect(conEste('', '')).toBeUndefined();
  });

  it('sin `Platform.constants` tampoco falla', () => {
    conPlataforma(undefined);
    expect(elModelo().modeloDelCelular()).toBeUndefined();
  });
});
