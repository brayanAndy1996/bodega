//! Liberar un número, contra PostgreSQL (spec 021, CA-10 y CA-11; RF-073). Los valores salen de
//! `contrato/valores.md`, «Liberar».
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, HORA, MINUTO, entrar};
use comun::codigos::{
    CODIGO, OTRO_CODIGO, VENDEDOR, crear_codigo, cuando_se_creo, en, liberar, restablecer,
};
use comun::panel::{
    EJEMPLO, OTRO_ADMINISTRADOR, activacion, activada, activar, desde, deshecha, que_paso, ver,
};
use comun::ventas::{Cuando, DeVenta, YAPE, otro, vender, venta};
use comun::{
    A, B, CELULAR_A, DISPOSITIVO, DUENO_A, HUELLA_A, PIN_HASH, PIN_NUEVO, Prueba, QUIEN_A, alta,
    celular, en_ese_orden, preparar,
};
use datos::{Base, Cierre, CodigoCreado, Liberada, Quien, ResultadoAlta, Vendido, motivo};
use dominio::celulares::Plan::{Basico, Negocio};
use dominio::horas::{Relojes, situar};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// La bodega que registra la dueña del número.
const NUEVA: Uuid = Uuid::from_u128(0xC);

/// Liberada y con algún pago, deshecho o no. No puede haber ninguna.
const LIBERADAS_Y_PAGADAS: &str = "SELECT count(*)::text FROM bodegas b
     WHERE EXISTS (SELECT FROM pagos_suscripcion p WHERE p.bodega_id = b.id)
       AND NOT EXISTS (SELECT FROM usuarios u
                        WHERE u.bodega_id = b.id AND u.rol = 'dueno' AND u.activo)";

impl Prueba {
    /// Un pago de un mes en Negocio desde el final de la prueba.
    async fn un_mes(&self) -> datos::Activacion {
        let hoy = self.hoy_en_lima().await;
        self.prueba_hasta(A, hoy + 16).await;
        activacion(0xC1, Negocio, 1, 3000, self.mas_meses(hoy + 16, 1).await)
    }
}

