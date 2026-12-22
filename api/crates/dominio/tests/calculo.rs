#![allow(clippy::unwrap_used, clippy::expect_used)]

use dominio::{Costo, Dinero, Gramos, por_monto, por_peso, redondeo_efectivo};

fn peso(gramos: i64, precio_kilo: i64) -> Dinero {
    por_peso(Gramos::nuevo(gramos), Dinero::centimos(precio_kilo)).unwrap()
}

#[test]
fn co_02_redondeo_en_efectivo() {
    let exacto = peso(677, 350);
    assert_eq!(exacto, Dinero::centimos(237));
    assert_eq!(redondeo_efectivo(exacto), Dinero::centimos(230));
}

#[test]
fn co_03_cada_pesada_se_redondea_sola() {
    let linea = peso(150, 350);
    assert_eq!(linea, Dinero::centimos(53));
    let exacto = Dinero::centimos(linea.en_centimos() * 2);
    assert_eq!(exacto, Dinero::centimos(106));
    assert_eq!(redondeo_efectivo(exacto), Dinero::centimos(100));
}

#[test]
fn co_04_por_monto() {
    let gramos = por_monto(Dinero::centimos(500), Dinero::centimos(2200)).unwrap();
    assert_eq!(gramos, Gramos::nuevo(227));
    assert_eq!(3000 - gramos.valor(), 2773);
}

#[test]
fn la_mitad_sube_y_por_monto_da_al_menos_un_gramo() {
    assert_eq!(peso(1, 500), Dinero::centimos(1));
    assert_eq!(peso(1, 499), Dinero::centimos(0));
    let gramos = por_monto(Dinero::centimos(1), Dinero::centimos(5000));
    assert_eq!(gramos, Some(Gramos::nuevo(1)));
}

#[test]
fn los_datos_imposibles_no_dan_resultado_ni_desbordan() {
    let maximo = i64::MAX;
    assert_eq!(por_peso(Gramos::nuevo(-1), Dinero::centimos(1)), None);
    assert_eq!(
        por_peso(Gramos::nuevo(maximo), Dinero::centimos(maximo)),
        None
    );
    assert_eq!(peso(maximo, 1000), Dinero::centimos(maximo));
    assert_eq!(por_monto(Dinero::centimos(1), Dinero::centimos(0)), None);
    assert_eq!(
        por_monto(Dinero::centimos(maximo), Dinero::centimos(1)),
        None
    );
    assert_eq!(
        redondeo_efectivo(Dinero::centimos(i64::MIN)),
        Dinero::centimos(i64::MIN)
    );
}

#[test]
fn un_costo_conserva_sus_centimos_y_se_ordena_por_su_valor() {
    let menor = Costo::centimos(380);
    let mayor = Costo::centimos(420);
    assert_eq!(menor.en_centimos(), 380);
    assert_eq!(menor, Costo::centimos(380));
    assert_ne!(menor, mayor);
    assert!(menor < mayor);
    assert_eq!(menor.max(mayor), mayor);
}
