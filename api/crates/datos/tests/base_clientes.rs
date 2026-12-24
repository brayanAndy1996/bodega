//! Spec 010: crear, corregir y bajar clientes, contra PostgreSQL (CA-6 a CA-8 y CA-13). Lo que se
//! compara es lo que quedó guardado, y los nombres son inventados.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::time::Duration;

use comun::clientes::{
    CARMEN, Escrito, JULIO, LUCIA, bajar_clientes, corregir_cliente, corregir_cliente_en, crear,
    crear_en, cuenta_de, intentar_corregir_cliente, intentar_crear, sin_deuda,
};
use comun::{A, B, DESDE_OTRO, Prueba, QUIEN_A, QUIEN_B, a_la_vez, en_ese_orden, preparar};
use datos::{Cliente, ClienteGuardado, PAGINA, Quien};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const VENDEDOR: Quien = Quien {
    usuario: Uuid::from_u128(0xA2),
    ..QUIEN_A
};

/// La hora de los fiados de estas pruebas: noviembre de 2023.
const HORA: i64 = 1_700_000_000_123;

/// Carmen, corregida por el dueño.
const DEL_302: Escrito = Escrito {
    nombre: "Sra. Carmen del 302",
    celular: Some("987654322"),
    ..CARMEN
};

/// Carmen y Julio, puestos por `mb_tienda`: A queda en la versión 2.
async fn sembrados(prueba: &Prueba) -> [Cliente; 2] {
    prueba.abrir().await;
    [
        prueba.sembrar_cliente(QUIEN_A, CARMEN).await,
        prueba.sembrar_cliente(QUIEN_A, JULIO).await,
    ]
}

// --- CA-7: crear ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_crear_guarda_al_cliente_y_repetirlo_no_cambia_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    // Como se escribe, y con un vendedor: crea igual que el dueño (CA-14).
    prueba
        .sembrar_persona(A, VENDEDOR.usuario, "900480319", "vendedor")
        .await;
    let sin_limpiar = Escrito {
        nombre: "  Sra.\u{202e}  Carmen ",
        celular: Some("+51 987-654-321"),
        ..CARMEN
    };
    let carmen = sin_deuda(CARMEN, 1, 1);
    let respuesta = crear(base, VENDEDOR, sin_limpiar).await;
    assert_eq!(respuesta, ClienteGuardado::Creado(carmen.clone()));
    let lucia = crear(base, QUIEN_A, LUCIA).await;
    assert_eq!(lucia, ClienteGuardado::Creado(sin_deuda(LUCIA, 2, 1)));
    assert_eq!(
        prueba.clientes().await,
        [
            "a|c1|Sra. Carmen|987654321|0|1|1",
            "a|c2|Lucía del 302|-|0|2|1"
        ]
    );
    assert_eq!(
        prueba.bitacora().await,
        [
            "a|a1|d|cliente_creado|c2|-|-",
            "a|a2|d|cliente_creado|c1|-|-"
        ]
    );

    let foto = prueba.foto().await;
    for (quien, otra_vez) in [
        (VENDEDOR, sin_limpiar),
        (QUIEN_A, CARMEN),
        (DESDE_OTRO, CARMEN),
    ] {
        let respuesta = crear(base, quien, otra_vez).await;
        assert_eq!(respuesta, ClienteGuardado::Igual(carmen.clone()));
        assert_eq!(prueba.foto().await, foto);
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_crear_con_otros_datos_deja_los_primeros(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let [carmen, _] = sembrados(&prueba).await;
    let lucia = prueba.sembrar_cliente(QUIEN_A, LUCIA).await;
    let base = &prueba.base;
    let foto = prueba.foto().await;
    for (que, otro, queda) in [
        ("los dos", DEL_302, &carmen),
        (
            "nombre",
            Escrito {
                nombre: "Carmen",
                ..CARMEN
            },
            &carmen,
        ),
        (
            "solo una mayúscula",
            Escrito {
                nombre: "sra. Carmen",
                ..CARMEN
            },
            &carmen,
        ),
        (
            "celular",
            Escrito {
                celular: Some("987654322"),
                ..CARMEN
            },
            &carmen,
        ),
        (
            "sin celular",
            Escrito {
                celular: None,
                ..CARMEN
            },
            &carmen,
        ),
        (
            "con celular",
            Escrito {
                celular: Some("987654321"),
                ..LUCIA
            },
            &lucia,
        ),
    ] {
        let respuesta = crear(base, QUIEN_A, otro).await;
        assert_eq!(
            respuesta,
            ClienteGuardado::YaGuardado(queda.clone()),
            "{que}"
        );
        assert_eq!(prueba.foto().await, foto, "{que}");
    }
}

/// Dos personas pueden llamarse igual o usar el mismo celular, y un identificador es de una bodega.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_dos_clientes_iguales_son_dos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    let otra = Escrito { id: 0xC9, ..CARMEN };
    for (quien, escrito, version) in [
        (QUIEN_A, CARMEN, 1),
        (QUIEN_A, otra, 2),
        (QUIEN_B, CARMEN, 1),
    ] {
        let respuesta = crear(base, quien, escrito).await;
        let creado = ClienteGuardado::Creado(sin_deuda(escrito, version, 1));
        assert_eq!(respuesta, creado);
    }
    assert_eq!(
        prueba.clientes().await,
        [
            "a|c1|Sra. Carmen|987654321|0|1|1",
            "a|c9|Sra. Carmen|987654321|0|2|1",
            "b|c1|Sra. Carmen|987654321|0|1|1"
        ]
    );
}