// --- CA-10 ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_nadie_vuelve_a_entrar_y_nada_se_borra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba
        .sembrar_producto(A, 1, "Producto inventado", "unidad")
        .await;
    for (quien, n, usado) in [
        (QUIEN_A, 1, HORA),
        (VENDEDOR, 2, HORA),
        (QUIEN_A, 3, 91 * DIA),
        (VENDEDOR, 4, HORA),
        (QUIEN_A, 5, HORA),
    ] {
        prueba
            .abrir_a_mano(en(quien, n), n, None, 100 * DIA, usado)
            .await;
    }
    let ahora = prueba.ahora().await;
    prueba
        .cerrar_en(4, "cerrado_por_el_dueno", ahora - DIA)
        .await;
    prueba.cerrar_en(5, "salir", ahora - DIA).await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    prueba
        .sembrar_codigo(comun::QUIEN_B, &OTRO_CODIGO, "1 hour")
        .await;
    let antes = prueba.foto_entera().await;

    let base = &prueba.base;
    let Liberada::Lista(vista) = base.liberar_numero(desde(EJEMPLO), A).await.unwrap() else {
        panic!("no se liberó");
    };
    // Como quedó: la bodega de siempre, ya sin celular.
    assert_eq!(vista.bodega.id, A);
    assert_eq!(vista.bodega.nombre, "Bodega inventada A");
    assert!(vista.bodega.celular.is_none(), "todavía muestra un celular");
    assert!(vista == ver(base, A).await, "no es como quedó");

    let motivos = [
        "01|numero_liberado",
        "02|numero_liberado",
        "03|numero_liberado",
        "04|cerrado_por_el_dueno",
        "05|salir",
        "0a|numero_liberado",
    ];
    assert_eq!(prueba.motivos(A).await, motivos);
    let personas = "SELECT concat_ws('|', right(bodega_id::text, 1), right(id::text, 2), activo)
                      FROM usuarios ORDER BY 1";
    assert_eq!(
        prueba.textos(personas).await,
        ["a|a1|f", "a|a2|f", "b|b1|t"]
    );
    assert_eq!(prueba.codigos_guardados().await, ["b|b1|c1"]);
    let anotado = ["ejemplo|numero_liberado|a|-"];
    assert_eq!(prueba.bitacora_del_panel().await, anotado);
    assert_eq!(prueba.anotado_en(A).await, Vec::<String>::new());

    // De lo demás no cambió nada: solo las cuentas, las sesiones, los códigos y su fila.
    let otras = |foto: Vec<String>| -> Vec<String> {
        let de_a = |fila: &String| {
            ["usuarios", "codigo", "bitacora", "apartada"]
                .iter()
                .any(|tabla| fila.starts_with(tabla))
                || (fila.starts_with("sesiones") && fila.contains(&A.to_string()))
        };
        foto.into_iter().filter(|fila| !de_a(fila)).collect()
    };
    assert_eq!(otras(prueba.foto_entera().await), otras(antes));

    // Cada token dice por qué, salvo los que ya se habían cerrado por otra cosa.
    for (n, dice) in [
        (1, Some(Cierre::NumeroLiberado)),
        // El vendedor lee otra cosa: no era su número (023).
        (2, Some(Cierre::BodegaLiberada)),
        (3, Some(Cierre::NumeroLiberado)),
        (4, None),
        (5, None),
        (0xA, Some(Cierre::NumeroLiberado)),
    ] {
        assert!(base.sesion(&[n; 32]).await.unwrap().is_none(), "{n:x}");
        let cierre = base.por_que_se_cerro(&[n; 32]).await.unwrap();
        assert_eq!(cierre, dice, "{n:x}");
    }
    // Ni con el PIN, ni con el código de antes, ni con uno nuevo.
    for numero in [CELULAR_A, "900000002"] {
        assert!(base.cuenta(&celular(numero)).await.unwrap().is_none());
    }
    for (quien, n) in [(QUIEN_A, 0x21), (VENDEDOR, 0x22)] {
        let entro = entrar(base, quien, PIN_HASH, &[n; 32]).await.unwrap();
        assert!(!entro, "{n:x}");
    }
    let con = restablecer(QUIEN_A, &CODIGO, PIN_NUEVO, &[0x23; 32]);
    let usado = cuando_se_creo(base.crear_pin_con_codigo(con).await.unwrap());
    assert_eq!(usado, None);
    let otro = crear_codigo(base, A, OTRO_CODIGO).await;
    assert_eq!(otro, CodigoCreado::SinDueno);
}

/// La dueña del número se registra y empieza vacía. Repetir lo de antes no la toca ni deja otra fila.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_la_duena_del_numero_se_registra_y_repetirlo_no_cambia_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_administradores().await;
    prueba
        .sembrar_producto(A, 1, "Producto inventado", "unidad")
        .await;
    let base = &prueba.base;
    let antes = alta(base, NUEVA, "Bodega de la dueña", CELULAR_A, [0xC; 32]).await;
    assert_eq!(antes.unwrap(), ResultadoAlta::YaExiste);
    assert_eq!(liberar(base, A).await, "lista");
    // También si nadie se registró todavía.
    let foto = prueba.foto_entera().await;
    assert_eq!(liberar(base, A).await, "lista");
    assert_eq!(prueba.foto_entera().await, foto);

    let despues = alta(base, NUEVA, "Bodega de la dueña", CELULAR_A, [0xC; 32]).await;
    assert_eq!(despues.unwrap(), ResultadoAlta::Creada);
    let suya = base.cuenta(&celular(CELULAR_A)).await.unwrap().unwrap();
    assert_eq!(suya.bodega, NUEVA);
    let mut lectura = base.leer(NUEVA).await.unwrap();
    let ventas = lectura.ventas_del_dia(None, None).await.unwrap().unwrap();
    assert_eq!(ventas.suma.ventas, 0);
    drop(lectura);
    let productos = "SELECT string_agg(right(bodega_id::text, 1), '') FROM productos";
    assert_eq!(prueba.texto(productos).await, "a");
    let quien = base.sesion(&[0xC; 32]).await.unwrap().unwrap();
    assert_eq!((quien.bodega, quien.usuario), (NUEVA, suya.usuario));

    let foto = prueba.foto_entera().await;
    for administrador in [EJEMPLO, OTRO_ADMINISTRADOR] {
        let otra_vez = base.liberar_numero(desde(administrador), A).await.unwrap();
        assert!(matches!(otra_vez, Liberada::Lista(_)));
        assert_eq!(prueba.foto_entera().await, foto);
    }
    // El celular de antes sigue recibiendo lo suyo, no lo de ella.
    let cierre = base.por_que_se_cerro(&HUELLA_A).await.unwrap();
    assert_eq!(cierre, Some(Cierre::NumeroLiberado));
}

