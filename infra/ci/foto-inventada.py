"""Escribe en la ruta que se le da un JPEG gris de 600 × 600, para la prueba de fotos del CI.

Se arma byte a byte: así no entra ninguna imagen al repositorio ni hace falta instalar nada.
Uso: python3 infra/ci/foto-inventada.py RUTA
"""

import sys

LADO = 600


def segmento(marca, datos):
    return bytes([0xFF, marca]) + (len(datos) + 2).to_bytes(2, "big") + datos


def jpeg():
    # Tabla de Huffman con un solo código, «0», para el símbolo 0. La clase 0 es DC y la 1, AC.
    def huffman(clase):
        return segmento(0xC4, bytes([clase << 4, 1] + [0] * 15 + [0]))

    medidas = LADO.to_bytes(2, "big")
    bloques = ((LADO + 7) // 8) ** 2
    # Cada bloque gasta 2 bits en cero: el mismo gris que el anterior y nada más. Sobra con unos.
    enteros, resto = divmod(bloques * 2, 8)
    puntos = bytes(enteros) + (bytes([0xFF >> resto]) if resto else b"")
    return b"".join(
        [
            b"\xff\xd8",
            segmento(0xDB, bytes([0] + [1] * 64)),
            segmento(0xC0, b"\x08" + medidas + medidas + b"\x01\x01\x11\x00"),
            huffman(0),
            huffman(1),
            segmento(0xDA, b"\x01\x01\x00\x00\x3f\x00"),
            puntos,
            b"\xff\xd9",
        ]
    )


with open(sys.argv[1], "wb") as salida:
    salida.write(jpeg())
