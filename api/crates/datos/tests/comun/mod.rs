//! Lo que comparten las pruebas de `datos` que necesitan PostgreSQL: dos bodegas inventadas,
//! los dos roles del servidor y `mb_migra`, que ve todo. Al terminar cada una, [`Saldos`]
//! comprueba que el stock es la suma de su libro, que la suscripción es la del suyo, y que las ventas,
//! las anulaciones, las deudas y los resúmenes cuadran.
#![allow(dead_code)]

pub mod celulares;
pub mod clientes;
pub mod codigos;
pub mod compras;
pub mod hechas;
pub mod pagos;
pub mod panel;
pub mod productos;
pub mod resumen;
pub mod solo_ver;
pub mod stock;
pub mod vendedores;
pub mod ventas;

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use datos::{Alta, Base, Huella, Quien, ResultadoAlta, Suma};
use dominio::Dinero;
use dominio::acceso::{Celular, NombreBodega};
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, PgConnection, Row};
use tokio::task::JoinHandle;
use uuid::Uuid;

use resumen::{Libros, dia_numero, escrito, intentar_ver, numero_de};

pub const A: Uuid = Uuid::from_u128(0xA);
pub const B: Uuid = Uuid::from_u128(0xB);
pub const DUENO_A: Uuid = Uuid::from_u128(0xA1);
pub const DUENO_B: Uuid = Uuid::from_u128(0xB1);
pub const DISPOSITIVO: Uuid = Uuid::from_u128(0xD);
pub const OTRO_DISPOSITIVO: Uuid = Uuid::from_u128(0xE);
pub const CELULAR_A: &str = "900480317";
pub const CELULAR_B: &str = "900480318";
pub const HUELLA_A: Huella = [0xA; 32];
pub const HUELLA_B: Huella = [0xB; 32];
pub const PIN_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$inventado";
pub const PIN_NUEVO: &str = "$argon2id$v=19$m=19456,t=2,p=1$otroinventado";

/// El dueño de A, desde el celular con el que se siembra su sesión.
pub const QUIEN_A: Quien = Quien {
    bodega: A,
    usuario: DUENO_A,
    dispositivo: DISPOSITIVO,
};

/// El dueño de A desde otro celular.
pub const DESDE_OTRO: Quien = Quien {
    dispositivo: OTRO_DISPOSITIVO,
    ..QUIEN_A
};

pub const QUIEN_B: Quien = Quien {
    bodega: B,
    usuario: DUENO_B,
    dispositivo: DISPOSITIVO,
};

/// Al soltarla comprueba, en todas las bodegas, que el stock de cada producto es la suma de su
/// libro y que `contado` es lo que ese libro dice (ADR 0007), lo de «Siempre cuadra» de las ventas
/// de las anulaciones y de las deudas (`valores.md` de la 006, la 009, la 010 y la 011, en
/// [`ventas::DESCUADRES`], [`hechas::DESCUADRES`] y [`clientes::DESCUADRES`]), que lo vendido de cada
/// día es lo que responde `ventas_del_dia`, que lo que responde `cuenta_de` suma la deuda de cada
/// cliente, y que el resumen y las ganancias son los de la segunda cuenta de [`resumen::Libros`]
/// (`valores.md` de la 015). También que el plan y lo pagado de cada bodega son los de su libro
/// ([`panel::DESCUADRES`], ADR 0014), y que ninguna consulta de `mb_tienda` ve el costo de una compra anulada
/// ([`compras::descuadres`], spec 023). Va dentro de [`Prueba`]; una prueba que no la usa la crea al empezar.
pub struct Saldos {
    conexion: PgConnectOptions,
    /// Las bodegas vienen de antes de la 020: su plan pudo cambiar sin dejar fila.
    vienen_de_antes: AtomicBool,
}

/// Los productos que no cuadran. Del libro solo valen las filas en la forma en que se vende hoy.
const DESCUADRES: &str = "
    SELECT format('%s|%s: hay %s, contado %s; su libro dice %s, contado %s',
                  right(p.bodega_id::text, 1), right(p.id::text, 2),
                  p.stock, p.contado, libro.stock, libro.contado)
      FROM productos p,
           LATERAL (
               SELECT coalesce(sum(m.cambio), 0) AS stock,
                      coalesce((array_agg(m.motivo IS DISTINCT FROM 'cambio_de_forma'
                                          ORDER BY m.version DESC)
                                FILTER (WHERE m.tipo IN ('llegada', 'correccion')))[1],
                               false) AS contado
                 FROM movimientos_stock m
                WHERE m.bodega_id = p.bodega_id AND m.producto_id = p.id
                  AND m.por_kilo = (p.se_vende_por = 'kilo')) AS libro
     WHERE p.stock <> libro.stock OR p.contado <> libro.contado
     ORDER BY 1";

