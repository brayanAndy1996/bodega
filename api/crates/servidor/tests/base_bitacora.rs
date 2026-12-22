//! El registro de acciones, visto desde las rutas, y lo que guardan los intentos (spec 003,
//! CA-14 y CA-15).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::*;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const NUEVO: &str = "480219";
const ERRADO: &str = "480217";

/// Las filas nuevas, como `acción|celular de la persona|dispositivo|vacíos`, y se guardan aparte
/// para que la siguiente consulta solo traiga las que falten por ver.
async fn anotado(prueba: &Prueba) -> Vec<String> {
    let filas = prueba
        .filas(
            "SELECT concat_ws('|', b.accion, u.celular, coalesce(right(b.dispositivo::text, 1), 'sin'),
                              num_nonnulls(b.objeto, b.antes, b.despues),
                              now() - b.en < interval '1 minute')
               FROM bitacora b JOIN usuarios u ON u.bodega_id = b.bodega_id AND u.id = b.usuario_id
              WHERE NOT EXISTS (SELECT FROM vistas v WHERE v.id = b.id)
              ORDER BY b.en, 1",
        )
        .await;
    prueba
        .sql("INSERT INTO vistas SELECT id FROM bitacora ON CONFLICT DO NOTHING")
        .await;
    filas
}

async fn preparar(prueba: &Prueba) {
    prueba
        .sql("CREATE TEMPORARY TABLE vistas (id uuid PRIMARY KEY)")
        .await;
}

