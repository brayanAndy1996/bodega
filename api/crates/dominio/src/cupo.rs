//! Cuántos nombres se preguntan afuera (spec 018, `valores.md`, «Cuánto se pregunta y se recuerda»).

use std::collections::{HashMap, VecDeque};

/// El tramo que miran los dos topes cortos, en segundos.
const TRAMO: u64 = 60;
/// Preguntas de todo el servidor en un tramo.
const DEL_SERVIDOR: usize = 12;
/// Preguntas de una bodega en un tramo.
const DE_UNA_BODEGA: usize = 5;
/// Cuánto dura la cuenta larga de una bodega, desde su primera pregunta.
const DIA: u64 = 24 * 60 * 60;
/// Preguntas de una bodega en esas 24 horas.
const DE_UNA_BODEGA_EN_EL_DIA: u32 = 200;

/// Las preguntas ya hechas: las de todo el servidor y las de cada bodega.
#[derive(Debug, Default)]
pub struct Cupo {
    del_servidor: VecDeque<u64>,
    bodegas: HashMap<u128, DeBodega>,
}

/// Lo que lleva preguntado una bodega.
#[derive(Debug)]
struct DeBodega {
    recientes: VecDeque<u64>,
    /// La primera de las 24 horas que corren.
    desde: u64,
    en_el_dia: u32,
}

/// Saca las que ya no cuentan en el tramo que termina en `segundo`.
fn olvidar(preguntas: &mut VecDeque<u64>, segundo: u64) {
    while preguntas
        .front()
        .is_some_and(|&hecha| segundo.saturating_sub(hecha) >= TRAMO)
    {
        preguntas.pop_front();
    }
}

/// Si `bodega` puede preguntar en `segundo`, que solo avanza. Al dar `true` ya la cuenta; al dar
/// `false` no cuenta nada.
pub fn tomar(cupo: &mut Cupo, bodega: u128, segundo: u64) -> bool {
    olvidar(&mut cupo.del_servidor, segundo);
    // Quien no preguntó en 24 horas no ocupa memoria.
    cupo.bodegas.retain(|_, suya| {
        segundo.saturating_sub(suya.desde) < DIA
            || suya
                .recientes
                .back()
                .is_some_and(|&ultima| segundo.saturating_sub(ultima) < TRAMO)
    });
    if cupo.del_servidor.len() >= DEL_SERVIDOR {
        return false;
    }
    let suya = cupo.bodegas.entry(bodega).or_insert_with(|| DeBodega {
        recientes: VecDeque::new(),
        desde: segundo,
        en_el_dia: 0,
    });
    olvidar(&mut suya.recientes, segundo);
    if segundo.saturating_sub(suya.desde) >= DIA {
        suya.desde = segundo;
        suya.en_el_dia = 0;
    }
    if suya.recientes.len() >= DE_UNA_BODEGA || suya.en_el_dia >= DE_UNA_BODEGA_EN_EL_DIA {
        return false;
    }
    suya.recientes.push_back(segundo);
    suya.en_el_dia += 1;
    cupo.del_servidor.push_back(segundo);
    true
}
