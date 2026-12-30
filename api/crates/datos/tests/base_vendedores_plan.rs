//! Los vendedores cuando la bodega cambia de plan, contra PostgreSQL (spec 023, CA-9, en lo que no depende
//! de la ruta). Los valores salen de «Al cambiar de plan» de `contrato/valores.md`. Qué celular del dueño
//! queda abierto está en `base_panel_celulares.rs`, y lo vendido, en `base_vendedores_ventas.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, HORA, entrar};
use comun::codigos::{CODIGO, OTRO_CODIGO, en, restablecer};
use comun::panel::{activacion, activada, deshecha, fin, poner_plan, ver};
use comun::vendedores::{
    COMO_MARIA, DE_MARIA, MARIA, PIDE_A, con_codigo, dar_codigo, listo, quitado, quitar, visto,
};
use comun::{A, B, HUELLA_A, PIN_HASH, PIN_NUEVO, Prueba, QUIEN_A, celular, preparar};
use datos::{Apertura, Cierre, Entrada, Quien, Restablecido};
use dominio::celulares::Plan::{self, Basico, Negocio};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// Con acceso y sin PIN.
const JOSE: Uuid = Uuid::from_u128(0xA3);
/// Se lo habían quitado antes.
const ANA: Uuid = Uuid::from_u128(0xA4);

impl Prueba {
    async fn un_mes(&self, id: u128, plan: Plan) {
        let queda = self.mas_meses(fin(&ver(&self.base, A).await), 1).await;
        activada(&self.base, A, activacion(id, plan, 1, 3000, queda)).await;
    }

    /// María con su PIN, dos celulares abiertos y uno del que salió; José, sin PIN; y Ana, ya sin acceso. Los
    /// dos primeros y el dueño tienen un código. En B, otra vendedora.
    async fn con_tres(&self) {
        self.empezar().await;
        self.agregar_a_los_tres().await;
    }

    /// Las dos bodegas y los administradores, sin ningún vendedor.
    async fn empezar(&self) {
        self.sembrar().await;
        self.sembrar_administradores().await;
        self.hoy_en_lima().await;
    }

    async fn agregar_a_los_tres(&self) {
        self.sembrar_persona(A, MARIA, DE_MARIA, "vendedor").await;
        self.con_nombre(MARIA, "María").await;
        self.sembrar_sin_pin(A, JOSE, "José", "900000003").await;
        self.sembrar_sin_pin(A, ANA, "Ana", "900000004").await;
        self.sin_acceso_a_mano(ANA, false).await;
        self.sembrar_sin_pin(B, Uuid::from_u128(0xB2), "Rosa", "900000005")
            .await;
        self.abrir_y_dar().await;
    }

    async fn abrir_y_dar(&self) {
        // En el del dueño también entró ella, y el otro es solo suyo y venció sin cerrarse.
        for (n, celular, usado) in [(1, 0xD0, HORA), (2, 0xD2, 91 * DIA), (3, 0xD3, 2 * HORA)] {
            let quien = Quien {
                dispositivo: if n == 1 {
                    QUIEN_A.dispositivo
                } else {
                    Uuid::from_u128(celular)
                },
                ..COMO_MARIA
            };
            self.abrir_a_mano(quien, n, None, 100 * DIA, usado).await;
        }
        self.cerrar_en(3, "salir", self.ahora().await - HORA).await;
        let jose = Quien {
            usuario: JOSE,
            ..QUIEN_A
        };
        for (quien, codigo) in [
            (QUIEN_A, CODIGO),
            (COMO_MARIA, OTRO_CODIGO),
            (jose, OTRO_CODIGO),
        ] {
            self.sembrar_codigo(quien, &codigo, "1 hour").await;
        }
    }
}

/// «Negocio → Básico», activando: los dos que tenían acceso lo pierden por el plan, y salen. A nadie se le
/// quita el acceso como en un despido. El código del dueño sigue, y también él.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_al_activar_basico_salen_todos_los_vendedores(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.con_tres().await;
    prueba.un_mes(0xC1, Basico).await;
    salieron(&prueba).await;
}

