//! Agregar un vendedor, darle un código y ver la lista, contra PostgreSQL (spec 023, CA-2, CA-3 y CA-10, en
//! lo que no depende de la ruta). Los valores salen de «Dar un código» y «La lista» de
//! `contrato/valores.md`. Quitarlo está en `base_vendedores_quitar.rs`; lo que pasa a la vez, en
//! `base_vendedores_carreras.rs`. Las historias al azar, en `base_celulares_azar.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, HORA, MINUTO, entrar};
use comun::codigos::{CODIGO, OTRO_CODIGO, crear_codigo, en, restablecer};
use comun::panel::poner_plan;
use comun::vendedores::{
    COMO_MARIA, DE_MARIA, MARIA, PIDE_A, agregar, agregar_con, con_codigo, dar_codigo,
    intentar_agregar, listo, quitado, quitar, sin_acceso, visto,
};
use comun::{
    A, B, CELULAR_A, CELULAR_B, DUENO_A, DUENO_B, HUELLA_A, HUELLA_B, PIN_HASH, PIN_NUEVO, Prueba,
    QUIEN_A, QUIEN_B, alta, celular, preparar,
};
use datos::{
    Apertura, CodigoCreado, Entrada, NuevoPin, PideElDueno, Quien, Restablecido, ResultadoAlta,
    Rol, cambio_el_pin, es_solo_ver, ya_no_puede,
};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const NUEVA: Uuid = Uuid::from_u128(0xC);
const JOSE: Uuid = Uuid::from_u128(0xA3);
const DE_JOSE: &str = "900000003";
/// Uno que ninguna persona sembrada tiene.
const LIBRE: &str = "900000009";

const PIDE_B: PideElDueno<'static> = PideElDueno {
    quien: QUIEN_B,
    sesion: &HUELLA_B,
};

impl Prueba {
    /// A María, que no tenía cuenta, la agrega el dueño de A.
    async fn agregar_a_maria(&self, codigo: &datos::Huella) -> datos::ConCodigo {
        agregar(&self.base, PIDE_A, MARIA, "María", DE_MARIA, codigo).await
    }

    /// Los de A, como los ve su dueño.
    async fn lista(&self) -> Vec<String> {
        let lista = self.base.vendedores(A).await.unwrap();
        lista.vendedores.iter().map(visto).collect()
    }

    /// `cuantos` vendedores con acceso y sin PIN en esa bodega, puestos a mano.
    async fn llenar_de_vendedores(&self, bodega: Uuid, cuantos: u32) {
        for n in 0..cuantos {
            let (id, numero) = (Uuid::from_u128(0xE00 + u128::from(n)), 910_000_000 + n);
            let nombre = format!("Vendedor {n:02}");
            self.sembrar_sin_pin(bodega, id, &nombre, &numero.to_string())
                .await;
        }
    }
}

// --- CA-2: agregar ---

/// «No existe»: queda con acceso y sin PIN, y no cambia nada más.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_agregar_a_maria_la_deja_con_acceso_y_sin_pin(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    let antes = prueba.foto().await;
    let desde = prueba.ahora().await;
    let (maria, vence) = listo(prueba.agregar_a_maria(&CODIGO).await);
    let hasta = prueba.ahora().await;

    assert_eq!(visto(&maria), "a2|María|900000002|por entrar|sí|no");
    assert_eq!(maria.id, MARIA);
    assert_eq!(maria.codigo_vence, Some(vence));
    assert!((desde + DIA..=hasta + DIA + 1).contains(&vence), "{vence}");
    let guardada = ["a2|María|900000002|t|f|f"];
    assert_eq!(prueba.vendedores_guardados(A).await, guardada);
    assert_eq!(prueba.codigos_guardados().await, ["a|a2|c0"]);
    assert_eq!(
        prueba.anotado_en(A).await,
        [format!("a1|0d|vendedor_creado|{MARIA}")]
    );
    // La persona, su nombre y la fila de la bitácora: nada más.
    let mut despues = prueba.foto().await;
    despues.retain(|fila| !antes.contains(fila));
    let nuevas: Vec<_> = despues.iter().map(|f| &f[..8]).collect();
    assert_eq!(nuevas, ["bitacora", "usuarios", "vendedor"]);
    assert_eq!(prueba.vendedores_guardados(B).await, Vec::<String>::new());

    // Sin PIN todavía: es una cuenta, y con nada se entra.
    let cuenta = base.cuenta(&celular(DE_MARIA)).await.unwrap().unwrap();
    assert_eq!((cuenta.bodega, cuenta.usuario), (A, MARIA));
    assert_eq!((cuenta.pin_hash, cuenta.rol), (None, Rol::Vendedor));
    for pin in ["", PIN_HASH] {
        let entro = entrar(base, COMO_MARIA, pin, &[2; 32]).await.unwrap();
        assert!(!entro, "entró con «{pin}»");
    }
    let del_dueno = base.cuenta(&celular(CELULAR_A)).await.unwrap().unwrap();
    assert_eq!(del_dueno.rol, Rol::Dueno);
    assert_eq!(del_dueno.pin_hash.as_deref(), Some(PIN_HASH));

    // Con el código crea su PIN y ya está adentro.
    let con = restablecer(COMO_MARIA, &CODIGO, PIN_NUEVO, &[2; 32]);
    let usado = base.crear_pin_con_codigo(con).await.unwrap();
    assert!(matches!(usado, Restablecido::Listo { .. }), "{usado:?}");
    assert_eq!(base.sesion(&[2; 32]).await.unwrap(), Some(COMO_MARIA));
    assert_eq!(
        prueba.lista().await,
        ["a2|María|900000002|con acceso|no|sí"]
    );
    // La del dueño, en ese mismo celular, sigue.
    assert_eq!(base.sesion(&HUELLA_A).await.unwrap(), Some(QUIEN_A));
}

