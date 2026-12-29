//! Montaje de las pruebas de «Solo ver» (spec 022): sus errores y cómo se vence una bodega.

use super::panel::{bodega_id, celular_de, inventada};
use super::{DIA, Fallo, Prueba, aparato, reloj};

// --- Errores, copiados de `contrato/valores.md` ---

pub const SOLO_VER: Fallo = (
    403,
    r#"{"codigo":"solo_ver","mensaje":"Tu bodega está en «Solo ver»: puedes mirar todo, pero no anotar nada nuevo."}"#,
);
/// Sin `espera_segundos`: nadie sabe cuándo se activará.
pub const VENTAS_EN_ESPERA: Fallo = (
    429,
    r#"{"codigo":"ventas_en_espera","mensaje":"Hay muchas ventas por entrar. Siguen guardadas en este celular y entrarán cuando se active el plan."}"#,
);
pub const TARDE_EN_SOLO_VER: Fallo = (
    422,
    r#"{"codigo":"venta_invalida","mensaje":"Esta venta se hizo más de 3 días después de que tu bodega quedó en «Solo ver». Anótala en tu cuaderno. Si se activa tu plan, toca «Probar otra vez»."}"#,
);

/// Las 00:00 de Lima de hoy más esos días, según la base.
fn medianoche_en(dias: i64) -> String {
    format!(
        "((((now() AT TIME ZONE 'America/Lima')::date + ({dias}))::timestamp) \
         AT TIME ZONE 'America/Lima')"
    )
}

impl Prueba {
    /// Deja la bodega en «Solo ver» desde hace esos milisegundos, hasta 30 días. La prueba gratis
    /// acabó hace mucho, así que lo que manda es la última vez que se movió el plan: eso es
    /// `suscripcion_en`. `solo_ver_desde` la calcula la base y no se escribe.
    pub async fn vencer_hace(&self, bodega: &str, hace: i64) {
        assert!(hace <= 30 * DIA);
        let desde = reloj() - hace;
        self.sql(&format!(
            "UPDATE bodegas SET prueba_hasta = {prueba}, pago_hasta = NULL,
                    suscripcion_en = timestamptz 'epoch' + {desde} * interval '1 ms'
              WHERE id = '{bodega}'",
            prueba = medianoche_en(-40),
        ))
        .await;
    }

    /// Con la prueba gratis por delante, sea cual sea el día en que corre.
    pub async fn al_dia(&self, bodega: &str) {
        self.sql(&format!(
            "UPDATE bodegas SET prueba_hasta = {prueba}, pago_hasta = NULL,
                    suscripcion_en = now() - interval '60 days'
              WHERE id = '{bodega}'",
            prueba = medianoche_en(10),
        ))
        .await;
    }

    /// La bodega `n`, de hace 90 días y al día, con su dueño, que se puede activar desde el panel.
    /// Da el token de su sesión, en el celular `n`.
    pub async fn bodega_al_dia(&self, n: u32) -> String {
        self.sembrar(&inventada(n)).await;
        self.desde_hace(&bodega_id(n), "90 days").await;
        self.al_dia(&bodega_id(n)).await;
        self.sesion(&celular_de(n), &aparato(n), n).await
    }

    /// Las marcas de la venta `v`, en orden y separadas por comas. `None`: no está guardada.
    pub async fn marcas_de(&self, v: u32) -> Option<String> {
        self.filas(&format!(
            "SELECT array_to_string(ARRAY(SELECT unnest(marcas) ORDER BY 1), ',')
               FROM ventas WHERE id = '{}'",
            super::venta_id(v)
        ))
        .await
        .pop()
    }

    /// La hora que quedó en la venta `v`, en milisegundos desde 1970.
    pub async fn hora_de(&self, v: u32) -> i64 {
        let consulta = format!(
            "SELECT round(extract(epoch FROM hora) * 1000)::bigint::text FROM ventas WHERE id = '{}'",
            super::venta_id(v)
        );
        self.filas(&consulta).await[0].parse().unwrap()
    }

    /// Todo lo guardado, menos las sesiones: un pedido anota en la suya que se usó.
    pub async fn sin_sesiones(&self) -> Vec<String> {
        let mut foto = self.foto(None).await;
        foto.retain(|fila| !fila.starts_with("sesiones "));
        foto
    }
}