/// Lo que tenía por enviar, de antes y de después de liberar, entra en la bodega de antes, marcado y una
/// sola vez; también lo del vendedor que ya había salido. En la de la dueña no entra nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_lo_que_tenia_por_enviar_entra_en_la_bodega_de_antes(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_administradores().await;
    prueba
        .sembrar_persona(A, VENDEDOR.usuario, "900000002", "vendedor")
        .await;
    for (quien, n) in [(QUIEN_A, 1), (VENDEDOR, 2)] {
        prueba
            .abrir_a_mano(en(quien, n), n, None, 9 * DIA, HORA)
            .await;
    }
    let ahora = prueba.ahora().await;
    let salio = ahora - 2 * HORA;
    prueba.cerrar_en(2, "salir", salio).await;
    let base = &prueba.base;
    assert_eq!(liberar(base, A).await, "lista");
    let creada = alta(base, NUEVA, "Bodega de la dueña", CELULAR_A, [0xC; 32]).await;
    assert_eq!(creada.unwrap(), ResultadoAlta::Creada);
    // Como si se hubiera liberado hace una hora: así también hay una venta de después.
    let liberado = ahora - HORA;
    prueba.cerrar_en(1, "numero_liberado", liberado).await;

    let mut esperadas = Vec::new();
    for vez in 1..=2 {
        for (id, n, hace, cierre) in [
            (0x91, 2, 5 * HORA, salio),
            (0x92, 1, 3 * HORA, liberado),
            (0x93, 1, 20 * MINUTO, liberado),
        ] {
            let pedida = venta(id, &[otro(150)], YAPE);
            let hora = pedida.reloj - hace;
            let entrega = base.entrega(&[n; 32]).await.unwrap();
            let entrega = entrega.expect("ya no entrega");
            assert_eq!(entrega.quien.bodega, A);
            let relojes = Relojes {
                al_vender: hora,
                al_enviar: pedida.reloj,
                ahora: pedida.llega,
            };
            let vendio = base.quien_vendio(&entrega, relojes.calculada()).await;
            let (quien, sesion) = vendio.unwrap();
            let cuando = situar(relojes, sesion, entrega.apartado).unwrap();
            let pedida = DeVenta {
                hora,
                cuando: Cuando::Este(cuando),
                ..pedida
            };
            let vendido = vender(base, quien, &pedida).await;
            assert_eq!(matches!(vendido, Vendido::Nueva(_)), vez == 1, "{id:x}");
            if vez == 1 {
                let persona = if n == 1 { "a1" } else { "a2" };
                esperadas.push(format!(
                    "{id:x}|{persona}|{hora}|{{tras_un_cierre}}|{cierre}"
                ));
            }
        }
    }
    let columnas = "concat_ws('|', right(v.id::text, 2), right(v.usuario_id::text, 2),
                              round(extract(epoch FROM v.hora) * 1000)::bigint, v.marcas,
                              round(extract(epoch FROM v.cierre) * 1000)::bigint)";
    assert_eq!(prueba.de_las_ventas(A, columnas).await, esperadas);
    let ninguna = prueba.de_las_ventas(NUEVA, columnas).await;
    assert_eq!(ninguna, Vec::<String>::new());
}