/// «El mismo `id`, con los mismos datos y con acceso»: se perdió la respuesta. Queda una sola, y el código
/// de antes no sirve. El nombre se compara ya limpio.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_repetirlo_no_agrega_otra_y_cambia_el_codigo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    listo(prueba.agregar_a_maria(&CODIGO).await);
    prueba.sembrar_codigo(COMO_MARIA, &CODIGO, "23 hours").await;
    let ahora = prueba.ahora().await;
    let otra_vez = agregar(base, PIDE_A, MARIA, "  María ", DE_MARIA, &OTRO_CODIGO).await;
    let (maria, vence) = listo(otra_vez);
    assert!(vence >= ahora + DIA, "heredó la hora del anterior");
    assert_eq!(visto(&maria), "a2|María|900000002|por entrar|sí|no");
    let guardada = ["a2|María|900000002|t|f|f"];
    assert_eq!(prueba.vendedores_guardados(A).await, guardada);
    assert_eq!(prueba.codigos_guardados().await, ["a|a2|c1"]);
    for (codigo, sirve) in [(CODIGO, false), (OTRO_CODIGO, true)] {
        let mirado = base.codigo_de_pin_sirve(A, MARIA, &codigo).await.unwrap();
        assert_eq!(mirado, sirve);
    }
    // Se creó una vez; la segunda fue otro código.
    assert_eq!(
        prueba.anotado_en(A).await,
        [
            format!("a1|0d|vendedor_creado|{MARIA}"),
            format!("a1|0d|vendedor_con_codigo|{MARIA}"),
        ]
    );
    // Y si ya había creado su PIN, lo conserva.
    let con = restablecer(COMO_MARIA, &OTRO_CODIGO, PIN_NUEVO, &[2; 32]);
    base.crear_pin_con_codigo(con).await.unwrap();
    let (maria, _) = listo(prueba.agregar_a_maria(&CODIGO).await);
    assert_eq!(visto(&maria), "a2|María|900000002|con acceso|sí|sí");
    assert_eq!(prueba.hash_de(COMO_MARIA).await, PIN_NUEVO);
    assert_eq!(base.sesion(&[2; 32]).await.unwrap(), Some(COMO_MARIA));
}

/// «El mismo `id`, con otros datos o sin acceso»: 409, sin cambiar nada. También con el del dueño.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_un_identificador_que_ya_es_de_otros_datos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    let antes = prueba.foto_entera().await;
    for (que, id, nombre, numero) in [
        ("otro nombre", MARIA, "Mario", DE_MARIA),
        ("otra mayúscula", MARIA, "MARÍA", DE_MARIA),
        ("otro número", MARIA, "María", LIBRE),
        ("el del dueño", DUENO_A, "Dueño", CELULAR_A),
        ("el del dueño, con otro número", DUENO_A, "María", LIBRE),
    ] {
        let sale = agregar(base, PIDE_A, id, nombre, numero, &CODIGO).await;
        assert_eq!(con_codigo(&sale), "ya guardado", "{que}");
        assert_eq!(prueba.foto_entera().await, antes, "{que}");
    }
    for por_plan in [false, true] {
        prueba.sin_acceso_a_mano(MARIA, por_plan).await;
        let antes = prueba.foto_entera().await;
        let sale = prueba.agregar_a_maria(&CODIGO).await;
        assert_eq!(con_codigo(&sale), "ya guardado", "por el plan: {por_plan}");
        assert_eq!(prueba.foto_entera().await, antes);
    }
}

/// El `id` lo crea el celular: que en B haya alguien con el mismo no estorba ni lo toca.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_mismo_identificador_en_otra_bodega_es_otra_persona(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba.sembrar_sin_pin(B, MARIA, "Mariela", DE_JOSE).await;
    let de_b = prueba.vendedores_guardados(B).await;
    let (maria, _) = listo(prueba.agregar_a_maria(&CODIGO).await);
    assert_eq!(visto(&maria), "a2|María|900000002|por entrar|sí|no");
    assert_eq!(prueba.vendedores_guardados(B).await, de_b);
    assert_eq!(prueba.codigos_guardados().await, ["a|a2|c0"]);
    quitado(quitar(&prueba.base, PIDE_A, MARIA).await);
    assert_eq!(prueba.vendedores_guardados(B).await, de_b);
}

// --- CA-2: dar un código ---

/// «Con acceso»: queda igual. Su PIN y sus celulares valen hasta que use el código; al usarlo, salen.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_con_un_codigo_nuevo_sigue_todo_hasta_usarlo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    prueba
        .abrir_a_mano(en(COMO_MARIA, 1), 1, None, DIA, HORA)
        .await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    let antes = prueba.foto().await;
    let ahora = prueba.ahora().await;
    let (maria, vence) = listo(dar_codigo(base, PIDE_A, MARIA, &OTRO_CODIGO).await);
    assert_eq!(visto(&maria), "a2|María|900000002|con acceso|sí|sí");
    assert!(vence >= ahora + DIA, "{vence}");
    let mut despues = prueba.foto().await;
    despues.retain(|fila| !antes.contains(fila));
    assert_eq!(despues.len(), 1, "solo su fila en la bitácora: {despues:?}");
    let anotado = [format!("a1|0d|vendedor_con_codigo|{MARIA}")];
    assert_eq!(prueba.anotado_en(A).await, anotado);
    // El del dueño no se toca.
    assert_eq!(prueba.codigos_guardados().await, ["a|a1|c0", "a|a2|c1"]);
    let sesion = base.sesion(&[1; 32]).await.unwrap();
    assert_eq!(sesion, Some(en(COMO_MARIA, 1)));
    let entro = entrar(base, en(COMO_MARIA, 2), PIN_HASH, &[2; 32]).await;
    assert!(entro.unwrap(), "su PIN de antes ya no sirvió");

    let con = restablecer(en(COMO_MARIA, 3), &OTRO_CODIGO, PIN_NUEVO, &[3; 32]);
    let usado = base.crear_pin_con_codigo(con).await.unwrap();
    assert!(matches!(usado, Restablecido::Listo { .. }), "{usado:?}");
    let quedan = [
        "01|pin_restablecido|f|f",
        "02|pin_restablecido|f|f",
        "03|-|f|t",
        "0a|-|f|t",
    ];
    assert_eq!(prueba.como_quedaron().await, quedan);
    assert_eq!(prueba.codigos_guardados().await, ["a|a1|c0"]);
    let entro = entrar(base, en(COMO_MARIA, 2), PIN_HASH, &[4; 32]).await;
    assert!(!entro.unwrap(), "su PIN de antes todavía sirve");
}