/// La respuesta se perdió y se toca otra vez, o veinte veces a la vez: uno solo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_veinte_a_la_vez_crean_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let respuestas = a_la_vez(&prueba, A, vec![CARMEN; 20], |base, escrito| async move {
        crear(&base, QUIEN_A, escrito).await
    })
    .await;
    let carmen = sin_deuda(CARMEN, 1, 1);
    let cuantas = |esperada: &ClienteGuardado| respuestas.iter().filter(|r| *r == esperada).count();
    assert_eq!(
        (
            cuantas(&ClienteGuardado::Creado(carmen.clone())),
            cuantas(&ClienteGuardado::Igual(carmen))
        ),
        (1, 19),
        "{respuestas:?}"
    );
    assert_eq!(prueba.clientes().await.len(), 1);
    assert_eq!(prueba.bitacora().await.len(), 1);
    assert_eq!(prueba.contadores(A).await, "1 0");
}

/// Dos creaciones con el mismo identificador y otros datos: queda la que llegó primero, sea cual sea.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_dos_creaciones_distintas_con_el_mismo_id(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let hacer =
        |base: datos::Base, (quien, escrito)| async move { crear(&base, quien, escrito).await };
    for (bodega, dueno, primero, segundo) in
        [(A, QUIEN_A, CARMEN, DEL_302), (B, QUIEN_B, DEL_302, CARMEN)]
    {
        let pedidos = [(dueno, primero), (dueno, segundo)];
        let respuestas = en_ese_orden(&prueba, bodega, pedidos, hacer).await;
        let queda = sin_deuda(primero, 1, 1);
        assert_eq!(
            respuestas,
            [
                ClienteGuardado::Creado(queda.clone()),
                ClienteGuardado::YaGuardado(queda)
            ]
        );
    }
    assert_eq!(
        prueba.clientes().await,
        [
            "a|c1|Sra. Carmen|987654321|0|1|1",
            "b|c1|Sra. Carmen del 302|987654322|0|1|1"
        ]
    );
}