/// Si solo queda un vendedor, todavía hay alguien: se libera igual.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_con_solo_un_vendedor_activo_tambien_se_libera(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba
        .abrir_a_mano(en(VENDEDOR, 1), 1, None, DIA, HORA)
        .await;
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE id = '{DUENO_A}'"
        ))
        .await;
    assert_eq!(liberar(&prueba.base, A).await, "lista");
    let activos = format!("SELECT count(*)::text FROM usuarios WHERE bodega_id = '{A}' AND activo");
    assert_eq!(prueba.texto(&activos).await, "0");
    let motivos = ["01|numero_liberado", "0a|numero_liberado"];
    assert_eq!(prueba.motivos(A).await, motivos);
    let anotado = ["ejemplo|numero_liberado|a|-"];
    assert_eq!(prueba.bitacora_del_panel().await, anotado);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_sin_su_fila_no_se_libera(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    prueba.llenar("bitacora_admin").await;
    let antes = prueba.foto_entera().await;
    let liberada = prueba.base.liberar_numero(desde(EJEMPLO), A).await;
    assert!(liberada.is_err(), "no avisó");
    assert_eq!(prueba.foto_entera().await, antes);
}

// --- CA-11 ---

/// Con un pago, deshecho o no, no se libera. Va antes de mirar si queda alguien.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_con_algun_pago_no_se_libera(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    let base = &prueba.base;
    let antes = prueba.foto_entera().await;
    assert_eq!(liberar(base, Uuid::from_u128(0x404)).await, "no existe");
    assert_eq!(prueba.foto_entera().await, antes);

    let mut pago = prueba.un_mes().await;
    pago.plan = Basico;
    // Hasta el que no costó nada cuenta.
    pago.monto = dominio::Dinero::centimos(0);
    activada(base, A, pago).await;
    for deshecho in [false, true] {
        if deshecho {
            deshecha(base, A, 0xC1).await;
        }
        let antes = prueba.foto_entera().await;
        assert_eq!(liberar(base, A).await, "activada", "{deshecho}");
        assert_eq!(prueba.foto_entera().await, antes, "{deshecho}");
    }
    assert!(base.sesion(&HUELLA_A).await.unwrap().is_some());
    // El pago de A no cuenta para B.
    assert_eq!(liberar(base, B).await, "lista");

    prueba.sql("UPDATE usuarios SET activo = false").await;
    let antes = prueba.foto_entera().await;
    assert_eq!(liberar(base, A).await, "activada", "sin nadie activo");
    assert_eq!(prueba.foto_entera().await, antes);
}

/// Una bodega sin dueño activo no se activa: ni la liberada, ni la que solo tiene un vendedor.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_sin_dueno_no_se_activa(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    let base = &prueba.base;
    let pago = prueba.un_mes().await;
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE id = '{DUENO_A}'"
        ))
        .await;
    let antes = prueba.foto_entera().await;
    assert_eq!(que_paso(&activar(base, A, pago).await), "sin dueño");
    assert_eq!(prueba.foto_entera().await, antes);

    prueba.sql("UPDATE usuarios SET activo = true").await;
    assert_eq!(liberar(base, A).await, "lista");
    let antes = prueba.foto_entera().await;
    assert_eq!(que_paso(&activar(base, A, pago).await), "sin dueño");
    assert_eq!(prueba.foto_entera().await, antes);
    let ninguna = activar(base, Uuid::from_u128(0x404), pago).await;
    assert_eq!(que_paso(&ninguna), "no existe");
    // Con su dueño, el mismo pago entra.
    let fin = prueba.un_mes().await;
    prueba
        .sql(&format!(
            "UPDATE bodegas SET prueba_hasta = (SELECT prueba_hasta FROM bodegas WHERE id = '{A}')
              WHERE id = '{B}'"
        ))
        .await;
    assert_eq!(que_paso(&activar(base, B, fin).await), "lista");
}

