//! Renovar la cuenta del administrador deja sin nada a quien robó el panel, contra PostgreSQL (spec 021,
//! `valores.md`, «El código»; CA-12). Un error de la base, como un interbloqueo, hace fallar la prueba.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::Duration;

use comun::codigos::{CODIGO, OTRO_CODIGO, cuando_se_creo, que_paso_al_liberar, restablecer};
use comun::panel::{
    EJEMPLO, OTRO_ADMINISTRADOR, SIN_PODER, activacion, activada, desde, que_paso,
    que_paso_al_deshacer,
};
use comun::{A, B, DISPOSITIVO, PIN_NUEVO, Prueba, QUIEN_A, QUIEN_B, preparar};
use datos::{
    Activacion, Base, CodigoCreado, DesdeElPanel, NuevoAdministrador, Quien, guardar_administrador,
    motivo, se_cerro_el_panel,
};
use dominio::celulares::Plan::Negocio;
use secrecy::SecretString;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, PgConnection};
use uuid::Uuid;

const RENOVADO: NuevoAdministrador<'static> = NuevoAdministrador {
    usuario: "ejemplo",
    clave_hash: "inventado-dos",
    sal: [2; 16],
    paso: 200,
};

/// `true` si lo creó.
async fn guardar(url: &SecretString, usuario: &str) -> Result<bool, String> {
    let nuevo = NuevoAdministrador {
        usuario,
        ..RENOVADO
    };
    let guardado = guardar_administrador(url, nuevo).await;
    guardado.map_err(|error| motivo(&error))
}

// --- Qué borra ---

/// Los de todas las bodegas, los haya creado quien los haya creado. Crear otra cuenta no borra ninguno.
async fn borra_todos_solo_al_renovar(prueba: &Prueba, url: &SecretString) {
    prueba.sembrar_con_vendedor().await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    prueba
        .sembrar_codigo(QUIEN_B, &OTRO_CODIGO, "25 hours")
        .await;
    let antes = prueba.foto().await;

    assert_eq!(guardar(url, "nueva").await, Ok(true));
    assert_eq!(prueba.codigos_guardados().await, ["a|a1|c0", "b|b1|c1"]);

    assert_eq!(guardar(url, "ejemplo").await, Ok(false));
    assert_eq!(prueba.codigos_guardados().await, Vec::<String>::new());
    // Ni el PIN ni las sesiones de nadie cambian: solo ya no sirve el código.
    assert_eq!(prueba.foto().await, antes);
    let base = &prueba.base;
    let con = restablecer(QUIEN_A, &CODIGO, PIN_NUEVO, &[6; 32]);
    let usado = cuando_se_creo(base.crear_pin_con_codigo(con).await.unwrap());
    assert_eq!(usado, None);
    let mia = base.sesion_del_panel(&desde(EJEMPLO).sesion).await;
    assert_eq!(mia.unwrap(), None);
    let otra = base
        .sesion_del_panel(&desde(OTRO_ADMINISTRADOR).sesion)
        .await;
    assert_eq!(otra.unwrap(), Some(OTRO_ADMINISTRADOR));
    let anotado = [
        "nueva|administrador_creado|-|-",
        "ejemplo|administrador_renovado|-|-",
    ];
    assert_eq!(prueba.bitacora_del_panel().await, anotado);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_renovar_borra_todos_los_codigos_y_crear_una_cuenta_ninguno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    borra_todos_solo_al_renovar(&prueba, &prueba.url_de_migra()).await;
}

/// Con la seguridad por fila puesta, a un dueño que no es superusuario el `DELETE` no le daría error:
/// no borraría ninguno.
#[sqlx::test(migrations = false)]
async fn ca_12_renovar_los_borra_sin_un_dueno_superusuario(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.migrar_sin_poder().await;
    borra_todos_solo_al_renovar(&prueba, &prueba.url_de(SIN_PODER)).await;
}

