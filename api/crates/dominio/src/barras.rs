//! Las barras EAN-13 y EAN-8 de una etiqueta (RF-018; spec 018, `valores.md`, «Medidas»).

use crate::productos::Codigo;

/// Cada cifra a la izquierda, con paridad impar. Las otras dos tablas salen de esta.
const IZQUIERDA: [u8; 10] = [
    0b000_1101, 0b001_1001, 0b001_0011, 0b011_1101, 0b010_0011, 0b011_0001, 0b010_1111, 0b011_1011,
    0b011_0111, 0b000_1011,
];

/// Qué cifras de la izquierda van con paridad par (`1`), según la primera de las 13. La primera
/// de las seis es el bit más alto.
const PARIDADES: [u8; 10] = [
    0b00_0000, 0b00_1011, 0b00_1101, 0b00_1110, 0b01_0011, 0b01_1001, 0b01_1100, 0b01_0101,
    0b01_0110, 0b01_1010,
];

const BORDE: &str = "101";
const CENTRO: &str = "01010";

/// Las tres formas de dibujar una cifra.
#[derive(Clone, Copy)]
enum Forma {
    /// Izquierda, paridad impar.
    Impar,
    /// Izquierda, paridad par: la de la derecha al revés.
    Par,
    /// Derecha: la impar con los colores cambiados.
    Derecha,
}

fn cifra(salida: &mut String, valor: u8, forma: Forma) {
    let impar = IZQUIERDA[usize::from(valor)];
    for modulo in 0..7 {
        let negro = match forma {
            Forma::Impar => impar >> (6 - modulo) & 1 == 1,
            Forma::Par => impar >> modulo & 1 == 0,
            Forma::Derecha => impar >> (6 - modulo) & 1 == 0,
        };
        salida.push(if negro { '1' } else { '0' });
    }
}

/// Un carácter por módulo: `1` es negro y `0`, blanco. 95 módulos si el código es de 13 cifras y 67 si
/// es de 8, sin los blancos de los lados.
pub fn barras(codigo: &Codigo) -> String {
    // Un `Codigo` son 8 o 13 cifras ASCII.
    let cifras: Vec<u8> = codigo.cifras().bytes().map(|b| b - b'0').collect();
    let (paridad, resto) = match cifras.split_first() {
        Some((&primera, resto)) if cifras.len() == 13 => (PARIDADES[usize::from(primera)], resto),
        _ => (0, cifras.as_slice()),
    };
    let (izquierda, derecha) = resto.split_at(resto.len() / 2);
    let mut salida = String::from(BORDE);
    for (lugar, &valor) in izquierda.iter().enumerate() {
        // La paridad solo cambia en las de 13 cifras, que llevan seis a cada lado.
        let par = paridad != 0 && paridad >> (5 - lugar) & 1 == 1;
        cifra(
            &mut salida,
            valor,
            if par { Forma::Par } else { Forma::Impar },
        );
    }
    salida.push_str(CENTRO);
    for &valor in derecha {
        cifra(&mut salida, valor, Forma::Derecha);
    }
    salida.push_str(BORDE);
    salida
}
