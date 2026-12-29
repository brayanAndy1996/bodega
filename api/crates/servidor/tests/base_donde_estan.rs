//! La ayuda con que las pruebas buscan un secreto en la base ([`Prueba::donde_estan`]): lo que es al azar no
//! la engaña, y uno guardado de verdad se nota, donde sea y como sea (`HALLAZGOS.md`, 002).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::*;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// Hace `cambio`, mira dónde está [`PIN`] y lo deshace.
async fn se_nota(prueba: &Prueba, cambio: &str, vuelta: &str) -> Vec<String> {
    prueba.sql(cambio).await;
    let hallados = prueba.donde_estan(&[PIN, "702945"]).await;
    prueba.sql(vuelta).await;
    hallados
}

/// Solo, dentro de otro texto, al lado de su cifrado, como número, en una lista y en bytes.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_un_pin_guardado_de_verdad_se_nota(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    prueba
        .sql(
            "CREATE TABLE suelta (numero bigint, corto int, lista text[], nota jsonb, crudo bytea,
                                  \"Con Mayúscula\" varchar)",
        )
        .await;
    let nada = Vec::<String>::new();
    assert_eq!(prueba.donde_estan(&[PIN, "702945"]).await, nada);

    let hash = format!("UPDATE usuarios SET pin_hash = '{HASH_DE_PIN}'");
    let modelo = "UPDATE sesiones SET modelo = NULL";
    for (cambio, vuelta) in [
        ("UPDATE usuarios SET pin_hash = '480216'".to_owned(), &*hash),
        (
            format!("UPDATE usuarios SET pin_hash = '{HASH_DE_PIN}480216'"),
            &hash,
        ),
        (
            format!("UPDATE usuarios SET pin_hash = 'pin=480216;{HASH_DE_PIN}'"),
            &hash,
        ),
        (
            "UPDATE sesiones SET modelo = 'Samsung480216x'".to_owned(),
            modelo,
        ),
    ] {
        let tabla = if vuelta == modelo {
            "sesiones"
        } else {
            "usuarios"
        };
        let hallados = se_nota(&prueba, &cambio, vuelta).await;
        assert_eq!(hallados, [format!("{tabla}: 480216")], "{cambio}");
    }
    for (columna, valor, como) in [
        ("numero", "480216", ""),
        ("numero", "9480216001", ""),
        ("corto", "480216", ""),
        ("lista", "ARRAY['nada', 'el 480216']", ""),
        ("nota", "'{\"pin\": \"480216\"}'", ""),
        ("\"Con Mayúscula\"", "'480216'", ""),
        ("crudo", "'480216'::bytea", ", en bytes"),
        // Aunque mida lo que una huella.
        (
            "crudo",
            "'el pin 480216, y hasta treinta y dos'::bytea",
            ", en bytes",
        ),
        // Un texto que lleva esos bytes escritos.
        (
            "nota",
            "to_jsonb(encode('480216'::bytea, 'hex'))",
            ", en bytes",
        ),
    ] {
        let hallados = se_nota(
            &prueba,
            &format!("INSERT INTO suelta ({columna}) VALUES ({valor})"),
            "DELETE FROM suelta",
        )
        .await;
        assert_eq!(
            hallados,
            [format!("suelta: 480216{como}")],
            "{columna}: {valor}"
        );
    }
    // Uno largo, como un token o un código, se nota hasta en los bytes que parecen una huella.
    let token = "ab".repeat(32);
    prueba
        .sql(&format!(
            "INSERT INTO suelta (crudo) VALUES (decode('{token}', 'hex')), ('123456789012')"
        ))
        .await;
    assert_eq!(
        prueba.donde_estan(&[&token, "123456789012"]).await,
        [
            format!("suelta: {token}"),
            "suelta: 123456789012, en bytes".to_owned()
        ]
    );
}

/// Las mismas seis cifras, salidas al azar en un identificador, una hora, una huella o un cifrado, no son un
/// PIN guardado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_lo_que_es_al_azar_no_confunde(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    prueba.cuenta(BODEGA, CELULAR).await;
    // La sal y lo cifrado llevan las seis cifras.
    let cifrado = HASH_DE_PIN
        .replace("Nsf8PB", "480216")
        .replace("MlH/o3", "480216");
    assert_eq!(cifrado.len(), HASH_DE_PIN.len());
    prueba
        .sql(&format!(
            "UPDATE usuarios SET pin_hash = '{cifrado}';
             INSERT INTO sesiones (bodega_id, id, usuario_id, dispositivo, huella, creada_en, usada_en)
             SELECT bodega_id, '48021600-0000-4000-8000-480216480216', id,
                    'd1590517-0000-4000-8000-000000480216',
                    decode(rpad('480216', 64, '480216'), 'hex'),
                    '2026-12-22 10:00:00.480216-05', '2026-12-22 10:00:00.480216-05' FROM usuarios;
             INSERT INTO intentos_ingreso (clave, fallos)
             VALUES (decode(rpad('00480216', 64, '0'), 'hex'), ARRAY[timestamptz '2026-12-22 10:00:00.480216-05'])"
        ))
        .await;
    // En la foto entera están, y por eso la de antes fallaba sola.
    let foto = prueba.foto(None).await;
    let con_el_pin = foto.iter().filter(|fila| fila.contains(PIN)).count();
    assert_eq!(con_el_pin, 3, "{foto:?}");
    assert_eq!(prueba.donde_estan(&[PIN]).await, Vec::<String>::new());
}