impl Saldos {
    pub fn de(conexion: &PgConnectOptions) -> Self {
        Self {
            conexion: conexion.clone(),
            vienen_de_antes: AtomicBool::new(false),
        }
    }

    async fn descuadres(
        conexion: &PgConnectOptions,
        vienen_de_antes: bool,
    ) -> Result<Vec<String>, sqlx::Error> {
        let mut directa = PgConnection::connect_with(conexion).await?;
        let mut dicen = Vec::new();
        for (que, consulta) in [
            ("el stock no cuadra con su libro", DESCUADRES),
            ("las ventas no cuadran", ventas::DESCUADRES),
            ("las anulaciones no cuadran", hechas::DESCUADRES),
            ("las deudas no cuadran", clientes::DESCUADRES),
        ] {
            let filas = sqlx::query(consulta).fetch_all(&mut directa).await?;
            dicen.extend(
                filas
                    .iter()
                    .map(|f| format!("{que}: {}", f.get::<&str, _>(0))),
            );
        }
        dicen.extend(compras::descuadres(&mut directa).await?);
        // Una base que no llegó a la 0017 no tiene ese libro.
        let hay_libro = "SELECT to_regclass('pagos_suscripcion') IS NOT NULL";
        if sqlx::query(hay_libro).fetch_one(&mut directa).await?.get(0) {
            let filas = sqlx::query(panel::DESCUADRES)
                .bind(vienen_de_antes)
                .fetch_all(&mut directa)
                .await?;
            dicen.extend(filas.iter().map(|f| {
                let fila: &str = f.get(0);
                format!("la suscripción no cuadra con su libro: {fila}")
            }));
        }
        let dias = sqlx::query(hechas::POR_DIA).fetch_all(&mut directa).await?;
        let deudas = sqlx::query(pagos::POR_BODEGA)
            .fetch_all(&mut directa)
            .await?;
        let libros = Libros::leer(&mut directa).await?;
        directa.close().await?;
        if !deudas.is_empty() {
            let deudas = deudas.iter().map(|f| (f.get(0), f.get(1), f.get(2)));
            dicen.extend(Self::cuentas_que_no_cuadran(conexion, deudas.collect()).await?);
        }
        if !dias.is_empty() {
            let dias = dias
                .iter()
                .map(|f| {
                    let suma = Suma {
                        ventas: f.get(2),
                        vendido: Dinero::centimos(f.get(3)),
                        anuladas: f.get(4),
                        anulado: Dinero::centimos(f.get(5)),
                    };
                    (f.get(0), f.get(1), suma)
                })
                .collect();
            dicen.extend(Self::dias_que_no_cuadran(conexion, dias).await?);
        }
        dicen.extend(Self::resumenes_que_no_cuadran(conexion, libros).await?);
        Ok(dicen)
    }

    /// Los días en que `ventas_del_dia`, con el rol de la tienda, dice otra cosa que las tablas.
    async fn dias_que_no_cuadran(
        conexion: &PgConnectOptions,
        dias: Vec<(Uuid, String, Suma)>,
    ) -> Result<Vec<String>, sqlx::Error> {
        let grupo = PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy_with(conexion.clone().username("mb_tienda"));
        let base = Base::desde_grupos(grupo.clone(), grupo.clone());
        let preguntar = tokio::spawn(async move {
            let mut dicen = Vec::new();
            for (bodega, dia, suma) in dias {
                let mut lectura = base.leer(bodega).await?;
                let pagina = lectura
                    .ventas_del_dia(Some(hechas::dia(&dia)), None)
                    .await?;
                let responde = pagina.map(|p| p.suma);
                if responde != Some(suma) {
                    let bodega = bodega.to_string();
                    let bodega = &bodega[bodega.len() - 1..];
                    dicen.push(format!(
                        "lo vendido no cuadra: {bodega}|{dia}: responde {responde:?} y es {suma:?}"
                    ));
                }
            }
            Ok(dicen)
        });
        let resultado = preguntar.await;
        grupo.close().await;
        match resultado {
            Ok(dicen) => dicen,
            Err(fallo) => panic!("{:?}", texto_de(&*fallo.into_panic())),
        }
    }
}