// --- CA-7: corregir ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_corregir_sube_la_edicion_y_no_toca_la_deuda(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrados(&prueba).await;
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 1700, HORA)
        .await;
    let base = &prueba.base;
    let cuentas = prueba.cuentas().await;
    // Fiarle no subió la edición: con la 1 se corrige.
    let queda = |escrito: Escrito, version, edicion| Cliente {
        deuda: 1700,
        ultima_vez: Some(HORA),
        version,
        edicion,
        ..sin_deuda(escrito, 0, 0)
    };
    let respuesta = corregir_cliente(base, QUIEN_A, DEL_302, 1).await;
    assert_eq!(respuesta, ClienteGuardado::Corregido(queda(DEL_302, 4, 2)));
    // Sin celular, se le quita.
    let sin_celular = Escrito {
        celular: None,
        ..DEL_302
    };
    let respuesta = corregir_cliente(base, DESDE_OTRO, sin_celular, 2).await;
    let esperada = ClienteGuardado::Corregido(queda(sin_celular, 5, 3));
    assert_eq!(respuesta, esperada);
    // Y se le pone como lo escriba.
    let otra_vez = Escrito {
        nombre: " Sra.  Carmen",
        celular: Some("987 654 321"),
        ..CARMEN
    };
    let respuesta = corregir_cliente(base, QUIEN_A, otra_vez, 3).await;
    assert_eq!(respuesta, ClienteGuardado::Corregido(queda(CARMEN, 6, 4)));
    assert_eq!(
        prueba.clientes().await,
        [
            "a|c1|Sra. Carmen|987654321|1700|6|4",
            "a|c3|Don Julio|912345678|0|2|1"
        ]
    );
    assert_eq!(prueba.cuentas().await, cuentas);
    assert_eq!(
        prueba.bitacora().await,
        [
            "a|a1|d|cliente_corregido|c1|-|-",
            "a|a1|d|cliente_corregido|c1|-|-",
            "a|a1|e|cliente_corregido|c1|-|-"
        ]
    );
}

/// El orden de `valores.md`: si no existe; si ya está así; si la edición no es la de ahora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_corregir_responde_lo_primero_que_se_cumpla(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrados(&prueba).await;
    prueba.sembrar_cliente(QUIEN_B, LUCIA).await;
    let base = &prueba.base;
    corregir_cliente(base, QUIEN_A, DEL_302, 1).await;
    let ahora = sin_deuda(DEL_302, 3, 2);
    let foto = prueba.foto().await;
    let inventado = Escrito { id: 0xC9, ..CARMEN };
    let solo_nombre = Escrito {
        nombre: "Carmen",
        ..DEL_302
    };
    for (que, escrito, edicion, esperada) in [
        // Uno de otra bodega es igual que uno que no existe, también con sus mismos datos.
        ("ajeno", LUCIA, 1, ClienteGuardado::NoExiste),
        ("inventado", inventado, 1, ClienteGuardado::NoExiste),
        ("igual", DEL_302, 2, ClienteGuardado::Igual(ahora.clone())),
        // La respuesta se perdió y se repite con la edición de antes.
        (
            "repetido",
            DEL_302,
            1,
            ClienteGuardado::Igual(ahora.clone()),
        ),
        (
            "edición vieja",
            solo_nombre,
            1,
            ClienteGuardado::Cambiado(ahora.clone()),
        ),
        (
            "los datos de antes",
            CARMEN,
            1,
            ClienteGuardado::Cambiado(ahora.clone()),
        ),
        (
            "edición que no ha llegado",
            solo_nombre,
            3,
            ClienteGuardado::Cambiado(ahora.clone()),
        ),
    ] {
        let respuesta = corregir_cliente(base, QUIEN_A, escrito, edicion).await;
        assert_eq!(respuesta, esperada, "{que}");
        assert_eq!(prueba.foto().await, foto, "{que}");
    }
    // Con la de ahora queda lo que escribió.
    let respuesta = corregir_cliente(base, QUIEN_A, solo_nombre, 2).await;
    let esperada = ClienteGuardado::Corregido(sin_deuda(solo_nombre, 4, 3));
    assert_eq!(respuesta, esperada);
}