/// «Sin acceso»: vuelve a tenerlo, y puede entrar con su PIN de antes sin usar el código.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_sin_acceso_un_codigo_se_lo_devuelve(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    for (n, por_plan) in [(1, false), (2, true)] {
        prueba.sin_acceso_a_mano(MARIA, por_plan).await;
        let entro = entrar(base, COMO_MARIA, PIN_HASH, &[n; 32]).await.unwrap();
        assert!(!entro, "entró sin acceso");
        let (maria, _) = listo(dar_codigo(base, PIDE_A, MARIA, &[n; 32]).await);
        assert!(visto(&maria).starts_with("a2|María|900000002|con acceso|sí|"));
        let guardada = ["a2|María|900000002|t|f|t"];
        assert_eq!(prueba.vendedores_guardados(A).await, guardada);
        let entro = entrar(base, COMO_MARIA, PIN_HASH, &[n; 32]).await.unwrap();
        assert!(entro, "por el plan: {por_plan}");
        // Entrar con el PIN de antes no gasta el código.
        let sirve = base.codigo_de_pin_sirve(A, MARIA, &[n; 32]).await;
        assert!(sirve.unwrap());
    }
    // A quien nunca creó su PIN también, y sigue sin él.
    prueba.sembrar_sin_pin(A, JOSE, "José", DE_JOSE).await;
    prueba.sin_acceso_a_mano(JOSE, false).await;
    let (jose, _) = listo(dar_codigo(base, PIDE_A, JOSE, &CODIGO).await);
    assert_eq!(visto(&jose), "a3|José|900000003|por entrar|sí|no");
}

/// «El `id` del dueño, o de otra bodega»: 404 al dar un código y al quitar. Y uno que no es de nadie.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_quien_no_es_un_vendedor_de_la_bodega_no_existe(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    prueba.sembrar_sin_pin(B, JOSE, "José", DE_JOSE).await;
    let antes = prueba.foto_entera().await;
    for (que, id) in [
        ("el dueño", DUENO_A),
        ("el dueño de B", DUENO_B),
        ("un vendedor de B", JOSE),
        ("nadie", Uuid::from_u128(0x404)),
    ] {
        let sale = dar_codigo(&prueba.base, PIDE_A, id, &CODIGO).await;
        assert_eq!(con_codigo(&sale), "no existe", "{que}");
        let sale = quitar(&prueba.base, PIDE_A, id).await;
        assert_eq!(sin_acceso(&sale), "no existe", "{que}");
    }
    assert_eq!(prueba.foto_entera().await, antes);
}

/// «Básico»: ni agregar ni devolver el acceso, y eso se dice antes que «ya guardado». No cambia nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_en_basico_nadie_recibe_acceso(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    prueba.sql(&poner_plan("basico", Some(A))).await;
    for por_plan in [false, true] {
        prueba.sin_acceso_a_mano(MARIA, por_plan).await;
        let antes = prueba.foto_entera().await;
        let sale = agregar(base, PIDE_A, JOSE, "José", DE_JOSE, &CODIGO).await;
        assert_eq!(con_codigo(&sale), "sin vendedores");
        // El `id` de María, con sus datos y con otros.
        for nombre in ["María", "Mario"] {
            let sale = agregar(base, PIDE_A, MARIA, nombre, DE_MARIA, &CODIGO).await;
            assert_eq!(con_codigo(&sale), "sin vendedores", "{nombre}");
        }
        let sale = dar_codigo(base, PIDE_A, MARIA, &CODIGO).await;
        assert_eq!(con_codigo(&sale), "sin vendedores");
        assert_eq!(prueba.foto_entera().await, antes);
    }
    assert_eq!(base.vendedores(A).await.unwrap().tope, 0);
    // El plan es el de cada una: B sigue en Negocio.
    listo(agregar(base, PIDE_B, JOSE, "José", DE_JOSE, &CODIGO).await);
    assert_eq!(base.vendedores(B).await.unwrap().tope, 10);
}

/// «Solo ver»: nadie recibe un acceso nuevo; a quien ya lo tiene, sí se le da un código, y se quita. Va
/// después de saber quién es y antes que el tope y el número: con uno ajeno responde lo mismo que con uno
/// libre, y así no sirve para averiguar cuáles tienen cuenta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_en_solo_ver_no_se_da_un_acceso_nuevo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    prueba.sembrar_sin_pin(A, JOSE, "José", DE_JOSE).await;
    prueba.sin_acceso_a_mano(JOSE, false).await;
    // Uno que se soltaría si se pudiera agregar: tampoco se toca.
    let ocupa = Uuid::from_u128(0xB3);
    prueba.sembrar_sin_pin(B, ocupa, "Rosa", LIBRE).await;
    prueba.vencer(A, prueba.ahora().await - HORA).await;
    let antes = prueba.foto_entera().await;
    let nueva = Uuid::from_u128(0xA4);
    for (que, sale, debe) in [
        (
            "agregar",
            agregar(base, PIDE_A, nueva, "Ana", LIBRE, &CODIGO).await,
            "solo ver",
        ),
        (
            "devolver",
            dar_codigo(base, PIDE_A, JOSE, &CODIGO).await,
            "solo ver",
        ),
        (
            "agregar con un número ajeno",
            agregar(base, PIDE_A, nueva, "Ana", CELULAR_B, &CODIGO).await,
            "solo ver",
        ),
        (
            "agregar con el identificador de José",
            agregar(base, PIDE_A, JOSE, "Ana", LIBRE, &CODIGO).await,
            "ya guardado",
        ),
        (
            "devolver a nadie",
            dar_codigo(base, PIDE_A, nueva, &CODIGO).await,
            "no existe",
        ),
    ] {
        assert_eq!(con_codigo(&sale), debe, "{que}");
    }
    assert_eq!(prueba.foto_entera().await, antes);

    let (maria, _) = listo(dar_codigo(base, PIDE_A, MARIA, &CODIGO).await);
    assert_eq!(visto(&maria), "a2|María|900000002|con acceso|sí|no");
    // Repetir su `PUT` da otro código: ya tenía acceso.
    let (maria, _) = listo(prueba.agregar_a_maria(&OTRO_CODIGO).await);
    assert_eq!(visto(&maria), "a2|María|900000002|con acceso|sí|no");
    assert_eq!(prueba.codigos_guardados().await, ["a|a2|c1"]);
    let maria = quitado(quitar(base, PIDE_A, MARIA).await);
    assert_eq!(visto(&maria), "a2|María|900000002|sin acceso|no|no");
}