impl Saldos {
    /// Los clientes a los que `cuenta_de`, con el rol de la tienda, les suma otra cosa que `deuda`.
    async fn cuentas_que_no_cuadran(
        conexion: &PgConnectOptions,
        bodegas: Vec<(Uuid, Vec<Uuid>, Vec<i64>)>,
    ) -> Result<Vec<String>, sqlx::Error> {
        let grupo = PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy_with(conexion.clone().username("mb_tienda"));
        let base = Base::desde_grupos(grupo.clone(), grupo.clone());
        let preguntar = tokio::spawn(async move {
            let mut dicen = Vec::new();
            for (bodega, clientes, deudas) in bodegas {
                let mut lectura = base.leer(bodega).await?;
                for (cliente, deuda) in clientes.into_iter().zip(deudas) {
                    let suma = pagos::lo_que_suma(&mut lectura, cliente).await?;
                    if suma != deuda {
                        let [bodega, cliente] = [bodega, cliente].map(|id| id.to_string());
                        dicen.push(format!(
                            "la cuenta no cuadra: {}|{}: responde movimientos que suman {suma} y \
                             debe {deuda}",
                            &bodega[35..],
                            &cliente[34..]
                        ));
                    }
                }
            }
            Ok(dicen)
        });
        let resultado = preguntar.await;
        grupo.close().await;
        match resultado {
            Ok(dicen) => dicen,
            Err(fallo) => panic!("{:?}", texto_de(&*fallo.into_panic())),
        }
    }
}

impl Saldos {
    /// Lo que el resumen de cada bodega, con el rol de la tienda, dice distinto que la segunda cuenta:
    /// hoy, y el último día en que pasó algo. Un resumen que falla es un descuadre más: no tapa los
    /// otros.
    async fn resumenes_que_no_cuadran(
        conexion: &PgConnectOptions,
        libros: Libros,
    ) -> Result<Vec<String>, sqlx::Error> {
        let grupo = PgPoolOptions::new()
            .max_connections(1)
            .connect_lazy_with(conexion.clone().username("mb_tienda"));
        let base = Base::desde_grupos(grupo.clone(), grupo.clone());
        let preguntar = tokio::spawn(async move {
            let mut dicen = Vec::new();
            for bodega in libros.bodegas() {
                let corta = bodega.to_string().split_off(35);
                let mut lectura = base.leer(bodega).await?;
                let lista = lectura.ventas_del_dia(None, None).await?;
                let hoy = lista.map(|lista| lista.hoy).unwrap_or_default();
                match lectura.hoy().await {
                    Ok(dia) if escrito(dia_numero(dia)) == hoy => {}
                    otro => dicen.push(format!(
                        "el resumen no cuadra: {corta}: para él hoy es {otro:?}, y es {hoy}"
                    )),
                }
                drop(lectura);
                let hoy = numero_de(&hoy);
                let ultimo = libros.ultimo_dia(bodega).filter(|dia| *dia < hoy);
                for dia in [Some(hoy), ultimo].into_iter().flatten() {
                    let texto = escrito(dia);
                    let mut lectura = base.leer(bodega).await?;
                    let lista = lectura
                        .ventas_del_dia(Some(hechas::dia(&texto)), None)
                        .await?
                        .ok_or(sqlx::Error::RowNotFound)?;
                    drop(lectura);
                    let de_la_lista = (lista.suma.ventas, lista.suma.vendido);
                    let descuadres = match intentar_ver(&base, bodega, &texto).await {
                        Ok(vista) => vista.descuadres(&libros.contar(bodega, dia), de_la_lista),
                        Err(fallo) => vec![datos::motivo(&fallo)],
                    };
                    let descuadres = descuadres.into_iter();
                    dicen.extend(
                        descuadres.map(|d| format!("el resumen no cuadra: {corta}|{texto}: {d}")),
                    );
                }
            }
            Ok(dicen)
        });
        let resultado = preguntar.await;
        grupo.close().await;
        match resultado {
            Ok(dicen) => dicen,
            Err(fallo) => panic!("{:?}", texto_de(&*fallo.into_panic())),
        }
    }
}

/// Lo que dice un `panic!`.
fn texto_de(fallo: &(dyn std::any::Any + Send)) -> Option<&str> {
    let texto = fallo.downcast_ref::<String>().map(String::as_str);
    texto.or_else(|| fallo.downcast_ref::<&str>().copied())
}

impl Drop for Saldos {
    fn drop(&mut self) {
        // Si la prueba ya falló, lo que hay que leer es ese fallo.
        if std::thread::panicking() {
            return;
        }
        let conexion = self.conexion.clone();
        let vienen_de_antes = self.vienen_de_antes.load(Ordering::Relaxed);
        // En un hilo aparte: aquí se está dentro de un runtime, y no se puede esperar a otro.
        let resultado = std::thread::spawn(move || {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap()
                .block_on(async {
                    let consulta = Self::descuadres(&conexion, vienen_de_antes);
                    tokio::time::timeout(Duration::from_secs(60), consulta).await
                })
        })
        .join();
        match resultado {
            Ok(Ok(Ok(descuadres))) => assert!(
                descuadres.is_empty(),
                "lo guardado no cuadra: {descuadres:#?}"
            ),
            otro => panic!("no se pudo comprobar si lo guardado cuadra: {otro:?}"),
        }
    }
}