/// Crear se repite después de que el dueño lo corrigió: no se pisa lo corregido.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_crear_otra_vez_despues_de_corregir(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    sembrados(&prueba).await;
    let base = &prueba.base;
    corregir_cliente(base, QUIEN_A, DEL_302, 1).await;
    let foto = prueba.foto().await;
    let ahora = sin_deuda(DEL_302, 3, 2);
    let respuesta = crear(base, QUIEN_A, CARMEN).await;
    assert_eq!(respuesta, ClienteGuardado::YaGuardado(ahora.clone()));
    let respuesta = crear(base, QUIEN_A, DEL_302).await;
    assert_eq!(respuesta, ClienteGuardado::Igual(ahora));
    assert_eq!(prueba.foto().await, foto);
}

/// Dos celulares corrigen a la vez: queda el primero, y el segundo se entera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_dos_celulares_corrigen_a_la_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    sembrados(&prueba).await;
    let del_mercado = Escrito {
        nombre: "Carmen del mercado",
        ..CARMEN
    };
    let hacer = |base: datos::Base, (quien, escrito)| async move {
        corregir_cliente(&base, quien, escrito, 1).await
    };
    let pedidos = [(QUIEN_A, DEL_302), (DESDE_OTRO, del_mercado)];
    let respuestas = en_ese_orden(&prueba, A, pedidos, hacer).await;
    let queda = sin_deuda(DEL_302, 3, 2);
    assert_eq!(
        respuestas,
        [
            ClienteGuardado::Corregido(queda.clone()),
            ClienteGuardado::Cambiado(queda)
        ]
    );
}

// --- Lo que falla no deja nada, y no se dice de quién era ---

/// Sin su fila en la bitácora no hay cambio, y sin confirmar tampoco. El error de la base trae la
/// fila entera: `motivo` no la repite (CA-13).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_ca_13_si_falla_una_parte_no_queda_nada_ni_se_dice_el_nombre(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrados(&prueba).await;
    let base = &prueba.base;
    let nueva = Escrito {
        celular: Some("955443322"),
        ..LUCIA
    };
    let foto = prueba.foto().await;
    for (tabla, regla) in [("bitacora", "false"), ("clientes", "nombre !~ 'Lucía|302'")] {
        let llena = format!("ALTER TABLE {tabla} ADD CONSTRAINT llena CHECK ({regla}) NOT VALID");
        prueba.sql(&llena).await;
        for respuesta in [
            intentar_crear(base, QUIEN_A, nueva).await,
            intentar_corregir_cliente(base, QUIEN_A, DEL_302, 1).await,
        ] {
            let error = respuesta.expect_err("no avisó");
            assert_eq!(datos::motivo(&error), "PostgreSQL 23514 llena", "{tabla}");
        }
        assert_eq!(prueba.foto().await, foto, "{tabla}");
        prueba
            .sql(&format!("ALTER TABLE {tabla} DROP CONSTRAINT llena"))
            .await;
    }
    let mut escritura = base.escribir(A).await.unwrap();
    let creado = crear_en(&mut escritura, QUIEN_A, nueva).await.unwrap();
    assert!(matches!(creado, ClienteGuardado::Creado(_)), "{creado:?}");
    let corregido = corregir_cliente_en(&mut escritura, QUIEN_A, DEL_302, 1);
    let corregido = corregido.await.unwrap();
    assert!(
        matches!(corregido, ClienteGuardado::Corregido(_)),
        "{corregido:?}"
    );
    drop(escritura);
    assert_eq!(prueba.foto().await, foto);
}

/// Lo que se escribe al fallar una prueba o en un registro no dice de quién es.
#[test]
fn ca_13_debug_no_dice_el_nombre_ni_el_celular() {
    let cliente = Cliente {
        deuda: 1700,
        ..sin_deuda(CARMEN, 3, 2)
    };
    let dice = format!(
        "{cliente:?} {:?} {:#?}",
        ClienteGuardado::YaGuardado(cliente.clone()),
        datos::CuentaDeCliente {
            cliente: cliente.clone(),
            movimientos: Vec::new(),
            hay_mas: false
        }
    );
    assert!(dice.contains("deuda: 1700"), "{dice}");
    for de_carmen in ["Carmen", "987654321", "nombre", "celular"] {
        assert!(!dice.contains(de_carmen), "{de_carmen}: {dice}");
    }
}