/// Falla al borrar los códigos, o al anotar, que es lo último: no cambia nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_si_renovar_falla_a_la_mitad_no_cambia_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    prueba
        .sql(
            "CREATE FUNCTION no_se_borra() RETURNS trigger LANGUAGE plpgsql
                 AS $$ BEGIN RAISE EXCEPTION 'no se borra'; END $$;
             CREATE TRIGGER no_se_borra BEFORE DELETE ON codigos_de_pin
                 FOR EACH ROW EXECUTE FUNCTION no_se_borra()",
        )
        .await;
    let antes = prueba.foto_entera().await;
    let url = prueba.url_de_migra();
    assert!(guardar(&url, "ejemplo").await.is_err(), "al borrar");
    assert_eq!(prueba.foto_entera().await, antes, "al borrar");

    prueba
        .sql("DROP TRIGGER no_se_borra ON codigos_de_pin")
        .await;
    prueba.llenar("bitacora_admin").await;
    assert!(guardar(&url, "ejemplo").await.is_err(), "al anotar");
    assert_eq!(prueba.foto_entera().await, antes, "al anotar");
}

// --- Las cuatro acciones ---

/// Lo que cambia una bodega desde el panel.
#[derive(Clone, Copy, Debug)]
enum Accion {
    CreaCodigo,
    Libera,
    Activa(Activacion),
    Deshace(Uuid),
}

/// `sí`, `se cerró el panel` u otra cosa, que nunca se espera: `40P01` es un interbloqueo.
async fn hacer(base: Base, desde: DesdeElPanel, bodega: Uuid, accion: Accion) -> String {
    let sale = match accion {
        Accion::CreaCodigo => {
            let creado = base.guardar_codigo_de_pin(desde, bodega, |_| CODIGO).await;
            creado.map(|creado| match creado {
                CodigoCreado::Guardado { .. } => "lista",
                _ => "sin crear",
            })
        }
        Accion::Libera => {
            let liberada = base.liberar_numero(desde, bodega).await;
            liberada.map(|sale| que_paso_al_liberar(&sale))
        }
        Accion::Activa(pago) => {
            let activada = base.activar(desde, bodega, pago).await;
            activada.map(|sale| que_paso(&sale))
        }
        Accion::Deshace(pago) => {
            let deshecha = base.deshacer(desde, bodega, pago).await;
            deshecha.map(|sale| que_paso_al_deshacer(&sale))
        }
    };
    match sale {
        Ok("lista") => "sí".to_owned(),
        Ok(otra) => otra.to_owned(),
        Err(error) if se_cerro_el_panel(&error) => "se cerró el panel".to_owned(),
        Err(error) => motivo(&error),
    }
}

/// Las cuatro, cada una en su bodega nueva, donde se pueden hacer. La que se deshace ya está pagada.
struct Listas {
    hoy: i64,
    van: u128,
}

impl Listas {
    async fn sembrar(prueba: &Prueba) -> Self {
        prueba.sembrar_con_vendedor().await;
        let hoy = prueba.hoy_en_lima().await;
        Self { hoy, van: 0 }
    }

    async fn nueva(&mut self, prueba: &Prueba, cual: usize) -> (Uuid, Accion) {
        self.van += 1;
        let quien = Quien {
            bodega: Uuid::from_u128(0x1_0000 + self.van),
            usuario: Uuid::from_u128(0x2_0000 + self.van),
            dispositivo: DISPOSITIVO,
        };
        prueba
            .sql(&format!(
                "INSERT INTO bodegas (id, nombre) VALUES ('{}', 'Bodega inventada')",
                quien.bodega
            ))
            .await;
        prueba.prueba_hasta(quien.bodega, self.hoy + 16).await;
        let numero = format!("9001{:05}", self.van);
        prueba
            .sembrar_persona(quien.bodega, quien.usuario, &numero, "dueno")
            .await;
        let queda = prueba.mas_meses(self.hoy + 16, 1).await;
        let pago = activacion(0xC1, Negocio, 1, 3000, queda);
        let accion = match cual {
            0 => Accion::CreaCodigo,
            1 => Accion::Libera,
            2 => Accion::Activa(pago),
            _ => {
                activada(&prueba.base, quien.bodega, pago).await;
                Accion::Deshace(pago.id)
            }
        };
        (quien.bodega, accion)
    }
}

impl Prueba {
    /// Lo que la bodega tiene de lo que cambian las cuatro:
    /// `personas activas|filas del libro|códigos|filas de la bitácora del panel`.
    async fn estado(&self, bodega: Uuid) -> String {
        self.texto(&format!(
            "SELECT concat_ws('|',
                 (SELECT count(*) FROM usuarios WHERE bodega_id = '{bodega}' AND activo),
                 (SELECT count(*) FROM pagos_suscripcion WHERE bodega_id = '{bodega}'),
                 (SELECT count(*) FROM codigos_de_pin WHERE bodega_id = '{bodega}'),
                 (SELECT count(*) FROM bitacora_admin WHERE bodega_id = '{bodega}'))"
        ))
        .await
    }

    /// Vuelve a abrir la sesión del panel, y deja un código en B para que se vea que se borra.
    async fn otra_ronda(&self) {
        self.sql("UPDATE sesiones_admin SET cerrada_en = NULL")
            .await;
        self.sembrar_codigo(QUIEN_B, &OTRO_CODIGO, "1 hour").await;
    }
}