pub struct Prueba {
    pub base: Base,
    pub tienda: PgPool,
    pub plataforma: PgPool,
    pub admin: PgPool,
    conexion: PgConnectOptions,
    saldos: Saldos,
}

pub fn preparar(conexion: PgConnectOptions) -> Prueba {
    let grupo = |maximo, opciones| {
        PgPoolOptions::new()
            .max_connections(maximo)
            .connect_lazy_with(opciones)
    };
    let tienda = grupo(2, conexion.clone().username("mb_tienda"));
    let plataforma = grupo(8, conexion.clone().username("mb_plataforma"));
    Prueba {
        base: Base::desde_grupos(tienda.clone(), plataforma.clone()),
        tienda,
        plataforma,
        admin: grupo(1, conexion.clone()),
        saldos: Saldos::de(&conexion),
        conexion,
    }
}

impl Prueba {
    /// Las bodegas se sembraron en una base de antes de la 020, donde el plan se cambiaba sin dejar
    /// fila. Solo para las pruebas que migran una.
    pub fn vienen_de_antes_de_la_020(&self) {
        self.saldos.vienen_de_antes.store(true, Ordering::Relaxed);
    }

    pub async fn sql(&self, orden: &str) {
        sqlx::raw_sql(AssertSqlSafe(orden.to_owned()))
            .execute(&self.admin)
            .await
            .unwrap();
    }

    pub async fn texto(&self, consulta: &str) -> String {
        sqlx::query(AssertSqlSafe(consulta.to_owned()))
            .fetch_one(&self.admin)
            .await
            .unwrap()
            .get(0)
    }

    pub async fn textos(&self, consulta: &str) -> Vec<String> {
        sqlx::query(AssertSqlSafe(consulta.to_owned()))
            .fetch_all(&self.admin)
            .await
            .unwrap()
            .iter()
            .map(|fila| fila.get(0))
            .collect()
    }

    /// El código de hoy lee y escribe las columnas de la 0015 y la 0016. Para sembrar con él una base
    /// de antes, se le prestan, con sus permisos. Hay que quitarlas antes de migrar. Van al final de
    /// su fila: una foto sacada con ellas puestas, vacías, sirve para comparar después de migrar.
    pub async fn prestar_las_columnas_de_la_017(&self) {
        self.sql(
            "ALTER TABLE productos ADD COLUMN minimo bigint, ADD COLUMN vence date,
                                   ADD COLUMN foto uuid;
             ALTER TABLE movimientos_stock ADD COLUMN vence date;
             GRANT INSERT (minimo, vence), UPDATE (minimo, vence, foto) ON productos TO mb_tienda;
             GRANT INSERT (vence) ON movimientos_stock TO mb_tienda",
        )
        .await;
    }

    pub async fn quitar_las_columnas_de_la_017(&self) {
        self.sql(
            "ALTER TABLE productos DROP COLUMN minimo, DROP COLUMN vence, DROP COLUMN foto;
             ALTER TABLE movimientos_stock DROP COLUMN vence",
        )
        .await;
    }

    /// Lo mismo con las dos de la 0019: el código de hoy las lee al tomar el candado. En la bodega
    /// prestada nadie está en «Solo ver». Hay que quitarlas antes de sacar una foto y de migrar.
    pub async fn prestar_las_columnas_de_la_022(&self) {
        self.sql(
            "ALTER TABLE bodegas
                 ADD COLUMN suscripcion_en timestamptz NOT NULL DEFAULT now(),
                 ADD COLUMN solo_ver_desde timestamptz NOT NULL DEFAULT now() + interval '20 days'",
        )
        .await;
    }

    pub async fn quitar_las_columnas_de_la_022(&self) {
        self.sql("ALTER TABLE bodegas DROP COLUMN suscripcion_en, DROP COLUMN solo_ver_desde")
            .await;
    }

    /// Lo mismo con las de la 0020 y la 0021: el código de hoy mira si alguien quedó fuera por el plan, y
    /// al vender y al recibir escribe quién entregó y de qué llegada es un costo. En la bodega prestada
    /// nadie quedó fuera. Hay que quitarlas antes de sacar una foto o de mirar los permisos, y de migrar.
    pub async fn prestar_las_columnas_de_la_023(&self) {
        self.sql(
            "ALTER TABLE usuarios ADD COLUMN nombre text,
                                  ADD COLUMN por_plan boolean NOT NULL DEFAULT false;
             GRANT UPDATE (por_plan) ON usuarios TO mb_plataforma;
             GRANT SELECT (bodega_id, id, rol, activo, nombre) ON usuarios TO mb_tienda;
             ALTER TABLE costos ADD COLUMN llegada_id uuid;
             GRANT INSERT (llegada_id) ON costos TO mb_tienda;
             DO $$ BEGIN
                 IF to_regclass('ventas') IS NOT NULL THEN
                     ALTER TABLE ventas ADD COLUMN entrego_id uuid;
                     GRANT INSERT (entrego_id) ON ventas TO mb_tienda;
                 END IF;
             END $$",
        )
        .await;
    }