// --- Leer uno ---

/// Dentro de una escritura se lee con lo que ella ya cambió. Uno ajeno no se distingue de uno que
/// no existe (CA-6).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_un_cliente_ajeno_es_como_uno_que_no_existe(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let [carmen, julio] = sembrados(&prueba).await;
    prueba.sembrar_cliente(QUIEN_B, LUCIA).await;
    let base = &prueba.base;
    let mut escritura = base.escribir(A).await.unwrap();
    for (id, esperado) in [
        (CARMEN.id, Some(carmen)),
        (JULIO.id, Some(julio)),
        (LUCIA.id, None),
        (0xC9, None),
    ] {
        let hay = escritura.cliente(Uuid::from_u128(id)).await.unwrap();
        assert_eq!(hay, esperado, "{id:x}");
    }
    corregir_cliente_en(&mut escritura, QUIEN_A, DEL_302, 1)
        .await
        .unwrap();
    let hay = escritura.cliente(Uuid::from_u128(CARMEN.id)).await.unwrap();
    assert_eq!(hay, Some(sin_deuda(DEL_302, 3, 2)));
    drop(escritura);
    assert_eq!(cuenta_de(base, A, LUCIA, None).await, None);
    assert_eq!(
        cuenta_de(base, A, Escrito { id: 0xC9, ..CARMEN }, None).await,
        None
    );
}

// --- CA-8: lo que cambió ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_desde_da_solo_lo_posterior_y_en_orden(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    assert_eq!(bajar_clientes(base, A, 0).await, (vec![], false));
    let [carmen, julio] = [
        prueba.sembrar_cliente(QUIEN_A, CARMEN).await,
        prueba.sembrar_cliente(QUIEN_A, JULIO).await,
    ];
    // Las versiones de B son más altas y no se ven desde A.
    for id in 1..=5 {
        let vecino = Escrito { id, ..LUCIA };
        prueba.sembrar_cliente(QUIEN_B, vecino).await;
    }
    let los_dos = (vec![carmen.clone(), julio.clone()], false);
    assert_eq!(bajar_clientes(base, A, 0).await, los_dos);
    let solo_julio = (vec![julio.clone()], false);
    assert_eq!(bajar_clientes(base, A, 1).await, solo_julio);
    assert_eq!(bajar_clientes(base, A, 2).await, (vec![], false));
    // Fiarle a alguien, con cualquier hora, y corregirlo lo hacen bajar otra vez.
    prueba
        .sembrar_fiado(DESDE_OTRO, 0x91, CARMEN, 1700, HORA)
        .await;
    let carmen = Cliente {
        deuda: 1700,
        ultima_vez: Some(HORA),
        version: 3,
        ..carmen
    };
    let otra_vez = (vec![julio, carmen.clone()], false);
    assert_eq!(bajar_clientes(base, A, 0).await, otra_vez);
    assert_eq!(bajar_clientes(base, A, 2).await, (vec![carmen], false));
}

impl Prueba {
    /// Clientes puestos con `mb_migra`, uno por cada versión de `versiones`, en el orden inverso. El
    /// número de cada uno, desde 1, es su identificador.
    async fn sembrar_versiones(&self, versiones: &str) {
        self.sql(&format!(
            "INSERT INTO clientes (bodega_id, id, nombre, version)
             SELECT '{A}', lpad(to_hex(n), 32, '0')::uuid, 'Cliente ' || n, v
               FROM unnest({versiones}) WITH ORDINALITY AS t(v, n) ORDER BY n DESC"
        ))
        .await;
    }
}