const NADA: [&str; 0] = [];

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_cada_accion_deja_una_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, true);
    preparar(&prueba).await;

    // Registrar una bodega no anota además un ingreso. Repetirlo, sí.
    let primera = registrar(&app, BODEGA, registro_ca_01()).await.token(201);
    assert_eq!(
        anotado(&prueba).await,
        ["bodega_registrada|900480317|1|0|t"]
    );
    let mut repetido = registro_ca_01();
    repetido["dispositivo"] = OTRO_DISPOSITIVO.into();
    let segunda = registrar(&app, BODEGA, repetido).await.token(200);
    assert_eq!(anotado(&prueba).await, ["ingreso|900480317|2|0|t"]);

    // Con o sin pase, el celular es el que dice el pedido.
    ingresar(&app, CELULAR, PIN).await.token(201);
    assert_eq!(anotado(&prueba).await, ["ingreso|900480317|1|0|t"]);
    ingresar_con_pase(&app, CELULAR, PIN, &segunda)
        .await
        .token(201);
    assert_eq!(anotado(&prueba).await, ["ingreso|900480317|1|0|t"]);

    let r = cambiar_pin(&app, &segunda, PIN, NUEVO).await;
    assert_eq!(r.estado, 204);
    assert_eq!(anotado(&prueba).await, ["pin_cambiado|900480317|2|0|t"]);

    assert_eq!(salir(&app, &segunda).await.estado, 204);
    assert_eq!(anotado(&prueba).await, ["salida|900480317|2|0|t"]);

    // Lo que no ocurrió no se anota.
    for token in [&primera, &segunda] {
        assert_eq!(salir(&app, token).await.par(), SESION_CERRADA);
    }
    let r = ingresar(&app, CELULAR, PIN).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    let r = registrar(&app, OTRA_BODEGA, registro_ca_01()).await;
    assert_eq!(r.par(), CELULAR_REGISTRADO);
    let r = registrar(&app, BODEGA, registro_ca_01()).await;
    assert_eq!(r.par(), CELULAR_REGISTRADO);
    let token = ingresar(&app, CELULAR, NUEVO).await.token(201);
    assert_eq!(anotado(&prueba).await, ["ingreso|900480317|1|0|t"]);
    let r = cambiar_pin(&app, &token, NUEVO, "123456").await;
    assert_eq!(r.par(), PIN_FACIL);
    let r = cambiar_pin(&app, &token, PIN, "480220").await;
    assert_eq!(r.par(), PIN_ACTUAL_ERRADO);
    assert_eq!(listar(&app, &token).await.estado, 200);
    assert_eq!(anotado(&prueba).await, NADA);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_el_error_que_bloquea_se_anota_una_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    preparar(&prueba).await;
    prueba.cuenta(BODEGA, CELULAR).await;
    let conocido = prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 1).await;
    let sin_dispositivo = ["ingreso_bloqueado|900480317|sin|0|t"];
    let errar = async |veces: usize| {
        for _ in 0..veces {
            let r = ingresar(&app, CELULAR, ERRADO).await;
            assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
        }
    };

    errar(4).await;
    assert_eq!(anotado(&prueba).await, NADA);
    errar(1).await;
    assert_eq!(anotado(&prueba).await, sin_dispositivo);
    // Los rechazados mientras dura no se anotan.
    for _ in 0..3 {
        ingresar(&app, CELULAR, ERRADO)
            .await
            .espera(DEMASIADOS_INTENTOS);
    }
    assert_eq!(anotado(&prueba).await, NADA);

    // El décimo llena dos topes: una fila. Aquí llega repitiendo un registro.
    prueba.pasan("15 minutes").await;
    errar(4).await;
    assert_eq!(anotado(&prueba).await, NADA);
    let r = registrar(&app, BODEGA, registro("Bodega", CELULAR, ERRADO)).await;
    assert_eq!(r.par(), CELULAR_REGISTRADO);
    assert_eq!(anotado(&prueba).await, sin_dispositivo);

    // Desde un celular conocido se anota cuál, y vale también al cambiar el PIN.
    for vuelta in 0..2 {
        for n in 0..5 {
            assert_eq!(anotado(&prueba).await, NADA, "vuelta {vuelta}, error {n}");
            let estado = if vuelta == 0 {
                ingresar_con_pase(&app, CELULAR, ERRADO, &conocido).await
            } else {
                cambiar_pin(&app, &conocido, ERRADO, NUEVO).await
            }
            .estado;
            assert_eq!(estado, [401, 403][vuelta]);
        }
        assert_eq!(
            anotado(&prueba).await,
            ["ingreso_bloqueado|900480317|2|0|t"]
        );
        prueba.pasan("15 minutes").await;
    }

    // Un quinto intento que acierta no bloqueó a nadie.
    prueba.olvidar_intentos().await;
    errar(4).await;
    ingresar(&app, CELULAR, PIN).await.token(201);
    assert_eq!(anotado(&prueba).await, ["ingreso|900480317|1|0|t"]);

    // Sin cuenta no hay a quién anotárselo, y el tope por conexión no es de una bodega.
    for n in 0..5 {
        let r = ingresar(&app, OTRO_CELULAR, ERRADO).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "{n}");
    }
    ingresar(&app, OTRO_CELULAR, ERRADO)
        .await
        .espera(DEMASIADOS_INTENTOS);
    assert_eq!(anotado(&prueba).await, NADA);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_a_la_vez_tampoco_se_repite(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    preparar(&prueba).await;
    prueba.cuenta(BODEGA, CELULAR).await;
    let token = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    let mut pedidos = JoinSet::new();
    for n in 0..20 {
        let (app, token) = (app.clone(), token.clone());
        pedidos.spawn(async move {
            if n % 2 == 0 {
                salir(&app, &token).await.estado
            } else {
                ingresar(&app, CELULAR, ERRADO).await.estado
            }
        });
    }
    pedidos.join_all().await;
    let mut filas = anotado(&prueba).await;
    filas.sort();
    assert_eq!(
        filas,
        [
            "ingreso_bloqueado|900480317|sin|0|t",
            "salida|900480317|1|0|t"
        ]
    );
}