/// Lo mismo al deshacer, si eso la deja en Básico.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_al_deshacer_hasta_basico_tambien(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.empezar().await;
    prueba.un_mes(0xC1, Basico).await;
    prueba.un_mes(0xC2, Negocio).await;
    prueba.agregar_a_los_tres().await;
    deshecha(&prueba.base, A, 0xC2).await;
    salieron(&prueba).await;
}

async fn salieron(prueba: &Prueba) {
    let base = &prueba.base;
    assert_eq!(
        prueba.vendedores_guardados(A).await,
        [
            "a2|María|900000002|f|t|t",
            "a3|José|900000003|f|t|f",
            "a4|Ana|900000004|f|f|f",
        ]
    );
    assert_eq!(
        prueba.vendedores_guardados(B).await,
        ["b2|Rosa|900000005|t|f|f"]
    );
    assert_eq!(prueba.codigos_guardados().await, ["a|a1|c0"]);
    let quedaron = [
        "01|cambio_de_plan|f|t",
        "02|cambio_de_plan|f|t",
        "03|salir|f|t",
        "0a|-|f|t",
    ];
    assert_eq!(prueba.como_quedaron().await, quedaron);
    let lista = base.vendedores(A).await.unwrap();
    assert_eq!(lista.tope, 0);
    let mut dice: Vec<String> = lista.vendedores.iter().map(visto).collect();
    dice.sort();
    assert_eq!(
        dice,
        [
            "a2|María|900000002|sin acceso por el plan|no|sí",
            "a3|José|900000003|sin acceso por el plan|no|no",
            "a4|Ana|900000004|sin acceso|no|no",
        ]
    );
    // Lo lee aunque ya no tenga acceso. El dueño sigue adentro.
    for (n, dice) in [(1, true), (2, true), (3, false)] {
        assert_eq!(base.sesion(&[n; 32]).await.unwrap(), None, "{n}");
        let cierre = base.por_que_se_cerro(&[n; 32]).await.unwrap();
        assert_eq!(cierre, dice.then_some(Cierre::PlanSinVendedores), "{n}");
    }
    assert_eq!(base.sesion(&HUELLA_A).await.unwrap(), Some(QUIEN_A));
    // Ni con su PIN ni con su código, y su número ya no tiene cuenta.
    let entro = entrar(base, COMO_MARIA, PIN_HASH, &[9; 32]).await.unwrap();
    assert!(!entro);
    let con = restablecer(COMO_MARIA, &OTRO_CODIGO, PIN_NUEVO, &[9; 32]);
    let usado = base.crear_pin_con_codigo(con).await.unwrap();
    assert_eq!(usado, Restablecido::NoSirve);
    let numero = celular(DE_MARIA);
    assert!(base.cuenta(&numero).await.unwrap().is_none());
}

/// «Básico → Negocio», también al deshacer: siguen sin acceso y sus celulares, cerrados. El dueño les da un
/// código, y entonces vale su PIN de antes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_volver_a_negocio_no_devuelve_ningun_acceso(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.con_tres().await;
    let base = &prueba.base;
    let mut id = 0xC0;
    for deshaciendo in [true, false] {
        id += 1;
        prueba.un_mes(id, Basico).await;
        let bajo = prueba.vendedores_guardados(A).await;
        let sesiones = prueba.como_quedaron().await;
        if deshaciendo {
            deshecha(base, A, id).await;
        } else {
            id += 1;
            prueba.un_mes(id, Negocio).await;
        }
        assert_eq!(base.vendedores(A).await.unwrap().tope, 10);
        assert_eq!(prueba.vendedores_guardados(A).await, bajo);
        assert_eq!(prueba.como_quedaron().await, sesiones);
        let n = 0x11 + u8::from(deshaciendo);
        let quien = en(COMO_MARIA, 5);
        assert!(!entrar(base, quien, PIN_HASH, &[n; 32]).await.unwrap());
        let (maria, _) = listo(dar_codigo(base, PIDE_A, MARIA, &[n; 32]).await);
        assert_eq!(visto(&maria), "a2|María|900000002|con acceso|sí|sí");
        assert_eq!(prueba.como_quedaron().await, sesiones);
        assert!(entrar(base, quien, PIN_HASH, &[n; 32]).await.unwrap());
        // José sigue afuera: es uno por uno.
        let jose = &prueba.vendedores_guardados(A).await[1];
        assert_eq!(jose, "a3|José|900000003|f|t|f");
    }
}