    pub async fn quitar_las_columnas_de_la_023(&self) {
        self.sql(
            "ALTER TABLE usuarios DROP COLUMN nombre, DROP COLUMN por_plan;
             REVOKE SELECT (bodega_id, id, rol, activo) ON usuarios FROM mb_tienda;
             ALTER TABLE costos DROP COLUMN llegada_id;
             ALTER TABLE IF EXISTS ventas DROP COLUMN entrego_id",
        )
        .await;
    }

    /// Las bodegas A y B, cada una con su dueño y una sesión.
    pub async fn sembrar(&self) {
        for (bodega, nombre, dueno, celular, huella) in [
            (A, "Bodega inventada A", DUENO_A, CELULAR_A, HUELLA_A),
            (B, "Bodega inventada B", DUENO_B, CELULAR_B, HUELLA_B),
        ] {
            sqlx::query("INSERT INTO bodegas (id, nombre) VALUES ($1, $2)")
                .bind(bodega)
                .bind(nombre)
                .execute(&self.admin)
                .await
                .unwrap();
            self.sembrar_persona(bodega, dueno, celular, "dueno").await;
            self.sembrar_sesion(bodega, dueno, DISPOSITIVO, &huella)
                .await;
        }
    }

    pub async fn sembrar_persona(&self, bodega: Uuid, id: Uuid, celular: &str, rol: &str) {
        sqlx::query(
            "INSERT INTO usuarios (bodega_id, id, celular, rol, pin_hash)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(bodega)
        .bind(id)
        .bind(celular)
        .bind(rol)
        .bind(PIN_HASH)
        .execute(&self.admin)
        .await
        .unwrap();
    }

    pub async fn sembrar_sesion(
        &self,
        bodega: Uuid,
        usuario: Uuid,
        dispositivo: Uuid,
        huella: &Huella,
    ) {
        sqlx::query(
            "INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(bodega)
        .bind(usuario)
        .bind(dispositivo)
        .bind(&huella[..])
        .execute(&self.admin)
        .await
        .unwrap();
    }

    /// Un producto a 380 céntimos. Su código son 13 cifras con `id`, y su versión es `id`.
    pub async fn sembrar_producto(&self, bodega: Uuid, id: u128, nombre: &str, vende: &str) {
        sqlx::query(
            "INSERT INTO productos (bodega_id, id, nombre, se_vende_por, precio, codigo, version)
             VALUES ($1, $2, $3, $4, 380, $5, $6)",
        )
        .bind(bodega)
        .bind(Uuid::from_u128(id))
        .bind(nombre)
        .bind(vende)
        .bind(format!("{id:013}"))
        .bind(i64::try_from(id).unwrap())
        .execute(&self.admin)
        .await
        .unwrap();
    }

    /// Todo lo guardado, como texto.
    pub async fn foto(&self) -> Vec<String> {
        let mut todo = self.foto_sin_anular().await;
        let anulado = "SELECT 'anulaciones' || t::text FROM anulaciones t
                       UNION ALL
                       SELECT concat_ws(' ', 'devuelve', bodega_id, id, anula) FROM movimientos_stock
                        WHERE anula IS NOT NULL ORDER BY 1";
        todo.extend(self.textos(anulado).await);
        let fiado = "SELECT 'clientes' || t::text FROM clientes t
                     UNION ALL SELECT 'cuentas' || t::text FROM movimientos_cuenta t
                     UNION ALL
                     SELECT concat_ws(' ', 'fiada', bodega_id, id, cliente_id) FROM ventas
                      WHERE cliente_id IS NOT NULL ORDER BY 1";
        todo.extend(self.textos(fiado).await);
        let modelos = "SELECT concat_ws(' ', 'modelo', bodega_id, id, modelo) FROM sesiones
                        WHERE modelo IS NOT NULL ORDER BY 1";
        todo.extend(self.textos(modelos).await);
        let marcadas = "SELECT concat_ws(' ', 'cierre', bodega_id, id, cierre) FROM ventas
                         WHERE cierre IS NOT NULL
                        UNION ALL
                        SELECT concat_ws(' ', 'apartada', bodega_id, id, apartada_en) FROM sesiones
                         WHERE apartada_en IS NOT NULL
                        UNION ALL
                        SELECT concat_ws(' ', 'revisadas', id, revisadas_hasta) FROM bodegas
                         WHERE revisadas_hasta <> 0 ORDER BY 1";
        todo.extend(self.textos(marcadas).await);
        // Una base que no llegó a la 0019 no las tiene, y ahí no agrega nada.
        let solo_ver = "SELECT concat_ws(' ', 'solo ver', id, fila ->> 'suscripcion_en',
                                         fila ->> 'solo_ver_desde')
                          FROM bodegas b, LATERAL (SELECT to_jsonb(b) AS fila) AS f
                         WHERE fila ? 'suscripcion_en' ORDER BY 1";
        todo.extend(self.textos(solo_ver).await);
        // Tampoco las de la 0020 y la 0021. Aquí, solo donde dicen algo.
        let vendedores = "SELECT concat_ws(' ', 'vendedor', bodega_id, id, fila ->> 'nombre',
                                           fila ->> 'por_plan')
                            FROM usuarios u, LATERAL (SELECT to_jsonb(u) AS fila) AS f
                           WHERE fila ->> 'nombre' IS NOT NULL OR (fila ->> 'por_plan')::boolean
                          UNION ALL
                          SELECT concat_ws(' ', 'entrego', bodega_id, id, fila ->> 'entrego_id')
                            FROM ventas v, LATERAL (SELECT to_jsonb(v) AS fila) AS f
                           WHERE fila ->> 'entrego_id' IS NOT NULL
                          UNION ALL
                          SELECT concat_ws(' ', 'de la llegada', bodega_id, producto_id, version,
                                           fila ->> 'llegada_id')
                            FROM costos c, LATERAL (SELECT to_jsonb(c) AS fila) AS f
                           WHERE fila ->> 'llegada_id' IS NOT NULL ORDER BY 1";
        todo.extend(self.textos(vendedores).await);
        if self
            .texto("SELECT (to_regclass('compras_anuladas') IS NOT NULL)::text")
            .await
            == "true"
        {
            let anuladas = "SELECT 'compra anulada' || t::text FROM compras_anuladas t ORDER BY 1";
            todo.extend(self.textos(anuladas).await);
        }
        todo
    }

