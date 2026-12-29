//! Una bodega en «Solo ver» en las pruebas (spec 022): vencerla, activarla y mover el reloj de la base.

use datos::{Base, ConPagos, Quien};
use dominio::celulares::Plan;
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

use super::Prueba;
use super::panel::{activacion, activada};

/// Una [`Base`] cuyo `now()` dice lo que se le ponga. Con ella no se vende: cuándo llega una venta lo pone
/// la base con la hora de verdad.
pub struct Reloj<'a> {
    prueba: &'a Prueba,
    pub base: Base,
}

impl Reloj<'_> {
    /// Pone la hora de Lima, como «2027-01-11 23:59:59».
    pub async fn son_las(&self, en_lima: &str) {
        self.poner(&format!("timestamptz '{en_lima}-05'")).await;
    }

    /// Lo mismo, en milisegundos desde 1970.
    pub async fn es(&self, ahora: i64) {
        let ahora = format!("timestamptz 'epoch' + {ahora} * interval '1 millisecond'");
        self.poner(&ahora).await;
    }

    async fn poner(&self, ahora: &str) {
        let relojes = [
            "now",
            "clock_timestamp",
            "statement_timestamp",
            "transaction_timestamp",
        ];
        let ordenes = relojes.map(|reloj| {
            format!(
                "CREATE OR REPLACE FUNCTION reloj.{reloj}() RETURNS timestamptz LANGUAGE sql STABLE
                     AS $$ SELECT {ahora} $$;"
            )
        });
        self.prueba.sql(&ordenes.concat()).await;
    }
}

impl Prueba {
    /// Una vez por prueba.
    pub async fn con_reloj(&self) -> Reloj<'_> {
        self.sql("CREATE SCHEMA reloj; GRANT USAGE ON SCHEMA reloj TO mb_tienda")
            .await;
        let conexion = self.conexion.clone().username("mb_tienda");
        let tienda = PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy_with(conexion.options([("search_path", "reloj,pg_catalog,public")]));
        Reloj {
            prueba: self,
            base: Base::desde_grupos(tienda.clone(), tienda),
        }
    }

    /// La deja en «Solo ver» desde ese momento exacto, en milisegundos: la prueba se acabó antes y nadie
    /// pagó, o lo que pagó también se acabó.
    pub async fn vencer(&self, bodega: Uuid, desde: i64) {
        self.sql(&format!(
            "UPDATE bodegas SET prueba_hasta = h - interval '40 days', suscripcion_en = h
               FROM (SELECT timestamptz 'epoch' + {desde} * interval '1 millisecond' AS h) AS en
              WHERE id = '{bodega}'"
        ))
        .await;
        let quedo = self.solo_ver_desde(bodega).await;
        assert_eq!(quedo, [desde; 2], "no venció cuando se le dijo");
    }

    /// El administrador la activa por un mes desde el panel. Estaba vencida: se cuenta desde hoy.
    pub async fn reactivar(&self, bodega: Uuid, id: u128) -> ConPagos {
        let queda = self.mas_meses(self.hoy_en_lima().await, 1).await;
        let pedida = activacion(id, Plan::Negocio, 1, 5000, queda);
        activada(&self.base, bodega, pedida).await
    }

    /// Desde cuándo está en «Solo ver», y cuándo se movió su plan, en milisegundos.
    pub async fn solo_ver_desde(&self, bodega: Uuid) -> [i64; 2] {
        let mut son = [0; 2];
        for (en, columna) in son.iter_mut().zip(["solo_ver_desde", "suscripcion_en"]) {
            let consulta = format!(
                "SELECT floor(extract(epoch FROM {columna}) * 1000)::bigint::text
                   FROM bodegas WHERE id = '{bodega}'"
            );
            *en = self.texto(&consulta).await.parse().unwrap();
        }
        son
    }

    /// `cuantas` ventas de 1 sol puestas a mano por «Otro monto», todas con esas marcas. `hecha` y `llega`,
    /// en milisegundos. No mueven stock y no son las de ninguna otra prueba: su identificador empieza por
    /// `grupo`.
    pub async fn sembrar_ventas_a_mano(
        &self,
        quien: Quien,
        grupo: u8,
        cuantas: i64,
        marcas: &str,
        [hecha, llega]: [i64; 2],
    ) {
        let Quien {
            bodega,
            usuario,
            dispositivo,
        } = quien;
        self.sql(&format!(
            "WITH nuevas AS (
                 INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto,
                                     redondeo, total, total_declarado, hora_celular, reloj_celular,
                                     recibida_en, hora, marcas, version)
                 SELECT b.id, ('{grupo:08x}-0000-0000-0000-' || lpad(to_hex(n), 12, '0'))::uuid,
                        '{usuario}', '{dispositivo}', 'yape_plin', 100, 0, 100, 100, h.hecha, h.llega, h.llega,
                        h.hecha, '{marcas}', b.version + n
                   FROM bodegas b, generate_series(1, {cuantas}) AS n,
                        LATERAL (SELECT timestamptz 'epoch' + {hecha} * interval '1 millisecond' AS hecha,
                                        timestamptz 'epoch' + {llega} * interval '1 millisecond' AS llega)
                            AS h
                  WHERE b.id = '{bodega}'
                 RETURNING bodega_id, id)
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             SELECT bodega_id, id, 1, 'Otro monto', 'otro', 100 FROM nuevas;
             UPDATE bodegas SET version = version + {cuantas} WHERE id = '{bodega}'",
        ))
        .await;
    }

    /// Como si las ventas que hay, y todo lo que se movió en las cuentas y en el stock, fueran de `dias`
    /// antes.
    pub async fn ventas_de_hace(&self, dias: i64) {
        self.sql(&format!(
            "UPDATE ventas SET recibida_en = recibida_en - interval '{dias} days',
                               hora = hora - interval '{dias} days',
                               hora_celular = hora_celular - interval '{dias} days',
                               reloj_celular = reloj_celular - interval '{dias} days';
             UPDATE movimientos_stock SET en = en - interval '{dias} days';
             UPDATE movimientos_cuenta SET hora = hora - interval '{dias} days';
             UPDATE clientes SET ultima_vez = ultima_vez - interval '{dias} days'"
        ))
        .await;
    }

    /// `venta marcas` de cada una de esa bodega, por versión, con las marcas en orden: `91 {en_solo_ver}`.
    pub async fn marcas_de(&self, bodega: Uuid) -> Vec<String> {
        let marcas = "right(v.id::text, 2) || ' ' || ARRAY(SELECT unnest(marcas) ORDER BY 1)::text";
        self.de_las_ventas(bodega, marcas).await
    }
}