/// «En Básico, el dueño los quita»: queda como si se lo hubiera quitado siempre, y sus sesiones conservan
/// por qué y cuándo se cerraron.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_en_basico_el_dueno_tambien_los_quita(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.con_tres().await;
    let base = &prueba.base;
    prueba.un_mes(0xC1, Basico).await;
    let cerro = prueba.hora_de(1, "cerrada_en").await;
    let maria = quitado(quitar(base, PIDE_A, MARIA).await);
    assert_eq!(visto(&maria), "a2|María|900000002|sin acceso|no|sí");
    let quedan = prueba.vendedores_guardados(A).await;
    assert_eq!(
        quedan[..2],
        ["a2|María|900000002|f|f|t", "a3|José|900000003|f|t|f"]
    );
    let quedaron = [
        "01|cambio_de_plan|t|t",
        "02|cambio_de_plan|t|t",
        "03|salir|t|t",
        "0a|-|f|t",
    ];
    assert_eq!(prueba.como_quedaron().await, quedaron);
    assert_eq!(prueba.hora_de(1, "cerrada_en").await, cerro);
    let sale = dar_codigo(base, PIDE_A, MARIA, &CODIGO).await;
    assert_eq!(con_codigo(&sale), "sin vendedores");
}

/// Pagar otro mes de lo mismo, o deshacer sin cambiar de plan, no le quita el acceso a nadie.
/// Pasa antes de B1 porque nada se lo quita: cuida que no se haga en cada pago.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_sin_cambiar_de_plan_no_sale_nadie(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.con_tres().await;
    let antes = (
        prueba.vendedores_guardados(A).await,
        prueba.como_quedaron().await,
        prueba.codigos_guardados().await,
    );
    prueba.un_mes(0xC1, Negocio).await;
    prueba.un_mes(0xC2, Negocio).await;
    deshecha(&prueba.base, A, 0xC2).await;
    let despues = (
        prueba.vendedores_guardados(A).await,
        prueba.como_quedaron().await,
        prueba.codigos_guardados().await,
    );
    assert_eq!(despues, antes);
}

/// Todo o nada: si no se puede anotar en la bitácora del panel, nadie pierde el acceso. Pasa antes de B1 por
/// lo mismo: cuida que se quite en la misma transacción.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_si_no_se_activa_no_sale_nadie(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.con_tres().await;
    let queda = prueba.mas_meses(fin(&ver(&prueba.base, A).await), 1).await;
    prueba.llenar("bitacora_admin").await;
    let antes = prueba.foto_entera().await;
    let desde = comun::panel::desde(comun::panel::EJEMPLO);
    let pago = activacion(0xC1, Basico, 1, 3000, queda);
    assert!(prueba.base.activar(desde, A, pago).await.is_err());
    assert_eq!(prueba.foto_entera().await, antes);
}

/// «En Básico nunca hay un vendedor con acceso. Si uno llegara a ingresar», puesto a mano, no entra y no
/// cierra el celular del dueño: ni desde otro ni desde ese mismo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_en_basico_un_vendedor_no_saca_al_dueno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    prueba.sql(&poner_plan("basico", Some(A))).await;
    let antes = prueba.foto_entera().await;
    for quien in [en(COMO_MARIA, 1), COMO_MARIA] {
        for cerrar_los_demas in [false, true] {
            let entrada = Entrada {
                quien,
                pin_hash: PIN_HASH,
                huella: &[1; 32],
                modelo: None,
                cerrar: None,
                cerrar_los_demas,
            };
            let abierta = prueba.base.abrir_sesion(entrada).await.unwrap();
            assert_eq!(abierta, Apertura::NoEntra, "{quien:?}");
        }
    }
    assert_eq!(prueba.foto_entera().await, antes);
    assert_eq!(prueba.base.sesion(&HUELLA_A).await.unwrap(), Some(QUIEN_A));
}