/// Cómo queda la bodega si la acción entró y después se renovó, o si no entró. Un código que entró ya no
/// está.
fn debe_quedar(accion: Accion, entro: bool) -> &'static str {
    match (accion, entro) {
        (Accion::CreaCodigo, true) => "1|0|0|1",
        (Accion::Libera, true) => "0|0|0|1",
        (Accion::Activa(_), true) => "1|1|0|1",
        (Accion::Deshace(_), true) => "1|2|0|2",
        (Accion::Deshace(_), false) => "1|1|0|1",
        (_, false) => "1|0|0|0",
    }
}

/// Con la sesión cerrada, porque salió o porque nunca hubo una así, ninguna guarda nada. Con otra
/// abierta, las mismas entran.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_con_la_sesion_cerrada_ninguna_guarda_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let mut listas = Listas::sembrar(&prueba).await;
    let mut cuatro = Vec::new();
    for cual in 0..4 {
        cuatro.push(listas.nueva(&prueba, cual).await);
    }
    let base = &prueba.base;
    let cerrada = desde(EJEMPLO);
    base.salir_del_panel(&cerrada.sesion).await.unwrap();
    let inventada = DesdeElPanel {
        quien: EJEMPLO,
        sesion: [0xEE; 32],
    };
    let antes = prueba.foto_entera().await;
    for (bodega, accion) in &cuatro {
        for con in [cerrada, inventada] {
            let sale = hacer(base.clone(), con, *bodega, *accion).await;
            assert_eq!(sale, "se cerró el panel", "{accion:?}");
            assert_eq!(prueba.foto_entera().await, antes, "{accion:?}");
        }
    }
    let abierta = desde(OTRO_ADMINISTRADOR);
    for (bodega, accion) in cuatro {
        let sale = hacer(base.clone(), abierta, bodega, accion).await;
        assert_eq!(sale, "sí", "{accion:?}");
    }
}

/// Solo ese error quiere decir que se cerró: uno de la base, no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_una_falla_de_la_base_no_es_una_sesion_cerrada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.llenar("bitacora_admin").await;
    let creado = prueba
        .base
        .guardar_codigo_de_pin(desde(EJEMPLO), A, |_| CODIGO);
    let falla = creado.await.unwrap_err();
    assert!(!se_cerro_el_panel(&falla), "{falla:?}");
    for otra in [
        datos::Error::RowNotFound,
        datos::Error::PoolTimedOut,
        datos::Error::Decode("otra cosa".into()),
    ] {
        assert!(!se_cerro_el_panel(&otra), "{otra:?}");
    }
    assert_eq!(prueba.codigos_guardados().await, Vec::<String>::new());
    assert_eq!(prueba.motivos(B).await, ["0b|-"]);
}

// --- Renovar a la vez ---

/// Renueva la cuenta y hace lo otro a la vez, en ese orden. `freno` no deja anotar: la que va primero queda
/// a medias hasta que llega la otra, tarde lo que tarde. Da lo que salió de cada una.
async fn en_ese_orden(
    prueba: &Prueba,
    freno: &mut PgConnection,
    hace: impl Future<Output = String> + Send + 'static,
    entra_antes: bool,
) -> (Result<bool, String>, String) {
    let tomar = AssertSqlSafe("BEGIN; LOCK TABLE bitacora_admin IN SHARE MODE");
    sqlx::raw_sql(tomar).execute(&mut *freno).await.unwrap();
    let url = prueba.url_de_migra();
    let renovar = async move { guardar(&url, "ejemplo").await };
    let (renueva, hace) = if entra_antes {
        let hace = tokio::spawn(hace);
        prueba.hasta_que_espere(&hace, 1).await;
        let renueva = tokio::spawn(renovar);
        prueba.hasta_que_espere(&renueva, 2).await;
        (renueva, hace)
    } else {
        let renueva = tokio::spawn(renovar);
        prueba.hasta_que_espere(&renueva, 1).await;
        let hace = tokio::spawn(hace);
        prueba.hasta_que_espere(&hace, 2).await;
        (renueva, hace)
    };
    assert!(
        !renueva.is_finished() && !hace.is_finished(),
        "no se cruzaron"
    );
    sqlx::raw_sql("COMMIT").execute(freno).await.unwrap();
    (renueva.await.unwrap(), hace.await.unwrap())
}