/// Lleno y en «Solo ver» a la vez: se dice «Solo ver», al agregar y al devolver.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_en_solo_ver_no_se_dice_que_esta_lleno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    prueba.sin_acceso_a_mano(MARIA, false).await;
    prueba.llenar_de_vendedores(A, 10).await;
    let probar = async |debe: &str| {
        let antes = prueba.foto_entera().await;
        let sale = agregar(base, PIDE_A, JOSE, "José", DE_JOSE, &CODIGO).await;
        assert_eq!(con_codigo(&sale), debe);
        let sale = dar_codigo(base, PIDE_A, MARIA, &CODIGO).await;
        assert_eq!(con_codigo(&sale), debe);
        assert_eq!(prueba.foto_entera().await, antes);
    };
    probar("lleno").await;
    prueba.vencer(A, prueba.ahora().await - HORA).await;
    probar("solo ver").await;
}

/// El dueño cambió su PIN después de que se comparó: con el de antes nadie recibe acceso ni otro código, ni
/// se entera de quién existe. La sesión va antes que el PIN. Quitar no lo pide.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_con_el_pin_de_antes_no_se_da_acceso(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    prueba.sembrar_sin_pin(A, JOSE, "José", DE_JOSE).await;
    prueba.sin_acceso_a_mano(JOSE, false).await;
    let nueva = Uuid::from_u128(0xA4);
    let cambio = NuevoPin {
        quien: QUIEN_A,
        sesion: &HUELLA_A,
        anterior: PIN_HASH,
        nuevo: PIN_NUEVO,
    };
    assert!(base.cambiar_pin(cambio).await.unwrap());
    let antes = prueba.foto_entera().await;
    // El PIN de María es el mismo que tenía el dueño: tiene que ser el de quien lo pide.
    assert_eq!(prueba.hash_de(COMO_MARIA).await, PIN_HASH);
    for pin in [PIN_HASH, ""] {
        let pide = PIDE_A.con_su_pin(pin);
        let mut salen = Vec::new();
        for (id, nombre, numero) in [
            (nueva, "Ana", LIBRE),
            (nueva, "Ana", CELULAR_B),
            (MARIA, "María", DE_MARIA),
            (JOSE, "José", DE_JOSE),
        ] {
            salen.push(agregar_con(base, pide, id, nombre, numero, &CODIGO).await);
            salen.push(base.dar_codigo(pide, id, &CODIGO).await);
        }
        for (n, sale) in salen.into_iter().enumerate() {
            let error = sale.map(|sale| con_codigo(&sale)).unwrap_err();
            assert!(cambio_el_pin(&error), "{n}: {error:?}");
            assert_eq!(ya_no_puede(&error), None);
            assert!(!es_solo_ver(&error));
        }
    }
    assert_eq!(prueba.foto_entera().await, antes);
    assert!(!cambio_el_pin(&datos::Error::RowNotFound));
    // Sin su sesión no se le dice ni eso.
    let cerrada = PideElDueno {
        sesion: &[9; 32],
        ..PIDE_A
    };
    let sale = base.dar_codigo(cerrada.con_su_pin(PIN_HASH), MARIA, &CODIGO);
    assert_eq!(con_codigo(&sale.await.unwrap()), "sesión cerrada");

    let pide = PIDE_A.con_su_pin(PIN_NUEVO);
    listo(base.dar_codigo(pide, JOSE, &CODIGO).await.unwrap());
    listo(
        agregar_con(base, pide, nueva, "Ana", LIBRE, &CODIGO)
            .await
            .unwrap(),
    );
    quitado(quitar(base, PIDE_A, MARIA).await);
}

/// Quien pide tiene que seguir siendo el dueño, con esa misma sesión abierta: se mira antes que nada, y no
/// cambia nada. La de un vendedor no sirve aunque alguien la mande como si fuera del dueño.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_sin_la_sesion_del_dueno_no_se_hace_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    for (quien, n, usado) in [
        (en(QUIEN_A, 1), 1, HORA),
        (en(QUIEN_A, 2), 2, 91 * DIA),
        (en(COMO_MARIA, 3), 3, HORA),
    ] {
        prueba.abrir_a_mano(quien, n, None, 100 * DIA, usado).await;
    }
    prueba.cerrar_en(1, "salir", prueba.ahora().await).await;
    let antes = prueba.foto_entera().await;
    let (cerrada, vencida, de_maria) = ([1; 32], [2; 32], [3; 32]);
    for (que, quien, sesion) in [
        ("cerrada", en(QUIEN_A, 1), &cerrada),
        ("vencida", en(QUIEN_A, 2), &vencida),
        ("de María", en(COMO_MARIA, 3), &de_maria),
        ("de María, como dueño", en(QUIEN_A, 3), &de_maria),
        ("del dueño de B", QUIEN_A, &HUELLA_B),
        ("de nadie", QUIEN_A, &[9; 32]),
    ] {
        let pide = PideElDueno { quien, sesion };
        // Con uno que existe y con uno que no: la sesión va primero.
        for id in [MARIA, Uuid::from_u128(0x404)] {
            let sale = agregar(base, pide, id, "María", DE_MARIA, &CODIGO).await;
            assert_eq!(con_codigo(&sale), "sesión cerrada", "{que}");
            let sale = dar_codigo(base, pide, id, &CODIGO).await;
            assert_eq!(con_codigo(&sale), "sesión cerrada", "{que}");
            let sale = quitar(base, pide, id).await;
            assert_eq!(sin_acceso(&sale), "sesión cerrada", "{que}");
        }
    }
    assert_eq!(prueba.foto_entera().await, antes);
}

/// Todo o nada: sin poder anotarlo, no se agrega, no se devuelve y no se cambia el código.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_sin_su_fila_no_se_guarda_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    prueba.sembrar_codigo(COMO_MARIA, &CODIGO, "1 hour").await;
    prueba.sembrar_sin_pin(A, JOSE, "José", DE_JOSE).await;
    prueba.sin_acceso_a_mano(JOSE, true).await;
    // Al agregar a Ana se soltaría el número de Rosa.
    let ocupa = Uuid::from_u128(0xB3);
    prueba.sembrar_sin_pin(B, ocupa, "Rosa", LIBRE).await;
    prueba.llenar("bitacora").await;
    let antes = prueba.foto_entera().await;
    let ana = Uuid::from_u128(0xA4);
    let agregada = intentar_agregar(base, PIDE_A, ana, "Ana", LIBRE, &OTRO_CODIGO).await;
    assert!(agregada.is_err(), "agregar no avisó");
    for id in [MARIA, JOSE] {
        let dado = base
            .dar_codigo(PIDE_A.con_su_pin(PIN_HASH), id, &OTRO_CODIGO)
            .await;
        assert!(dado.is_err(), "dar un código no avisó");
    }
    assert_eq!(prueba.foto_entera().await, antes);
}