fn numeros(clientes: &[Cliente]) -> Vec<u128> {
    let mut numeros: Vec<u128> = clientes.iter().map(|c| c.id.as_u128()).collect();
    numeros.sort_unstable();
    numeros
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_van_200_mas_los_que_empaten_con_el_ultimo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    assert_eq!(PAGINA, 200);
    // `(versiones, cuántos van desde 0, hay_mas, cuántos quedan después del último)`: los mismos
    // casos que los productos.
    let empatados_al_final = "ARRAY(SELECT least(g, 200) FROM generate_series(1, 229) g)
                              || ARRAY[201, 201, 201, 201, 201]::int[]";
    for (versiones, van, hay_mas, quedan) in [
        ("ARRAY(SELECT generate_series(1, 199))", 199, false, 0),
        ("ARRAY(SELECT generate_series(1, 200))", 200, true, 0),
        ("ARRAY(SELECT generate_series(1, 201))", 200, true, 1),
        (empatados_al_final, 229, true, 5),
        ("array_fill(7, ARRAY[450])", 450, true, 0),
    ] {
        prueba.sql("DELETE FROM clientes").await;
        prueba.sembrar_versiones(versiones).await;
        let (primeros, mas) = bajar_clientes(&prueba.base, A, 0).await;
        assert_eq!((primeros.len(), mas), (van, hay_mas), "{versiones}");
        assert!(primeros.is_sorted_by_key(|c| c.version), "{versiones}");
        let van = u128::try_from(van).unwrap();
        let esperados: Vec<u128> = (1..=van).collect();
        assert_eq!(numeros(&primeros), esperados, "{versiones}");

        let ultima = primeros.last().unwrap().version;
        let (resto, mas) = bajar_clientes(&prueba.base, A, ultima).await;
        assert!(!mas, "{versiones}");
        let esperados: Vec<u128> = (van + 1..=van + quedan).collect();
        assert_eq!(numeros(&resto), esperados, "{versiones}");
    }
}

/// Mientras un celular baja 900 clientes, otro crea y les fía: no falta ni se repite ninguno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_mientras_otro_celular_fia_no_falta_ninguno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba
        .sembrar_versiones("ARRAY(SELECT generate_series(1, 900))")
        .await;
    prueba.sql("UPDATE bodegas SET version = 900").await;
    let base = &prueba.base;
    let mut guardados: BTreeMap<Uuid, (i64, i64)> = BTreeMap::new();
    let (mut desde, mut vueltas, mut paginas) = (0, 0_u128, 0);
    loop {
        // Con una escritura abierta, la lectura no espera.
        let abierta = base.escribir(A).await.unwrap();
        let pagina = tokio::time::timeout(Duration::from_secs(10), bajar_clientes(base, A, desde));
        let (clientes, hay_mas) = pagina.await.expect("la lectura se quedó esperando");
        drop(abierta);
        paginas += 1;
        assert!(paginas < 20, "no termina de bajar");
        for cliente in clientes {
            assert!(cliente.version > desde, "repite lo que ya dio");
            desde = cliente.version;
            guardados.insert(cliente.id, (cliente.version, cliente.deuda));
        }
        // Entre una página y otra: uno nuevo, y un fiado a uno que ya bajó y a otro que falta.
        if vueltas < 5 {
            vueltas += 1;
            let id = 0x1_0000 + vueltas;
            let nuevo = Escrito { id, ..LUCIA };
            prueba.sembrar_cliente(DESDE_OTRO, nuevo).await;
            for (n, id) in [(0, vueltas), (1, 901 - vueltas)] {
                let cliente = Escrito { id, ..LUCIA };
                let venta = 0x100 + 2 * vueltas + n;
                prueba
                    .sembrar_fiado(DESDE_OTRO, venta, cliente, 100, HORA)
                    .await;
            }
        } else if !hay_mas {
            break;
        }
    }
    let filas: Vec<(Uuid, i64, i64)> = sqlx::query_as("SELECT id, version, deuda FROM clientes")
        .fetch_all(&prueba.admin)
        .await
        .unwrap();
    let en_la_base: BTreeMap<Uuid, (i64, i64)> =
        filas.into_iter().map(|(id, v, d)| (id, (v, d))).collect();
    assert_eq!(en_la_base.len(), 905);
    assert_eq!(guardados, en_la_base);
}