/// Si la fila no se puede guardar, tampoco la acción. Solo el bloqueo se mantiene.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_sin_su_fila_la_accion_no_ocurre(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = prueba.servidor(CLAVE, false);
    prueba.cuenta(BODEGA, CELULAR).await;
    let mia = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    prueba.sesion(CELULAR, OTRO_DISPOSITIVO, 2).await;
    prueba
        .sql(
            "CREATE FUNCTION rechazar() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN RAISE EXCEPTION 'no cabe'; END $$;
             CREATE TRIGGER rechazar BEFORE INSERT ON bitacora
                 FOR EACH ROW EXECUTE FUNCTION rechazar();",
        )
        .await;
    let antes = prueba.foto_sin_intentos().await;

    let r = registrar(&app, OTRA_BODEGA, registro("Otra", OTRO_CELULAR, PIN)).await;
    assert_eq!(r.par(), NO_DISPONIBLE, "bodega_registrada");
    assert_eq!(prueba.foto_sin_intentos().await, antes, "bodega_registrada");
    let r = registrar(&app, BODEGA, registro_ca_01()).await;
    assert_eq!(r.par(), NO_DISPONIBLE, "ingreso, repitiendo el registro");
    assert_eq!(prueba.foto_sin_intentos().await, antes, "registro repetido");
    for r in [
        ingresar(&app, CELULAR, PIN).await,
        ingresar_con_pase(&app, CELULAR, PIN, &mia).await,
    ] {
        assert_eq!(r.par(), NO_DISPONIBLE, "ingreso");
        assert_eq!(prueba.foto_sin_intentos().await, antes, "ingreso");
    }
    let r = cambiar_pin(&app, &mia, PIN, NUEVO).await;
    assert_eq!(r.par(), NO_DISPONIBLE, "pin_cambiado");
    assert_eq!(prueba.foto_sin_intentos().await, antes, "pin_cambiado");
    let r = salir(&app, &mia).await;
    assert_eq!(r.par(), NO_DISPONIBLE, "salida");
    assert_eq!(prueba.foto_sin_intentos().await, antes, "salida");

    // El PIN siempre fue el correcto: nadie queda con un error ni con el cupo gastado.
    prueba.quedan_contados(0).await;

    // La excepción: el error que bloquea se queda contado aunque no se pueda anotar.
    for _ in 0..4 {
        let r = ingresar(&app, CELULAR, ERRADO).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    }
    let r = ingresar(&app, CELULAR, ERRADO).await;
    assert_eq!(r.par(), NO_DISPONIBLE, "ingreso_bloqueado");
    let r = ingresar(&app, CELULAR, PIN).await;
    r.espera(DEMASIADOS_INTENTOS);
    assert_eq!(prueba.foto_sin_intentos().await, antes, "ingreso_bloqueado");

    // Cuando la base se recupera, todo sigue como estaba.
    prueba.sql("DROP TRIGGER rechazar ON bitacora").await;
    assert_eq!(listar(&app, &mia).await.estado, 200);
    let r = cambiar_pin(&app, &mia, PIN, NUEVO).await;
    assert_eq!(r.estado, 204);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_15_ni_la_bitacora_ni_los_intentos_dicen_de_quien_son(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let direccion = "203.0.113.77";
    let casa = desde(&prueba.servidor(CLAVE, false), direccion);
    let token = registrar(&casa, BODEGA, registro_ca_01()).await.token(201);
    let r = ingresar(&casa, OTRO_CELULAR, ERRADO).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    let r = ingresar_con_pase(&casa, CELULAR, ERRADO, &token).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    assert_eq!(cambiar_pin(&casa, &token, PIN, NUEVO).await.estado, 204);

    let en = async |tabla: &str| {
        prueba
            .filas(&format!("SELECT t::text FROM {tabla} t ORDER BY 1"))
            .await
    };
    let intentos = en("intentos_ingreso").await;
    assert!(!intentos.is_empty());
    let texto = [intentos.clone(), en("bitacora").await].concat().join("\n");
    for dato in [
        PIN,
        NUEVO,
        ERRADO,
        &token,
        CELULAR,
        OTRO_CELULAR,
        direccion,
        "inventada",
        CLAVE,
    ] {
        assert!(!texto.contains(dato), "{dato}: {texto}");
        let en_bytes: String = dato.bytes().map(|b| format!("{b:02x}")).collect();
        assert!(!texto.contains(&en_bytes), "{dato} está en bytes");
    }

    // Las claves dependen de la del servidor: con otra, el mismo intento va a otras filas. Si
    // no, quien lea la base probaría todos los números hasta dar con cada uno.
    prueba.olvidar_intentos().await;
    let mut claves = Vec::new();
    for clave in [CLAVE, "otra-clave-inventada-para-pruebas"] {
        let casa = desde(&prueba.servidor(clave, false), direccion);
        let r = ingresar(&casa, OTRO_CELULAR, ERRADO).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
        claves.push(
            prueba
                .filas("SELECT clave::text FROM intentos_ingreso")
                .await,
        );
    }
    // Número largo, número corto y conexión; y las otras tres.
    assert_eq!((claves[0].len(), claves[1].len()), (3, 6));
}