// --- CA-3: el número ---

/// Con cuenta en otra bodega: 409 en las tres puertas. Libre apenas se lo quitan ahí.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_un_numero_con_cuenta_en_otra_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    // Alguien de B tuvo ese número y ya no: el que cuenta es el de María, que está en A y tiene PIN.
    let en_b = Uuid::from_u128(0xB2);
    prueba.sin_acceso_a_mano(MARIA, false).await;
    prueba.sembrar_persona(B, en_b, DE_MARIA, "vendedor").await;
    prueba.con_nombre(en_b, "María").await;
    prueba.sin_acceso_a_mano(en_b, false).await;
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = true WHERE id = '{MARIA}'"
        ))
        .await;
    let antes = prueba.foto_entera().await;
    let otra = Uuid::from_u128(0xB4);
    for (que, sale) in [
        (
            "agregar",
            agregar(base, PIDE_B, otra, "Ana", DE_MARIA, &CODIGO).await,
        ),
        ("devolver", dar_codigo(base, PIDE_B, en_b, &CODIGO).await),
        (
            "agregar con el del dueño de A",
            agregar(base, PIDE_B, otra, "Ana", CELULAR_A, &CODIGO).await,
        ),
        (
            "agregar con el propio",
            agregar(base, PIDE_B, otra, "Ana", CELULAR_B, &CODIGO).await,
        ),
    ] {
        assert_eq!(con_codigo(&sale), "número ajeno", "{que}");
    }
    let registro = alta(base, NUEVA, "Bodega inventada C", DE_MARIA, [0xC; 32]).await;
    assert_eq!(registro.unwrap(), ResultadoAlta::YaExiste);
    assert_eq!(prueba.foto_entera().await, antes);

    quitado(quitar(base, PIDE_A, MARIA).await);
    let (en_la_b, _) = listo(dar_codigo(base, PIDE_B, en_b, &CODIGO).await);
    assert_eq!(visto(&en_la_b), "b2|María|900000002|con acceso|sí|no");
    // Y ahora es en A donde no se le puede devolver.
    let sale = dar_codigo(base, PIDE_A, MARIA, &CODIGO).await;
    assert_eq!(con_codigo(&sale), "número ajeno");
    // Otra vez libre: María registra su propia bodega con él.
    quitado(quitar(base, PIDE_B, en_b).await);
    let registro = alta(base, NUEVA, "Bodega inventada C", DE_MARIA, [0xC; 32]).await;
    assert_eq!(registro.unwrap(), ResultadoAlta::Creada);
    let cuenta = base.cuenta(&celular(DE_MARIA)).await.unwrap().unwrap();
    assert_eq!((cuenta.bodega, cuenta.rol), (NUEVA, Rol::Dueno));
}

/// «Un número ocupado por error»: quien nunca creó su PIN y no tiene un código vivo pierde el lugar, tanto
/// si otro se registra como si lo agregan en otra bodega. Con un código vivo, o con PIN, no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_un_codigo_que_vencio_sin_usarse_suelta_el_numero(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let base = &prueba.base;
    let ocupa = Quien {
        usuario: Uuid::from_u128(0xB2),
        ..QUIEN_B
    };
    let id = ocupa.usuario;
    for registra in [true, false] {
        for (que, con_pin, codigo, lo_suelta) in [
            (
                "código de hace 23 horas y 50 minutos",
                false,
                Some("23 hours 50 minutes"),
                false,
            ),
            ("código de hace 24 horas", false, Some("24 hours"), true),
            ("sin código: se renovó al administrador", false, None, true),
            ("código vencido y con PIN", true, Some("30 days"), false),
            ("con PIN y sin código", true, None, false),
        ] {
            let que = format!("{que}, registra: {registra}");
            prueba
                .sql(&format!(
                    "DELETE FROM bodegas WHERE id = '{NUEVA}';
                     DELETE FROM usuarios WHERE rol = 'vendedor'"
                ))
                .await;
            prueba.sembrar_sin_pin(B, id, "Rosa", DE_MARIA).await;
            if con_pin {
                prueba
                    .sql(&format!(
                        "UPDATE usuarios SET pin_hash = '{PIN_HASH}' WHERE id = '{id}'"
                    ))
                    .await;
            }
            if let Some(hace) = codigo {
                prueba.sembrar_codigo(ocupa, &OTRO_CODIGO, hace).await;
            }
            let antes = prueba.foto_entera().await;
            let entra = if registra {
                let nueva = alta(base, NUEVA, "Bodega inventada C", DE_MARIA, [0xC; 32]).await;
                nueva.unwrap() == ResultadoAlta::Creada
            } else {
                let sale = prueba.agregar_a_maria(&CODIGO).await;
                let sale = con_codigo(&sale);
                assert!(["listo", "número ajeno"].contains(&sale), "{que}: {sale}");
                sale == "listo"
            };
            assert_eq!(entra, lo_suelta, "{que}");
            if lo_suelta {
                let queda = ["b2|Rosa|900000002|f|f|f"];
                assert_eq!(prueba.vendedores_guardados(B).await, queda, "{que}");
                let en_b = base.vendedores(B).await.unwrap();
                let rosa = visto(&en_b.vendedores[0]);
                assert_eq!(rosa, "b2|Rosa|900000002|sin acceso|no|no", "{que}");
                let de = base.cuenta(&celular(DE_MARIA)).await.unwrap().unwrap();
                assert_eq!(de.bodega, if registra { NUEVA } else { A }, "{que}");
            } else {
                assert_eq!(prueba.foto_entera().await, antes, "{que}");
            }
        }
    }
}