/// Los dos órdenes. La que va primero queda a medias, sin poder anotar, mientras llega la otra: si la
/// acción va primero, renovar la espera; si va después, ya no entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_renovar_y_cada_accion_en_los_dos_ordenes(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let mut listas = Listas::sembrar(&prueba).await;
    for cual in 0..4 {
        for entra_antes in [true, false] {
            prueba.otra_ronda().await;
            let (bodega, accion) = listas.nueva(&prueba, cual).await;
            let que = format!("{accion:?}, antes: {entra_antes}");
            let mut freno = prueba.directa("mb_migra").await;
            let hace = hacer(prueba.base.clone(), desde(EJEMPLO), bodega, accion);
            let (renueva, hace) = en_ese_orden(&prueba, &mut freno, hace, entra_antes).await;
            freno.close().await.unwrap();
            assert_eq!(renueva, Ok(false), "{que}");
            let debe = if entra_antes {
                "sí"
            } else {
                "se cerró el panel"
            };
            assert_eq!(hace, debe, "{que}");
            let queda = prueba.estado(bodega).await;
            assert_eq!(queda, debe_quedar(accion, entra_antes), "{que}");
            assert_eq!(prueba.codigos_guardados().await, Vec::<String>::new());
        }
    }
}

/// Cien rondas con cada una. En la mitad se cruzan siempre, detenidas a mano y en los dos órdenes: ahí se
/// sabe quién entra. En la otra mitad van sueltas, para lo que pasa entre un paso y otro: la acción sale un
/// poco después que la renovación, que antes tiene que conectarse, y si entró, la siguiente sale más tarde;
/// si no, más temprano. Quién gana esas depende de la máquina, y no se mira; lo que queda, siempre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_cien_rondas_de_renovar_contra_cada_accion(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let mut listas = Listas::sembrar(&prueba).await;
    let url = prueba.url_de_migra();
    let mut freno = prueba.directa("mb_migra").await;
    let mut espera = [Duration::from_millis(5); 4];
    for ronda in 0..100 {
        // `None`: sueltas.
        let entra_antes = [Some(true), None, Some(false), None][ronda % 4];
        for (cual, espera) in espera.iter_mut().enumerate() {
            prueba.otra_ronda().await;
            let (bodega, accion) = listas.nueva(&prueba, cual).await;
            let que = format!("ronda {ronda}: {accion:?}");
            let hace = hacer(prueba.base.clone(), desde(EJEMPLO), bodega, accion);
            let juntas = async {
                match entra_antes {
                    Some(antes) => en_ese_orden(&prueba, &mut freno, hace, antes).await,
                    None => {
                        let hace = async {
                            tokio::time::sleep(*espera).await;
                            hace.await
                        };
                        tokio::join!(guardar(&url, "ejemplo"), hace)
                    }
                }
            };
            // Solo para no quedarse esperando si se traban.
            let plazo = Duration::from_secs(90);
            let salen = tokio::time::timeout(plazo, juntas).await;
            let (renueva, hace) = salen.expect("se trabaron");
            assert_eq!(renueva, Ok(false), "{que}");
            let entro = match hace.as_str() {
                "sí" => true,
                "se cerró el panel" => false,
                otra => panic!("{que}: {otra}"),
            };
            if let Some(antes) = entra_antes {
                assert_eq!(entro, antes, "{que}");
            } else {
                let paso = *espera / 5 + Duration::from_micros(100);
                *espera = if entro {
                    *espera + paso
                } else {
                    espera.saturating_sub(paso)
                };
            }
            let queda = prueba.estado(bodega).await;
            assert_eq!(queda, debe_quedar(accion, entro), "{que}");
            assert_eq!(
                prueba.codigos_guardados().await,
                Vec::<String>::new(),
                "{que}"
            );
        }
    }
    prueba.bitacora_y_libro_cuadran().await;
    // Son 400 bodegas de golpe: sin esto, comprobar los saldos al final tarda mucho más.
    prueba.sql("ANALYZE").await;
}
