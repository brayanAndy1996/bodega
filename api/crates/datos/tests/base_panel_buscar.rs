//! Spec 020: el filtro de la lista está en SQL y el estado en `dominio`. Aquí se comparan, con todas
//! las fechas alrededor de hoy, y con una cuenta aparte hecha en días (CA-9 y CA-10).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};

use comun::resumen::{dia_de_numero, escrito};
use comun::{A, B, CELULAR_A, Prueba, preparar};
use datos::{BODEGAS_POR_PAGINA, Busqueda, Filtro, Pagina, Suscrita};
use dominio::celulares::Plan;
use dominio::suscripcion::{Plazo, Situacion};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// Una bodega sembrada: en qué orden se registró, y el último día cubierto por la prueba y por lo
/// pagado, en días de aquí a hoy.
#[derive(Clone, Copy, Debug)]
struct Sembrada {
    puesto: i64,
    prueba: i64,
    pago: Option<i64>,
}

impl Sembrada {
    fn ultimo(self) -> i64 {
        self.pago.map_or(self.prueba, |pago| pago.max(self.prueba))
    }
}

/// Una por cada par de fechas, de 9 días antes de hoy a 9 días después. Se registran con 7 millonésimas
/// de segundo entre una y otra: quien ordene o siga por milisegundos repite o se salta alguna.
async fn sembrar_todas(prueba: &Prueba, hoy: i64) -> BTreeMap<Uuid, Sembrada> {
    prueba.sembrar_administradores().await;
    let hoy = escrito(hoy);
    prueba
        .sql(&format!(
            "CREATE TEMP TABLE pares AS
                 SELECT row_number() OVER (ORDER BY md5(concat_ws(' ', d.prueba, p.pago))) AS n,
                        d.prueba, p.pago
                   FROM generate_series(-9, 9) AS d (prueba),
                        (SELECT generate_series(-9, 9) UNION ALL SELECT NULL) AS p (pago);
             INSERT INTO bodegas (id, nombre, creada_en, prueba_hasta)
             SELECT md5('bodega ' || n)::uuid, concat_ws(' ', n, prueba, coalesce(pago::text, '-')),
                    timestamptz '2026-12-22 15:00:00+00' + n * interval '7 microseconds',
                    (date '{hoy}' + prueba + 1)::timestamp AT TIME ZONE 'America/Lima'
               FROM pares;
             INSERT INTO pagos_suscripcion
                 (bodega_id, administrador_id, meses, monto, plan, hasta)
             SELECT md5('bodega ' || n)::uuid, '{}', 1, 3000,
                    CASE WHEN n % 2 = 0 THEN 'basico' ELSE 'negocio' END,
                    (date '{hoy}' + pago + 1)::timestamp AT TIME ZONE 'America/Lima'
               FROM pares WHERE pago IS NOT NULL;
             DROP TABLE pares",
            comun::panel::EJEMPLO.administrador
        ))
        .await;
    let filas = prueba
        .textos("SELECT concat_ws(' ', id, nombre) FROM bodegas")
        .await;
    filas
        .iter()
        .map(|fila| {
            let partes: Vec<_> = fila.split(' ').collect();
            let [id, puesto, prueba, pago] = partes[..] else {
                panic!("{fila}");
            };
            let sembrada = Sembrada {
                puesto: puesto.parse().unwrap(),
                prueba: prueba.parse().unwrap(),
                pago: pago.parse().ok(),
            };
            (id.parse().unwrap(), sembrada)
        })
        .collect()
}

/// Todas las páginas de ese filtro.
async fn paginas(prueba: &Prueba, filtro: Filtro) -> Vec<Pagina> {
    let mut paginas: Vec<Pagina> = Vec::new();
    let mut despues_de = None;
    loop {
        let busqueda = Busqueda {
            filtro,
            texto: None,
            despues_de,
        };
        let pagina = prueba.base.buscar_bodegas(busqueda).await.unwrap();
        despues_de = pagina.siguiente;
        paginas.push(pagina);
        if despues_de.is_none() {
            return paginas;
        }
        assert!(paginas.len() < 20, "no termina");
    }
}