/// También se suelta en la misma bodega, al agregarlo con otro `id`; y al devolverle el acceso a quien lo
/// tenía, esté ocupado ahí o en otra. Con un código vivo o con PIN, no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_tambien_se_suelta_en_la_misma_bodega_y_al_devolver(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    let ocupa = Uuid::from_u128(0xE7);
    for (devuelve, bodega) in [(false, A), (true, A), (true, B)] {
        for (sigue, lo_suelta) in [("nada", true), ("código vivo", false), ("PIN", false)] {
            let que = format!("{sigue}, devuelve: {devuelve}, en {bodega}");
            prueba
                .sql(&format!(
                    "DELETE FROM usuarios WHERE id IN ('{ocupa}', '{JOSE}');
                     UPDATE usuarios SET activo = false WHERE id = '{MARIA}'"
                ))
                .await;
            prueba.ocupar(bodega, ocupa, DE_MARIA).await;
            let cambio = match sigue {
                "nada" => "SELECT 1".to_owned(),
                "PIN" => {
                    format!("UPDATE usuarios SET pin_hash = '{PIN_HASH}' WHERE id = '{ocupa}'")
                }
                _ => format!(
                    "UPDATE codigos_de_pin SET creado_en = now() WHERE usuario_id = '{ocupa}'"
                ),
            };
            prueba.sql(&cambio).await;
            let antes = prueba.foto_entera().await;
            let quien = if devuelve { MARIA } else { JOSE };
            let sale = if devuelve {
                dar_codigo(base, PIDE_A, MARIA, &CODIGO).await
            } else {
                agregar(base, PIDE_A, JOSE, "José", DE_MARIA, &CODIGO).await
            };
            if !lo_suelta {
                assert_eq!(con_codigo(&sale), "número ajeno", "{que}");
                assert_eq!(prueba.foto_entera().await, antes, "{que}");
                continue;
            }
            listo(sale);
            let cuenta = base.cuenta(&celular(DE_MARIA)).await.unwrap().unwrap();
            assert_eq!((cuenta.bodega, cuenta.usuario), (A, quien), "{que}");
            let vendedores = base.vendedores(bodega).await.unwrap().vendedores;
            let rosa = vendedores.iter().find(|v| v.id == ocupa).unwrap();
            assert_eq!(visto(rosa), "e7|Rosa|900000002|sin acceso|no|no", "{que}");
        }
    }
}

/// Si el registro no se puede por otra cosa, tampoco se suelta el número: todo o nada.
/// Pasa antes de B1 porque todavía nada suelta un número: cuida que después no quede a medias.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_un_registro_que_no_sale_no_suelta_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let ocupa = Uuid::from_u128(0xB2);
    prueba.sembrar_sin_pin(B, ocupa, "Rosa", DE_MARIA).await;
    let antes = prueba.foto_entera().await;
    let repetida = alta(&prueba.base, A, "Bodega inventada", DE_MARIA, [0xC; 32]).await;
    assert_eq!(repetida.unwrap(), ResultadoAlta::YaExiste);
    assert_eq!(prueba.foto_entera().await, antes);
}

// --- CA-10: los topes ---

/// El 11 no entra, ni nuevo ni de vuelta. Cuentan los que tienen acceso, hayan creado su PIN o no, y solo
/// los de esa bodega.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_el_vendedor_once_no_entra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    // Nueve más y uno sin acceso, que no cuenta.
    prueba.llenar_de_vendedores(A, 8).await;
    prueba.sembrar_sin_pin(A, JOSE, "José", DE_JOSE).await;
    prueba.sin_acceso_a_mano(JOSE, false).await;
    let ana = Uuid::from_u128(0xA4);
    listo(agregar(base, PIDE_A, ana, "Ana", LIBRE, &CODIGO).await);

    let antes = prueba.foto_entera().await;
    let once = Uuid::from_u128(0xA5);
    let sale = agregar(base, PIDE_A, once, "Luis", "900000011", &CODIGO).await;
    assert_eq!(con_codigo(&sale), "lleno");
    let sale = dar_codigo(base, PIDE_A, JOSE, &CODIGO).await;
    assert_eq!(con_codigo(&sale), "lleno");
    assert_eq!(prueba.foto_entera().await, antes);
    let lista = base.vendedores(A).await.unwrap();
    assert_eq!((lista.vendedores.len(), lista.tope), (11, 10));

    // A uno de los diez sí, y repetir el que ya entró también.
    listo(dar_codigo(base, PIDE_A, MARIA, &CODIGO).await);
    listo(agregar(base, PIDE_A, ana, "Ana", LIBRE, &CODIGO).await);
    // B tiene los suyos.
    listo(agregar(base, PIDE_B, once, "Luis", "900000011", &CODIGO).await);
    quitado(quitar(base, PIDE_B, once).await);
    // Al quitar a una hay lugar para uno.
    quitado(quitar(base, PIDE_A, MARIA).await);
    listo(dar_codigo(base, PIDE_A, JOSE, &CODIGO).await);
    let sale = agregar(base, PIDE_A, once, "Luis", "900000011", &CODIGO).await;
    assert_eq!(con_codigo(&sale), "lleno");
}

/// Con cinco celulares abiertos, María recibe «no hay lugar» y conserva su código. Apenas se cierra uno,
/// el mismo código sirve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_con_cinco_celulares_abiertos_conserva_su_codigo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    prueba.sembrar_persona(A, JOSE, DE_JOSE, "vendedor").await;
    let jose = Quien {
        usuario: JOSE,
        ..QUIEN_A
    };
    // El del dueño ya está; con estos son cinco. En uno hay dos personas, y otro venció.
    for (quien, n, usado) in [
        (en(QUIEN_A, 1), 1, HORA),
        (en(jose, 1), 2, HORA),
        (en(jose, 2), 3, HORA),
        (en(jose, 3), 4, MINUTO),
        (en(jose, 4), 5, HORA),
        (en(jose, 5), 6, 91 * DIA),
    ] {
        prueba.abrir_a_mano(quien, n, None, 100 * DIA, usado).await;
    }
    prueba.sembrar_codigo(COMO_MARIA, &CODIGO, "1 hour").await;
    let antes = prueba.foto_entera().await;
    let con = restablecer(en(COMO_MARIA, 9), &CODIGO, PIN_NUEVO, &[9; 32]);
    let usado = base.crear_pin_con_codigo(con).await.unwrap();
    assert_eq!(usado, Restablecido::Llena);
    assert_eq!(prueba.foto_entera().await, antes);
    // Al ingresar con su PIN tampoco hay lugar, y no se le dice quiénes son.
    let entrada = Entrada {
        quien: en(COMO_MARIA, 9),
        pin_hash: PIN_HASH,
        huella: &[9; 32],
        modelo: None,
        cerrar: None,
        cerrar_los_demas: false,
    };
    let llena = base.abrir_sesion(entrada).await.unwrap();
    assert_eq!(llena, Apertura::Llena(vec![]));

    base.cerrar_sesion(&[3; 32], "salir").await.unwrap();
    let usado = base.crear_pin_con_codigo(con).await.unwrap();
    assert!(matches!(usado, Restablecido::Listo { .. }), "{usado:?}");
    assert_eq!(base.sesion(&[9; 32]).await.unwrap(), Some(con.quien));
    assert_eq!(prueba.codigos_guardados().await, Vec::<String>::new());
}