/// Lo que hace cada administrador en la misma bodega.
#[derive(Clone, Copy, Debug)]
enum Pedido {
    Libera,
    Activa(datos::Activacion),
}

async fn hacer(base: Base, bodega: Uuid, pedido: Pedido) -> String {
    let sale = match pedido {
        Pedido::Libera => {
            let liberada = base.liberar_numero(desde(EJEMPLO), bodega).await;
            liberada.map(|sale| comun::codigos::que_paso_al_liberar(&sale))
        }
        Pedido::Activa(pago) => {
            let activada = base.activar(desde(OTRO_ADMINISTRADOR), bodega, pago).await;
            activada.map(|sale| que_paso(&sale))
        }
    };
    sale.map_or_else(|error| motivo(&error), str::to_owned)
}

/// Cien bodegas en que uno libera mientras otro activa: un tercio con cada orden, y el resto como
/// caigan. Nunca queda liberada y pagada, y el que llega después se entera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_cien_rondas_de_liberar_contra_activar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba.sembrar_administradores().await;
    let hoy = prueba.hoy_en_lima().await;
    let queda = prueba.mas_meses(hoy + 16, 1).await;
    let base = prueba.base_del_panel(2);
    for ronda in 0..100_u128 {
        let quien = Quien {
            bodega: Uuid::from_u128(0x1000 + ronda),
            usuario: Uuid::from_u128(0x2000 + ronda),
            dispositivo: DISPOSITIVO,
        };
        prueba
            .sql(&format!(
                "INSERT INTO bodegas (id, nombre) VALUES ('{}', 'Bodega inventada')",
                quien.bodega
            ))
            .await;
        prueba.prueba_hasta(quien.bodega, hoy + 16).await;
        let numero = format!("9001{ronda:05}");
        prueba
            .sembrar_persona(quien.bodega, quien.usuario, &numero, "dueno")
            .await;
        let huella = [0x80 + u8::try_from(ronda).unwrap(); 32];
        prueba
            .sembrar_sesion(quien.bodega, quien.usuario, DISPOSITIVO, &huella)
            .await;
        let activa = Pedido::Activa(activacion(0xC1, Negocio, 1, 3000, queda));
        let hacer = |_: Base, pedido| hacer(base.clone(), quien.bodega, pedido);
        let [libera, activa] = match ronda % 3 {
            0 => {
                let pedidos = [Pedido::Libera, activa];
                let salen = en_ese_orden(&prueba, quien.bodega, pedidos, hacer).await;
                assert_eq!(salen, ["lista", "sin dueño"], "ronda {ronda}");
                salen
            }
            1 => {
                let pedidos = [activa, Pedido::Libera];
                let salen = en_ese_orden(&prueba, quien.bodega, pedidos, hacer).await;
                assert_eq!(salen, ["lista", "activada"], "ronda {ronda}");
                let [activa, libera] = salen;
                [libera, activa]
            }
            _ => {
                let libera = tokio::spawn(hacer(base.clone(), Pedido::Libera));
                let activa = tokio::spawn(hacer(base.clone(), activa));
                [libera.await.unwrap(), activa.await.unwrap()]
            }
        };
        let sigue = prueba.base.sesion(&huella).await.unwrap().is_some();
        match [libera.as_str(), activa.as_str()] {
            ["lista", "sin dueño"] => assert!(!sigue, "ronda {ronda}"),
            ["activada", "lista"] => assert!(sigue, "ronda {ronda}"),
            otro => panic!("ronda {ronda}: {otro:?}"),
        }
        assert_eq!(
            prueba.texto(LIBERADAS_Y_PAGADAS).await,
            "0",
            "ronda {ronda}"
        );
    }
    prueba.bitacora_y_libro_cuadran().await;
}
