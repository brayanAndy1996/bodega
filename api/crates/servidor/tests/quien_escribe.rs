//! Spec 023, CA-8: `Base::escribir` no mira quién escribe, y sigue pública. Por eso esta prueba exige que en el
//! servidor solo la llame `ventas.rs`: todo lo demás que guarda empieza con `escribir_como`. Corre sin base.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::Path;

/// El código de un archivo sin comentarios ni textos entre comillas, y sin espacios: así da lo mismo cómo esté
/// partida una llamada.
fn sin_adornos(fuente: &str) -> String {
    let mut limpio = String::new();
    let mut letras = fuente.chars().peekable();
    while let Some(letra) = letras.next() {
        match letra {
            '/' if letras.peek() == Some(&'/') => {
                letras.find(|l| *l == '\n');
            }
            '"' => {
                while let Some(dentro) = letras.next() {
                    match dentro {
                        '\\' => {
                            letras.next();
                        }
                        '"' => break,
                        _ => {}
                    }
                }
            }
            // Una comilla suelta, para que '"' no parezca el comienzo de un texto.
            '\'' if letras.peek() == Some(&'"') => {
                letras.next();
            }
            letra if letra.is_whitespace() => {}
            letra => limpio.push(letra),
        }
    }
    limpio
}

/// Cuántas veces se nombra `escribir` como función de otro: `algo.escribir(` o `Base::escribir`, también para
/// pasarla sin llamarla. `self.escribir(` es una función propia, como la que dibuja la hoja de etiquetas.
fn llamadas(fuente: &str) -> usize {
    let codigo = sin_adornos(fuente);
    codigo
        .match_indices("escribir")
        .filter(|(donde, palabra)| {
            let sigue = codigo[donde + palabra.len()..].chars().next();
            let entera = !sigue.is_some_and(|l| l.is_alphanumeric() || l == '_');
            let antes = &codigo[..*donde];
            let de_otro = antes.ends_with('.') && !antes.ends_with("self.");
            // La de `Estado` también es de otro: `self.base.escribir(`.
            entera && (de_otro || antes.ends_with("::"))
        })
        .count()
}

fn quienes_llaman(carpeta: &Path) -> BTreeMap<String, usize> {
    let mut hallados = BTreeMap::new();
    for entrada in std::fs::read_dir(carpeta).unwrap() {
        let ruta = entrada.unwrap().path();
        if ruta.is_dir() {
            hallados.extend(quienes_llaman(&ruta));
        } else if ruta.extension().is_some_and(|e| e == "rs") {
            let van = llamadas(&std::fs::read_to_string(&ruta).unwrap());
            if van > 0 {
                let nombre = ruta.file_name().unwrap().to_str().unwrap().to_owned();
                hallados.insert(nombre, van);
            }
        }
    }
    hallados
}

#[test]
fn ca_08_solo_vender_llama_a_escribir() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let hallados = quienes_llaman(&src);
    let esperado = BTreeMap::from([("ventas.rs".to_owned(), 1)]);
    assert_eq!(
        hallados, esperado,
        "lo que guarda empieza con `escribir_como`: solo vender no mira quién es"
    );
}

/// Pasa hoy: prueba al que busca, no al servidor. Sin ella, uno que no viera nada daría por bueno todo.
#[test]
fn ca_08_una_llamada_escondida_se_ve() {
    for (fuente, van) in [
        ("estado.base.escribir(bodega).await?", 1),
        (
            "estado\n    .base\n    .escribir(\n        bodega,\n    )",
            1,
        ),
        ("self.base.escribir(bodega)", 1),
        ("Base::escribir(&base, bodega)", 1),
        ("let f = datos::Base::escribir;", 1),
        ("let c = '\"'; base.escribir(b); let d = '\"';", 1),
        ("base.escribir_como(quien, Puede::Dueno)", 0),
        ("self.escribir(ops, donde)", 0),
        ("fn escribir(&self) {}", 0),
        ("// base.escribir(bodega)\n", 0),
        ("\"base.escribir(\\\" base.escribir(\"", 0),
    ] {
        assert_eq!(llamadas(fuente), van, "{fuente}");
    }
}