    /// Lo mismo, sin lo que agregan las migraciones desde la octava: así se compara una base de
    /// antes.
    pub async fn foto_sin_anular(&self) -> Vec<String> {
        self.textos(
            "SELECT 'bodegas' || (to_jsonb(t) - 'revisadas_hasta' - 'suscripcion_en'
                                            - 'solo_ver_desde')::text FROM bodegas t
             UNION ALL SELECT 'usuarios' || (to_jsonb(t) - 'nombre' - 'por_plan')::text FROM usuarios t
             UNION ALL SELECT 'sesiones' || (to_jsonb(t) - 'modelo' - 'apartada_en')::text FROM sesiones t
             UNION ALL SELECT 'productos' || t::text FROM productos t
             UNION ALL SELECT 'movimientos' || (to_jsonb(t) - 'anula')::text
                         FROM movimientos_stock t
             UNION ALL SELECT 'costos' || (to_jsonb(t) - 'llegada_id')::text FROM costos t
             UNION ALL SELECT 'compras' || t::text FROM compras t
             UNION ALL SELECT 'ventas' || (to_jsonb(t) - 'cliente_id' - 'cierre' - 'entrego_id')::text
                         FROM ventas t
             UNION ALL SELECT 'lineas' || t::text FROM venta_lineas t
             UNION ALL SELECT 'bitacora' || t::text FROM bitacora t
             UNION ALL SELECT 'intentos' || t::text FROM intentos_ingreso t
             ORDER BY 1",
        )
        .await
    }

    /// Versión física de la fila de una sesión: cambia con cualquier escritura.
    pub async fn escritura_de(&self, huella: &Huella) -> String {
        sqlx::query("SELECT xmin::text || ' ' || usada_en::text FROM sesiones WHERE huella = $1")
            .bind(&huella[..])
            .fetch_one(&self.admin)
            .await
            .unwrap()
            .get(0)
    }

    /// La bitácora: `bodega|usuario|dispositivo|acción|objeto|antes|después`, con el final de
    /// cada identificador y `-` donde está vacío.
    pub async fn bitacora(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), right(usuario_id::text, 2),
                              coalesce(right(dispositivo::text, 1), '-'), accion,
                              coalesce(right(objeto::text, 2), '-'),
                              coalesce(antes::text, '-'), coalesce(despues::text, '-'))
               FROM bitacora ORDER BY 1",
        )
        .await
    }

    /// `versión códigos_propios` de una bodega.
    pub async fn contadores(&self, bodega: Uuid) -> String {
        self.texto(&format!(
            "SELECT version || ' ' || codigos_propios FROM bodegas WHERE id = '{bodega}'"
        ))
        .await
    }

    /// Primer byte, en hexadecimal, de cada sesión que cumple la condición.
    pub async fn sesiones(&self, condicion: &str) -> Vec<String> {
        self.textos(&format!(
            "SELECT encode(substr(huella, 1, 1), 'hex') FROM sesiones WHERE {condicion} ORDER BY 1"
        ))
        .await
    }

    /// Otra [`Base`] con sitio para `cuantas` transacciones de tienda abiertas a la vez.
    pub fn base_ancha(&self, cuantas: u32) -> Base {
        let tienda = PgPoolOptions::new()
            .max_connections(cuantas)
            .connect_lazy_with(self.conexion.clone().username("mb_tienda"));
        Base::desde_grupos(tienda, self.plataforma.clone())
    }

    /// Una conexión aparte, para dejar algo bloqueado mientras corre lo que se prueba.
    pub async fn directa(&self, rol: &str) -> PgConnection {
        PgConnection::connect_with(&self.conexion.clone().username(rol))
            .await
            .unwrap()
    }

    /// Cuántas consultas que dicen `texto` esperan un candado que tiene la prueba con el rol `de`, directamente o detrás
    /// de otra que lo espera. Mientras lo tiene, esa conexión no hace nada más.
    ///
    /// No basta con que esperen algo: la limpieza automática de PostgreSQL toma un momento una tabla entera al
    /// achicarla, y quien va a escribir ahí se detiene mucho antes de llegar al candado.
    pub async fn tras_un_candado(&self, de: &str, texto: &str) -> i64 {
        let consulta = "WITH RECURSIVE fila (pid, espera) AS (
                 SELECT pid, false FROM pg_stat_activity
                  WHERE datname = current_database() AND usename = $1
                    AND state = 'idle in transaction'
                 UNION
                 SELECT a.pid, true FROM fila f, pg_stat_activity a
                  WHERE a.datname = current_database() AND a.wait_event_type = 'Lock'
                    AND f.pid = ANY (pg_blocking_pids(a.pid)))
             SELECT count(DISTINCT pid) FROM fila JOIN pg_stat_activity a USING (pid)
              WHERE espera AND position($2 IN a.query) > 0";
        sqlx::query(consulta)
            .bind(de)
            .bind(texto)
            .fetch_one(&self.admin)
            .await
            .unwrap()
            .get(0)
    }

    /// Vuelve cuando `tarea` terminó o cuando hay `cuantas` consultas detrás de un candado de la prueba, que lo tomó
    /// como `mb_migra`.
    pub async fn hasta_que_espere<T>(&self, tarea: &JoinHandle<T>, cuantas: i64) {
        self.hasta_que_espere_a("mb_migra", tarea, cuantas).await;
    }

    /// Lo mismo, si la prueba lo tomó con otro rol.
    pub async fn hasta_que_espere_a<T>(&self, de: &str, tarea: &JoinHandle<T>, cuantas: i64) {
        for _ in 0..3000 {
            let esperando = self.tras_un_candado(de, "").await;
            if tarea.is_finished() || esperando >= cuantas {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("en 30 segundos ni terminó ni se quedó esperando");
    }
}

/// Lanza un pedido por cada elemento con la bodega tomada desde fuera, y no la suelta hasta que
/// todos están esperando: así se cruzan siempre. Devuelve las respuestas en el mismo orden.
pub async fn a_la_vez<P, R, F>(
    prueba: &Prueba,
    bodega: Uuid,
    pedidos: Vec<P>,
    hacer: impl Fn(Base, P) -> F,
) -> Vec<R>
where
    R: Send + 'static,
    F: Future<Output = R> + Send + 'static,
{
    cruzar(prueba, bodega, pedidos, hacer, false).await
}

/// Como [`a_la_vez`] con dos pedidos, pero el segundo sale cuando el primero ya espera: los dos
/// se cruzan y PostgreSQL deja pasar antes al que llegó antes. Así se prueba cada orden aparte.
pub async fn en_ese_orden<P, R, F>(
    prueba: &Prueba,
    bodega: Uuid,
    pedidos: [P; 2],
    hacer: impl Fn(Base, P) -> F,
) -> [R; 2]
where
    R: Send + std::fmt::Debug + 'static,
    F: Future<Output = R> + Send + 'static,
{
    let respuestas = cruzar(prueba, bodega, pedidos.into(), hacer, true).await;
    respuestas.try_into().unwrap()
}

/// Como [`en_ese_orden`] con cuantos sean.
pub async fn en_fila<P, R, F>(
    prueba: &Prueba,
    bodega: Uuid,
    pedidos: Vec<P>,
    hacer: impl Fn(Base, P) -> F,
) -> Vec<R>
where
    R: Send + 'static,
    F: Future<Output = R> + Send + 'static,
{
    cruzar(prueba, bodega, pedidos, hacer, true).await
}

async fn cruzar<P, R, F>(
    prueba: &Prueba,
    bodega: Uuid,
    pedidos: Vec<P>,
    hacer: impl Fn(Base, P) -> F,
    en_fila: bool,
) -> Vec<R>
where
    R: Send + 'static,
    F: Future<Output = R> + Send + 'static,
{
    let cuantos = pedidos.len();
    let base = prueba.base_ancha(u32::try_from(cuantos).unwrap());
    let mut candado = prueba.directa("mb_migra").await;
    sqlx::query("BEGIN").execute(&mut candado).await.unwrap();
    sqlx::query("SELECT id FROM bodegas WHERE id = $1 FOR UPDATE")
        .bind(bodega)
        .execute(&mut candado)
        .await
        .unwrap();
    let mut tareas: Vec<JoinHandle<R>> = Vec::new();
    for pedido in pedidos {
        tareas.push(tokio::spawn(hacer(base.clone(), pedido)));
        if en_fila {
            let van = i64::try_from(tareas.len()).unwrap();
            prueba.hasta_que_espere(&tareas[0], van).await;
        }
    }
    prueba
        .hasta_que_espere(&tareas[0], i64::try_from(cuantos).unwrap())
        .await;
    let adelantadas = tareas.iter().filter(|t| t.is_finished()).count();
    sqlx::query("COMMIT").execute(&mut candado).await.unwrap();
    let mut respuestas = Vec::new();
    for tarea in tareas {
        respuestas.push(tarea.await.unwrap());
    }
    assert_eq!(adelantadas, 0, "alguna no esperó a las demás");
    respuestas
}

pub fn celular(texto: &str) -> Celular {
    Celular::leer(texto).unwrap()
}

pub async fn alta(
    base: &Base,
    bodega: Uuid,
    nombre: &str,
    celular: &str,
    huella: Huella,
) -> Result<ResultadoAlta, datos::Error> {
    base.dar_de_alta(Alta {
        bodega,
        nombre: &NombreBodega::leer(nombre).unwrap(),
        celular: &Celular::leer(celular).unwrap(),
        pin_hash: PIN_HASH,
        dispositivo: DISPOSITIVO,
        modelo: None,
        huella: &huella,
    })
    .await
}

pub fn sin_permiso<T>(resultado: Result<T, sqlx::Error>) -> bool {
    matches!(resultado, Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("42501"))
}

/// Cómo es cada tabla, columna, regla y función, y quién puede qué. Sin quién la creó: eso cambia con el
/// que migra.
pub const COMO_ES: &str = "SELECT concat_ws(' ', 'tabla', c.relname, c.relkind, c.relrowsecurity,
                                         c.relforcerowsecurity)
      FROM pg_class c
     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind <> 'i'
    UNION ALL
    SELECT concat_ws(' ', 'permiso', table_name, column_name, grantee, privilege_type)
      FROM information_schema.column_privileges
     WHERE table_schema = 'public' AND grantee IN ('mb_tienda', 'mb_plataforma')
    UNION ALL
    SELECT concat_ws(' ', 'columna', a.attrelid::regclass, a.attname, format_type(a.atttypid, a.atttypmod),
                     CASE WHEN a.attnotnull THEN 'obligatoria' END, pg_get_expr(d.adbin, d.adrelid))
      FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid
      LEFT JOIN pg_attrdef d ON d.adrelid = a.attrelid AND d.adnum = a.attnum
     WHERE c.relnamespace = 'public'::regnamespace AND c.relkind = 'r' AND a.attnum > 0
       AND NOT a.attisdropped
    UNION ALL SELECT concat_ws(' ', 'indice', indexdef) FROM pg_indexes WHERE schemaname = 'public'
    UNION ALL
    SELECT concat_ws(' ', 'condicion', conrelid::regclass, conname, pg_get_constraintdef(oid))
      FROM pg_constraint WHERE connamespace = 'public'::regnamespace
    UNION ALL
    SELECT concat_ws(' ', 'disparador', tgrelid::regclass, pg_get_triggerdef(oid))
      FROM pg_trigger WHERE NOT tgisinternal
    UNION ALL SELECT 'regla ' || p::text FROM pg_policies p
    UNION ALL
    SELECT concat_ws(' ', 'funcion', proname, prosecdef, proconfig, prosrc)
      FROM pg_proc WHERE pronamespace = 'public'::regnamespace
     ORDER BY 1";