fn plazo(hoy: i64, sembrada: Sembrada) -> Plazo {
    Plazo {
        prueba: dia_de_numero(hoy + sembrada.prueba + 1),
        pago: sembrada.pago.map(|pago| dia_de_numero(hoy + pago + 1)),
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_el_filtro_dice_lo_mismo_que_la_situacion(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let hoy = prueba.hoy_en_lima().await;
    let sembradas = sembrar_todas(&prueba, hoy).await;
    assert_eq!(sembradas.len(), 380);
    let cincuenta = usize::try_from(BODEGAS_POR_PAGINA).unwrap();
    for (filtro, cuantas) in [
        // Con el último día de 5 antes a 7 después: 17 × 17 - 4 × 4 pares, y 13 sin pagar.
        (Filtro::PorVencer, 286),
        // De 9 a 6 antes: 4 × 4 pares, y 4 sin pagar.
        (Filtro::SoloVer, 20),
        (Filtro::Todas, 380),
    ] {
        let paginas = paginas(&prueba, filtro).await;
        for (n, pagina) in (1..).zip(&paginas) {
            assert_eq!(pagina.hoy, dia_de_numero(hoy), "{filtro:?}");
            let llena = n < paginas.len();
            assert!(
                !llena || pagina.bodegas.len() == cincuenta,
                "{filtro:?} {n}"
            );
            assert!(!pagina.bodegas.is_empty(), "{filtro:?}: la {n} está vacía");
        }
        let vistas: Vec<&Suscrita> = paginas.iter().flat_map(|p| &p.bodegas).collect();
        let ids: BTreeSet<_> = vistas.iter().map(|b| b.id).collect();
        assert_eq!((vistas.len(), ids.len()), (cuantas, cuantas), "{filtro:?}");

        for (id, &sembrada) in &sembradas {
            let ultimo = sembrada.ultimo();
            let segun_la_tabla = match filtro {
                Filtro::PorVencer => (-5..=7).contains(&ultimo),
                Filtro::SoloVer => ultimo < -5,
                Filtro::Todas => true,
            };
            assert_eq!(ids.contains(id), segun_la_tabla, "{filtro:?}: {sembrada:?}");
            let situacion = plazo(hoy, sembrada).situacion(dia_de_numero(hoy));
            let segun_dominio = match filtro {
                Filtro::PorVencer => {
                    let ultimo_dia = plazo(hoy, sembrada).ultimo_dia();
                    situacion == Situacion::Gracia
                        || situacion != Situacion::SoloVer && ultimo_dia <= dia_de_numero(hoy + 7)
                }
                Filtro::SoloVer => situacion == Situacion::SoloVer,
                Filtro::Todas => true,
            };
            assert_eq!(segun_dominio, segun_la_tabla, "{filtro:?}: {sembrada:?}");
        }

        for vista in &vistas {
            let sembrada = sembradas[&vista.id];
            assert_eq!(vista.plazo, plazo(hoy, sembrada), "{sembrada:?}");
            let basico = sembrada.pago.is_some() && sembrada.puesto % 2 == 0;
            let plan = if basico { Plan::Basico } else { Plan::Negocio };
            assert_eq!(vista.plan, plan, "{sembrada:?}");
            assert_eq!(vista.registrada, comun::hechas::dia("2026-12-22"));
        }
        // Lo que ordena, de menor a mayor.
        let orden: Vec<i64> = vistas
            .iter()
            .map(|vista| {
                let sembrada = sembradas[&vista.id];
                match filtro {
                    Filtro::PorVencer => sembrada.ultimo(),
                    Filtro::SoloVer => -sembrada.ultimo(),
                    Filtro::Todas => -sembrada.puesto,
                }
            })
            .collect();
        assert!(orden.is_sorted(), "{filtro:?}: {orden:?}");
    }
}

/// Con 50 justas no hay otra página; con 51, sí.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_con_cincuenta_justas_no_hay_mas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.hoy_en_lima().await;
    let tamanos = async |filtro| -> Vec<usize> {
        let paginas = paginas(&prueba, filtro).await;
        paginas.iter().map(|p| p.bodegas.len()).collect()
    };
    let vencer = "UPDATE bodegas SET prueba_hasta = prueba_hasta - interval '40 days' WHERE prueba_hasta > now()";
    let filtros = [Filtro::Todas, Filtro::SoloVer];
    for filtro in filtros {
        assert_eq!(tamanos(filtro).await, [0], "{filtro:?}");
    }
    let mas = |n: i32| {
        format!(
            "INSERT INTO bodegas (id, nombre)
             SELECT gen_random_uuid(), 'Bodega inventada' FROM generate_series(1, {n}); {vencer}"
        )
    };
    prueba.sql(&mas(50)).await;
    for filtro in filtros {
        assert_eq!(tamanos(filtro).await, [50], "{filtro:?}");
    }
    prueba.sql(&mas(1)).await;
    for filtro in filtros {
        assert_eq!(tamanos(filtro).await, [50, 1], "{filtro:?}");
    }
}

/// El celular es el del dueño activo, no el de un vendedor; sin dueño activo, vacío. Y el día en que se
/// registró es el de Lima.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_el_celular_es_el_del_dueno_activo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba.hoy_en_lima().await;
    prueba
        .sembrar_persona(A, Uuid::from_u128(0xA2), "900000002", "vendedor")
        .await;
    prueba
        .sql(&format!(
            "UPDATE bodegas SET creada_en = timestamptz '2027-01-01 04:59:59.999+00' WHERE id = '{A}';
             UPDATE bodegas SET creada_en = timestamptz '2027-01-01 05:00:00+00' WHERE id = '{B}'"
        ))
        .await;
    let celulares = async || {
        let mut vistos = Vec::new();
        for pagina in paginas(&prueba, Filtro::Todas).await {
            for vista in pagina.bodegas {
                let sola = comun::panel::ver(&prueba.base, vista.id).await.bodega;
                assert!(sola == vista, "la lista y la bodega no dicen lo mismo");
                vistos.push((vista.id, vista.celular, vista.registrada));
            }
        }
        vistos.sort_unstable_by_key(|(id, ..)| *id);
        vistos
    };
    let [en_2026, en_2027] = ["2026-12-31", "2027-01-01"].map(comun::hechas::dia);
    let de_b = (B, Some("900480318".to_owned()), en_2027);
    let de_a = |celular: Option<&str>| (A, celular.map(str::to_owned), en_2026);
    assert_eq!(celulares().await, [de_a(Some(CELULAR_A)), de_b.clone()]);
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE celular = '{CELULAR_A}'"
        ))
        .await;
    assert_eq!(celulares().await, [de_a(None), de_b.clone()]);
    // Entra otro dueño en la misma bodega: es uno, y es el nuevo.
    prueba
        .sembrar_persona(A, Uuid::from_u128(0xA3), "900000003", "dueno")
        .await;
    assert_eq!(celulares().await, [de_a(Some("900000003")), de_b]);
}