/// No ocupa un lugar más si ese celular ya estaba abierto, o si uno de los cinco era suyo: al usar el
/// código se cierran los que tenía. Pasa antes de B1 porque nadie mira el tope: cuida que no se mire de más.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_si_no_ocupa_otro_lugar_si_entra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    for (caso, de_quien, donde) in [
        ("en uno de los cinco", QUIEN_A, 4),
        ("uno de los cinco era suyo", COMO_MARIA, 9),
    ] {
        prueba
            .sql(&format!("DELETE FROM sesiones WHERE bodega_id = '{A}'"))
            .await;
        for n in 1..=4 {
            prueba
                .abrir_a_mano(en(QUIEN_A, n), n, None, DIA, HORA)
                .await;
        }
        prueba
            .abrir_a_mano(en(de_quien, 5), 5, None, DIA, HORA)
            .await;
        prueba.sembrar_codigo(COMO_MARIA, &CODIGO, "1 hour").await;
        let con = restablecer(en(COMO_MARIA, donde), &CODIGO, PIN_NUEVO, &[9; 32]);
        let usado = base.crear_pin_con_codigo(con).await.unwrap();
        assert!(matches!(usado, Restablecido::Listo { .. }), "{caso}");
        assert_eq!(prueba.celulares_sin_cerrar().await.len(), 5, "{caso}");
    }
}

/// Con más de cinco abiertos, de antes del tope, también se puede mientras no queden más que los que había.
/// Al que no tenía ninguno se le dice que no hay lugar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_con_mas_de_cinco_entra_si_no_se_empeora(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    // Siempre hay seis: del 1 al 5, del dueño; el 6, de quien se diga.
    for (caso, del_seis, donde, entra) in [
        ("en el que ya tenía", COMO_MARIA, 6, true),
        ("cambia el suyo por otro", COMO_MARIA, 9, true),
        ("no tenía, y es uno de los seis", QUIEN_A, 6, true),
        ("no tenía, y es otro", QUIEN_A, 9, false),
    ] {
        prueba
            .sql(&format!("DELETE FROM sesiones WHERE bodega_id = '{A}'"))
            .await;
        for n in 1..=5 {
            prueba
                .abrir_a_mano(en(QUIEN_A, n), n, None, DIA, HORA)
                .await;
        }
        prueba
            .abrir_a_mano(en(del_seis, 6), 6, None, DIA, HORA)
            .await;
        prueba.sembrar_codigo(COMO_MARIA, &CODIGO, "1 hour").await;
        let con = restablecer(en(COMO_MARIA, donde), &CODIGO, PIN_NUEVO, &[9; 32]);
        let usado = base.crear_pin_con_codigo(con).await.unwrap();
        if entra {
            assert!(
                matches!(usado, Restablecido::Listo { .. }),
                "{caso}: {usado:?}"
            );
        } else {
            assert_eq!(usado, Restablecido::Llena, "{caso}");
        }
        let suya = entra.then_some(con.quien);
        assert_eq!(base.sesion(&[9; 32]).await.unwrap(), suya, "{caso}");
        assert_eq!(prueba.celulares_sin_cerrar().await.len(), 6, "{caso}");
        // El código se gasta solo si entró.
        let quedan = usize::from(!entra);
        assert_eq!(prueba.codigos_guardados().await.len(), quedan, "{caso}");
    }
}

// --- La lista ---

/// Por nombre como en un cuaderno, sin mirar tildes ni mayúsculas: «Ángela» va con la A y «berta» antes que
/// «Carlos». Se agregan al revés, para que ni el identificador ni la hora los ordenen.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_la_lista_no_mira_tildes_ni_mayusculas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let en_orden = ["Ana", "Ángela", "berta", "Carlos", "maría", "Óscar", "Rosa"];
    for (n, nombre) in (1..).zip(en_orden.iter().rev()) {
        let (id, numero) = (Uuid::from_u128(0xA10 + n), format!("90000001{n}"));
        prueba.sembrar_sin_pin(A, id, nombre, &numero).await;
    }
    let lista = prueba.base.vendedores(A).await.unwrap();
    let nombres: Vec<_> = lista.vendedores.iter().map(|v| v.nombre.as_str()).collect();
    assert_eq!(nombres, en_orden);
}

/// Primero los que tienen acceso, por nombre; después, los 20 últimos sin él, el más nuevo primero. Cada
/// uno con su estado, hasta cuándo sirve su código y cuándo se usó. Mirarla no escribe nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_la_lista_de_vendedores(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let vacia = prueba.base.vendedores(A).await.unwrap();
    assert_eq!((vacia.vendedores.len(), vacia.tope), (0, 10));
    // De los sin acceso, el 01 es el más antiguo aunque se sembró al final: no entra entre los 20.
    prueba
        .sql(&format!(
            "INSERT INTO usuarios (bodega_id, id, celular, rol, nombre, activo, por_plan, creado_en)
             SELECT '{A}', ('00000000-0000-0000-0000-000000000c' || lpad(n::text, 2, '0'))::uuid,
                    '9200000' || lpad(n::text, 2, '0'), 'vendedor', 'Antiguo ' || lpad(n::text, 2, '0'),
                    false, n = 21, now() - interval '30 days' + n * interval '1 hour'
               FROM generate_series(21, 1, -1) AS n"
        ))
        .await;
    prueba.sembrar_con_nombres().await;
    prueba
        .sembrar_sin_pin(B, Uuid::from_u128(0xB2), "Berta", LIBRE)
        .await;
    let ahora = prueba.ahora().await;
    // Se usó por última vez en una sesión que ya se cerró.
    for (n, usado) in [(1, 3 * HORA), (2, HORA), (3, 5 * HORA)] {
        prueba
            .abrir_a_mano(en(COMO_MARIA, n), n, None, 10 * DIA, usado)
            .await;
    }
    prueba.cerrar_en(2, "salir", ahora).await;
    let creado = prueba.sembrar_codigo(COMO_MARIA, &CODIGO, "3 hours").await;
    let jose = Quien {
        usuario: JOSE,
        ..QUIEN_A
    };
    prueba.sembrar_codigo(jose, &OTRO_CODIGO, "24 hours").await;

    let antes = prueba.foto_entera().await;
    let lista = prueba.base.vendedores(A).await.unwrap();
    assert_eq!(prueba.foto_entera().await, antes);
    assert_eq!(lista.tope, 10);
    let dice: Vec<String> = lista.vendedores.iter().map(visto).collect();
    let mut debe = vec![
        "a4|Ana|900000004|por entrar|no|no".to_owned(),
        // Su código venció.
        "a3|José|900000003|por entrar|no|no".to_owned(),
        "a2|María|900000002|con acceso|sí|sí".to_owned(),
        "21|Antiguo 21|920000021|sin acceso por el plan|no|no".to_owned(),
    ];
    debe.extend(
        (2..=20)
            .rev()
            .map(|n| format!("{n:02}|Antiguo {n:02}|9200000{n:02}|sin acceso|no|no")),
    );
    assert_eq!(dice, debe);
    let maria = &lista.vendedores[2];
    let vence = maria.codigo_vence.unwrap();
    assert!((0..=1).contains(&(vence - creado - DIA)), "{vence}");
    let usado = maria.usado.unwrap();
    assert!((ahora - HORA..=ahora - HORA + MINUTO).contains(&usado));
}

impl Prueba {
    /// María con su PIN, y José y Ana sin él, creados en otro orden que el de sus nombres.
    async fn sembrar_con_nombres(&self) {
        self.sembrar_persona(A, MARIA, DE_MARIA, "vendedor").await;
        self.con_nombre(MARIA, "María").await;
        self.sembrar_sin_pin(A, JOSE, "José", DE_JOSE).await;
        self.sembrar_sin_pin(A, Uuid::from_u128(0xA4), "Ana", "900000004")
            .await;
    }
}

/// Los puestos a mano antes de la 023 tienen PIN y no tienen nombre: siguen valiendo, y salen como
/// «Vendedor».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_un_vendedor_de_antes_sin_nombre_tambien_sale_y_se_quita(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    let base = &prueba.base;
    let lista = base.vendedores(A).await.unwrap().vendedores;
    assert_eq!(lista.len(), 1);
    assert_eq!(visto(&lista[0]), "a2|Vendedor|900000002|con acceso|no|no");
    let (maria, _) = listo(dar_codigo(base, PIDE_A, MARIA, &CODIGO).await);
    assert_eq!(maria.nombre, "Vendedor");
    let entro = entrar(base, COMO_MARIA, PIN_HASH, &[2; 32]).await;
    assert!(entro.unwrap());
    let maria = quitado(quitar(base, PIDE_A, MARIA).await);
    assert_eq!(maria.nombre, "Vendedor");
    assert_eq!(base.sesion(&[2; 32]).await.unwrap(), None);
}

/// El código del administrador es del dueño, y los de sus vendedores siguen.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_codigo_del_administrador_no_toca_los_de_los_vendedores(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    listo(dar_codigo(&prueba.base, PIDE_A, MARIA, &CODIGO).await);
    let creado = crear_codigo(&prueba.base, A, OTRO_CODIGO).await;
    assert!(matches!(creado, CodigoCreado::Guardado { .. }));
    assert_eq!(prueba.codigos_guardados().await, ["a|a1|c1", "a|a2|c0"]);
}

/// En «Celulares abiertos», de quién es cada uno: el vendedor de la sesión más nueva, o nada si es el dueño.
/// Igual en la lista del tope y en la que queda al cerrar uno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_de_quien_es_cada_celular_abierto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    // El 0xD, solo del dueño; el 1, primero de él y después de María; el 2, al revés; el 3, de María, y el
    // 4 de los dos, pero la de María se cerró.
    for (quien, n, entro, usado) in [
        (en(QUIEN_A, 1), 1, 3 * DIA, HORA),
        (en(COMO_MARIA, 1), 2, 2 * DIA, 2 * HORA),
        (en(COMO_MARIA, 2), 3, 3 * DIA, 3 * HORA),
        (en(QUIEN_A, 2), 4, 2 * DIA, 4 * HORA),
        (en(COMO_MARIA, 3), 5, DIA, 5 * HORA),
        (en(QUIEN_A, 4), 6, 3 * DIA, 6 * HORA),
        (en(COMO_MARIA, 4), 7, 2 * DIA, 7 * HORA),
    ] {
        prueba.abrir_a_mano(quien, n, None, entro, usado).await;
    }
    prueba.cerrar_en(7, "salir", prueba.ahora().await).await;
    let de_quien = |lista: &[datos::CelularAbierto]| -> Vec<Option<String>> {
        lista.iter().map(|c| c.persona.clone()).collect()
    };
    let maria = || Some("María".to_owned());
    let debe = [None, maria(), None, maria(), None];
    let lista = base.celulares(QUIEN_A, &HUELLA_A).await.unwrap().celulares;
    assert_eq!(de_quien(&lista), debe);

    let entrada = Entrada {
        quien: en(QUIEN_A, 9),
        pin_hash: PIN_HASH,
        huella: &[9; 32],
        modelo: None,
        cerrar: None,
        cerrar_los_demas: false,
    };
    let Apertura::Llena(lista) = base.abrir_sesion(entrada).await.unwrap() else {
        panic!("entró con cinco abiertos");
    };
    assert_eq!(de_quien(&lista), debe);

    let el_dos = prueba.sesion_de(&[3; 32]).await;
    let cerrado = base.cerrar_celular(QUIEN_A, &HUELLA_A, el_dos).await;
    let datos::Cerrado::Listo(quedan) = cerrado.unwrap() else {
        panic!("no se cerró");
    };
    assert_eq!(de_quien(&quedan.celulares), [None, maria(), maria(), None]);
}
