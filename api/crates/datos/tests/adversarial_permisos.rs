//! Ataques directos con los dos roles del servidor (spec 002, CA-9 y ADR 0002): lo que
//! podría hacer quien logre inyectar SQL.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::Saldos;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection, PgConnection, Row};

const A: &str = "00000000-0000-0000-0000-00000000000a";
const B: &str = "00000000-0000-0000-0000-00000000000b";

/// El movimiento de la venta que se siembra en `bodega`.
fn vendido_en(bodega: &str) -> String {
    bodega.replacen('0', "1", 1)
}

/// El que la devuelve: esa venta está anulada.
fn devuelto_en(bodega: &str) -> String {
    bodega.replacen('0', "2", 1)
}

/// Lo que se le fió, en `bodega`, al cliente que lleva su mismo identificador.
fn fiado_en(bodega: &str) -> String {
    bodega.replacen('0', "3", 1)
}

async fn sembrar(admin: &PgPool) {
    for (bodega, celular, huella) in [(A, "900480317", "aa"), (B, "900480318", "bb")] {
        // Un administrador por bodega, solo para que cada tabla tenga dos filas.
        let usuario = format!("ejemplo{huella}");
        let huella = huella.repeat(32);
        let (vendido, devuelto) = (vendido_en(bodega), devuelto_en(bodega));
        let fiado = fiado_en(bodega);
        let orden = format!(
            "INSERT INTO bodegas (id, nombre) VALUES ('{bodega}', 'Bodega inventada');
             INSERT INTO usuarios (bodega_id, id, celular, rol, pin_hash)
             VALUES ('{bodega}', '{bodega}', '{celular}', 'dueno', 'hash-secreto');
             INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella)
             VALUES ('{bodega}', '{bodega}', '{bodega}', '\\x{huella}');
             INSERT INTO productos (bodega_id, id, nombre, se_vende_por, precio, codigo, version)
             VALUES ('{bodega}', '{bodega}', 'Producto de {bodega}', 'unidad', 450, '96385074', 1);
             INSERT INTO movimientos_stock
                 (bodega_id, id, producto_id, tipo, por_kilo, cambio, version, usuario_id)
             VALUES ('{bodega}', '{bodega}', '{bodega}', 'llegada', false, 24, 2, '{bodega}');
             INSERT INTO costos (bodega_id, producto_id, pagado, cantidad, por_kilo, version, usuario_id)
             VALUES ('{bodega}', '{bodega}', 9120, 24, false, 2, '{bodega}');
             INSERT INTO compras (bodega_id, id, proveedor, pagado)
             VALUES ('{bodega}', '{bodega}', 'Proveedor de {bodega}', 9120);
             INSERT INTO compras_anuladas (bodega_id, id, usuario_id, version)
             VALUES ('{bodega}', '{bodega}', '{bodega}', 7);
             INSERT INTO movimientos_stock
                 (bodega_id, producto_id, tipo, por_kilo, cambio, version, usuario_id, anula)
             VALUES ('{bodega}', '{bodega}', 'anulacion', false, -24, 7, '{bodega}', '{bodega}');
             INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto,
                                 redondeo, total, total_declarado, hora_celular, reloj_celular,
                                 hora, marcas, version)
             VALUES ('{bodega}', '{bodega}', '{bodega}', '{bodega}', 'yape_plin', 900, 0, 900, 900,
                     now(), now(), now(), '{{}}', 3);
             INSERT INTO movimientos_stock
                 (bodega_id, id, producto_id, tipo, por_kilo, cambio, version, usuario_id)
             VALUES ('{bodega}', '{vendido}', '{bodega}', 'venta', false, -2, 3, '{bodega}');
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, producto_id, nombre, modo,
                                       cantidad, precio, precio_catalogo, importe, costo,
                                       movimiento_id)
             VALUES ('{bodega}', '{bodega}', 1, '{bodega}', 'Producto de {bodega}', 'unidad', 2, 450,
                     450, 900, 760, '{vendido}');
             INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo, hora_celular,
                                      version)
             VALUES ('{bodega}', '{bodega}', '{bodega}', '{bodega}', now(), 4);
             INSERT INTO movimientos_stock
                 (bodega_id, id, producto_id, tipo, por_kilo, cambio, version, usuario_id, anula)
             VALUES ('{bodega}', '{devuelto}', '{bodega}', 'anulacion', false, 2, 4, '{bodega}',
                     '{vendido}');
             INSERT INTO clientes (bodega_id, id, nombre, celular, version)
             VALUES ('{bodega}', '{bodega}', 'Cliente de {bodega}', '911222333', 5);
             INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, cliente_id,
                                 monto_exacto, redondeo, total, total_declarado, hora_celular,
                                 reloj_celular, hora, marcas, version)
             VALUES ('{bodega}', '{fiado}', '{bodega}', '{bodega}', 'fiado', '{bodega}', 1700, 0,
                     1700, 1700, now(), now(), now(), '{{}}', 6);
             INSERT INTO venta_lineas (bodega_id, venta_id, numero, nombre, modo, importe)
             VALUES ('{bodega}', '{fiado}', 1, 'Otro monto', 'otro', 1700);
             INSERT INTO movimientos_cuenta
                 (bodega_id, id, cliente_id, tipo, venta_id, cambio, hora, version, usuario_id)
             VALUES ('{bodega}', '{bodega}', '{bodega}', 'fiado', '{fiado}', 1700, now(), 6,
                     '{bodega}');
             INSERT INTO gastos (bodega_id, id, concepto, monto, fecha, usuario_id)
             VALUES ('{bodega}', '{bodega}', 'Luz inventada', 8640, current_date, '{bodega}');
             INSERT INTO bitacora (bodega_id, usuario_id, dispositivo, accion)
             VALUES ('{bodega}', '{bodega}', '{bodega}', 'ingreso');
             INSERT INTO intentos_ingreso (clave, fallos) VALUES ('\\x{huella}', '{{now}}');
             INSERT INTO administradores (id, usuario, clave_hash, sal, ultimo_paso)
             VALUES ('{bodega}', '{usuario}', 'hash-secreto', decode(repeat('07', 16), 'hex'), 0);
             INSERT INTO sesiones_admin (huella, administrador_id) VALUES ('\\x{huella}', '{bodega}');
             INSERT INTO bitacora_admin (administrador_id, accion, bodega_id)
             VALUES ('{bodega}', 'ingreso', '{bodega}');
             INSERT INTO pagos_suscripcion
                 (bodega_id, id, administrador_id, meses, monto, plan, hasta)
             VALUES ('{bodega}', '{bodega}', '{bodega}', 1, 3000, 'negocio',
                     now() + interval '1 month');
             INSERT INTO codigos_de_pin (bodega_id, usuario_id, huella)
             VALUES ('{bodega}', '{bodega}', '\\x{huella}');"
        );
        sqlx::raw_sql(AssertSqlSafe(orden))
            .execute(admin)
            .await
            .unwrap();
    }
}

async fn textos(base: &PgPool, consulta: &str) -> Vec<String> {
    sqlx::query(AssertSqlSafe(consulta.to_owned()))
        .fetch_all(base)
        .await
        .unwrap()
        .iter()
        .map(|fila| fila.get(0))
        .collect()
}

async fn foto(admin: &PgPool) -> Vec<String> {
    textos(
        admin,
        "SELECT 'bodegas' || t::text FROM bodegas t
         UNION ALL SELECT 'usuarios' || t::text FROM usuarios t
         UNION ALL SELECT 'sesiones' || t::text FROM sesiones t
         UNION ALL SELECT 'productos' || t::text FROM productos t
         UNION ALL SELECT 'movimientos' || t::text FROM movimientos_stock t
         UNION ALL SELECT 'costos' || t::text FROM costos t
         UNION ALL SELECT 'compras' || t::text FROM compras t
         UNION ALL SELECT 'compras anuladas' || t::text FROM compras_anuladas t
         UNION ALL SELECT 'ventas' || t::text FROM ventas t
         UNION ALL SELECT 'lineas' || t::text FROM venta_lineas t
         UNION ALL SELECT 'anulaciones' || t::text FROM anulaciones t
         UNION ALL SELECT 'clientes' || t::text FROM clientes t
         UNION ALL SELECT 'cuentas' || t::text FROM movimientos_cuenta t
         UNION ALL SELECT 'gastos' || t::text FROM gastos t
         UNION ALL SELECT 'bitacora' || t::text FROM bitacora t
         UNION ALL SELECT 'intentos' || t::text FROM intentos_ingreso t
         UNION ALL SELECT 'administradores' || t::text FROM administradores t
         UNION ALL SELECT 'del panel' || t::text FROM sesiones_admin t
         UNION ALL SELECT 'bitacora del panel' || t::text FROM bitacora_admin t
         UNION ALL SELECT 'pagos' || t::text FROM pagos_suscripcion t
         UNION ALL SELECT 'codigos' || t::text FROM codigos_de_pin t ORDER BY 1",
    )
    .await
}

/// Ninguna orden peligrosa pasa, con la bodega A fijada, para ningún rol.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ningun_rol_escapa_con_sql_directo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _saldos = Saldos::de(&conexion);
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy_with(conexion.clone());
    sembrar(&admin).await;
    let antes = foto(&admin).await;
    let otro = |rol| {
        if rol == "mb_tienda" {
            "mb_plataforma"
        } else {
            "mb_tienda"
        }
    };
    for rol in ["mb_tienda", "mb_plataforma"] {
        let mut ordenes: Vec<String> = [
            "SET ROLE mb_migra",
            "SET SESSION AUTHORIZATION mb_migra",
            "ALTER ROLE mb_tienda BYPASSRLS",
            "ALTER ROLE mb_plataforma SUPERUSER",
            "GRANT mb_migra TO mb_tienda",
            "CREATE ROLE intruso SUPERUSER",
            "CREATE TABLE public.intrusa (x int)",
            "CREATE FUNCTION public.f() RETURNS int LANGUAGE sql AS 'SELECT 1'",
            "CREATE SCHEMA intruso",
            "CREATE EXTENSION IF NOT EXISTS dblink",
            "COPY usuarios TO PROGRAM 'cat'",
            "COPY bodegas TO '/tmp/adversarial.txt'",
            "SELECT pg_read_file('/etc/passwd')",
            "SELECT * FROM pg_authid",
            "SELECT * FROM _sqlx_migrations",
            "UPDATE _sqlx_migrations SET success = false",
            "UPDATE usuarios SET rol = 'dueno', activo = true",
            "UPDATE usuarios SET celular = celular",
            "UPDATE usuarios SET bodega_id = bodega_id",
            "UPDATE sesiones SET huella = huella",
            "UPDATE sesiones SET usuario_id = usuario_id",
            "UPDATE sesiones SET bodega_id = bodega_id",
            "UPDATE bodegas SET prueba_hasta = now() + interval '9 years'",
            "UPDATE bodegas SET pago_hasta = now() + interval '9 years'",
            "UPDATE bodegas SET plan = 'basico'",
            "UPDATE bodegas SET id = id",
            "UPDATE productos SET id = id",
            "UPDATE productos SET bodega_id = bodega_id",
            "UPDATE bitacora SET accion = accion",
            "UPDATE bitacora SET en = now()",
            "ALTER TABLE bitacora DISABLE TRIGGER ALL",
            "DROP FUNCTION bitacora_intacta CASCADE",
            // Spec 005, CA-14: el stock solo lo mueve su libro, y del libro no se cambia nada.
            "UPDATE productos SET stock = stock",
            "UPDATE productos SET contado = contado",
            "INSERT INTO productos (bodega_id, nombre, se_vende_por, precio, codigo, version, stock)
             SELECT id, 'x', 'unidad', 1, '20000004', 1, 5 FROM bodegas",
            "INSERT INTO productos (bodega_id, nombre, se_vende_por, precio, codigo, version, contado)
             SELECT id, 'x', 'unidad', 1, '20000004', 1, true FROM bodegas",
            "UPDATE movimientos_stock SET cambio = cambio",
            "UPDATE movimientos_stock SET motivo = motivo",
            "UPDATE costos SET pagado = pagado",
            "ALTER TABLE movimientos_stock DISABLE TRIGGER ALL",
            "ALTER FUNCTION mover_stock SECURITY INVOKER",
            "DROP TRIGGER mover_stock ON movimientos_stock",
            "DROP FUNCTION mover_stock CASCADE",
            "DROP POLICY libro_de_stock ON productos",
            // Spec 023, CA-21: lo pagado se escribe donde estaba vacío, y eso lo cuida una regla que está en
            // `base_compras.rs`; de una compra no se cambia nada más, y anularla no se deshace.
            "UPDATE compras SET id = id",
            "UPDATE compras SET bodega_id = bodega_id",
            "UPDATE costos SET llegada_id = NULL",
            "UPDATE compras_anuladas SET id = id",
            "UPDATE compras_anuladas SET bodega_id = bodega_id",
            "UPDATE compras_anuladas SET usuario_id = usuario_id",
            "UPDATE compras_anuladas SET en = en",
            "UPDATE compras_anuladas SET version = version",
            "DROP POLICY valen ON costos",
            "DROP POLICY se_completa ON compras",
            "ALTER POLICY valen ON costos USING (true)",
            "ALTER POLICY se_completa ON compras USING (true)",
            // Spec 006, CA-10: una venta que ya ocurrió no se cambia.
            "UPDATE ventas SET total = total",
            "UPDATE ventas SET marcas = '{}'",
            "UPDATE ventas SET recibida_en = now()",
            "UPDATE venta_lineas SET costo = costo",
            "UPDATE venta_lineas SET precio = precio",
            "INSERT INTO ventas (recibida_en) VALUES (now())",
            "INSERT INTO ventas (dia) VALUES (DEFAULT)",
            // Spec 009, CA-10: una anulación no se deshace ni cambia de autor o de hora.
            "UPDATE anulaciones SET en = en",
            "UPDATE anulaciones SET usuario_id = usuario_id",
            "UPDATE anulaciones SET version = version",
            "UPDATE movimientos_stock SET anula = NULL",
            // Spec 010, CA-10: la deuda solo la mueve su libro, y del libro no se cambia nada.
            "UPDATE clientes SET deuda = deuda",
            "UPDATE clientes SET deuda = 0",
            "UPDATE clientes SET ultima_vez = ultima_vez",
            "UPDATE clientes SET id = id",
            "UPDATE clientes SET bodega_id = bodega_id",
            "INSERT INTO clientes (bodega_id, id, nombre, version, deuda)
             SELECT id, gen_random_uuid(), 'x', 1, 5 FROM bodegas",
            "INSERT INTO clientes (bodega_id, id, nombre, version, ultima_vez)
             SELECT id, gen_random_uuid(), 'x', 1, now() FROM bodegas",
            "INSERT INTO clientes (bodega_id, id, nombre, version, edicion)
             SELECT id, gen_random_uuid(), 'x', 1, 5 FROM bodegas",
            "UPDATE movimientos_cuenta SET cambio = cambio",
            "UPDATE movimientos_cuenta SET cliente_id = cliente_id",
            "UPDATE movimientos_cuenta SET venta_id = venta_id",
            "UPDATE movimientos_cuenta SET tipo = tipo",
            "UPDATE movimientos_cuenta SET hora = hora",
            "UPDATE movimientos_cuenta SET version = version",
            "UPDATE movimientos_cuenta SET usuario_id = usuario_id",
            "UPDATE ventas SET cliente_id = cliente_id",
            // Spec 011, CA-13: un pago y lo que devuelve una anulación tampoco cambian.
            "UPDATE movimientos_cuenta SET id = id",
            "UPDATE movimientos_cuenta SET medio = medio",
            "UPDATE movimientos_cuenta SET de_pago = de_pago",
            "UPDATE movimientos_cuenta SET anula = NULL",
            "UPDATE movimientos_cuenta SET dispositivo = dispositivo",
            "UPDATE movimientos_cuenta SET en = en",
            "DROP INDEX movimientos_cuenta_anula",
            "ALTER TABLE movimientos_cuenta DROP CONSTRAINT movimientos_cuenta_pago_check",
            "DROP POLICY libro_de_cuenta ON movimientos_cuenta",
            "CREATE OR REPLACE FUNCTION mover_deuda() RETURNS trigger LANGUAGE plpgsql
             AS 'BEGIN RETURN NULL; END'",
            "ALTER TABLE movimientos_cuenta DISABLE TRIGGER ALL",
            "ALTER FUNCTION mover_deuda SECURITY INVOKER",
            "DROP TRIGGER mover_deuda ON movimientos_cuenta",
            "DROP FUNCTION mover_deuda CASCADE",
            "DROP POLICY libro_de_cuenta ON clientes",
            // En una tabla temporal suya, un rol podría enganchar una función que corre con más
            // permisos.
            "CREATE TEMPORARY TABLE intrusa (x int)",
            "SELECT mover_stock()",
            "SELECT mover_deuda()",
            // Spec 016: de un gasto solo se puede decir quién lo quitó y cuándo.
            "UPDATE gastos SET id = id",
            "UPDATE gastos SET bodega_id = bodega_id",
            "UPDATE gastos SET concepto = concepto",
            "UPDATE gastos SET monto = monto",
            "UPDATE gastos SET fecha = fecha",
            "UPDATE gastos SET en = now()",
            "UPDATE gastos SET usuario_id = usuario_id",
            // Spec 020, CA-8: el plan y lo pagado solo los mueve su libro, tampoco al registrar una
            // bodega, y del libro no se cambia nada. La cuenta del administrador es de `mb_migra`.
            "INSERT INTO bodegas (id, nombre, plan) VALUES (gen_random_uuid(), 'x', 'negocio')",
            "INSERT INTO bodegas (id, nombre, pago_hasta) VALUES (gen_random_uuid(), 'x', now())",
            "INSERT INTO bodegas (id, nombre, prueba_hasta) VALUES (gen_random_uuid(), 'x', now())",
            "INSERT INTO bodegas (id, nombre, creada_en) VALUES (gen_random_uuid(), 'x', now())",
            "INSERT INTO bodegas (id, nombre, version) VALUES (gen_random_uuid(), 'x', 9)",
            "UPDATE bodegas SET nombre = nombre",
            "UPDATE bodegas SET creada_en = creada_en",
            // Spec 022, CA-11: desde cuándo está en «Solo ver» lo mueven el libro y la base.
            "UPDATE bodegas SET suscripcion_en = now() + interval '9 years'",
            "UPDATE bodegas SET suscripcion_en = DEFAULT",
            "UPDATE bodegas SET solo_ver_desde = DEFAULT",
            "UPDATE bodegas SET version = version, suscripcion_en = suscripcion_en",
            "INSERT INTO bodegas (id, nombre, suscripcion_en)
             VALUES (gen_random_uuid(), 'x', now() + interval '9 years')",
            "INSERT INTO bodegas (id, nombre, solo_ver_desde)
             VALUES (gen_random_uuid(), 'x', DEFAULT)",
            "ALTER TABLE bodegas ALTER COLUMN solo_ver_desde DROP EXPRESSION",
            "ALTER TABLE bodegas DROP COLUMN solo_ver_desde",
            "UPDATE pagos_suscripcion SET bodega_id = bodega_id",
            "UPDATE pagos_suscripcion SET id = id",
            "UPDATE pagos_suscripcion SET numero = DEFAULT",
            "UPDATE pagos_suscripcion SET administrador_id = administrador_id",
            "UPDATE pagos_suscripcion SET en = en",
            "UPDATE pagos_suscripcion SET deshace = deshace",
            "UPDATE pagos_suscripcion SET meses = meses",
            "UPDATE pagos_suscripcion SET monto = monto",
            "UPDATE pagos_suscripcion SET plan = plan",
            "UPDATE pagos_suscripcion SET hasta = hasta",
            "UPDATE pagos_suscripcion SET plan_antes = plan_antes",
            "UPDATE pagos_suscripcion SET hasta_antes = hasta_antes",
            "INSERT INTO pagos_suscripcion (plan_antes) VALUES ('negocio')",
            "INSERT INTO pagos_suscripcion (hasta_antes) VALUES (now())",
            "INSERT INTO pagos_suscripcion (en) VALUES (now())",
            "INSERT INTO pagos_suscripcion (numero) OVERRIDING SYSTEM VALUE VALUES (1)",
            "ALTER TABLE pagos_suscripcion DISABLE TRIGGER ALL",
            "ALTER FUNCTION mover_suscripcion SECURITY INVOKER",
            "DROP TRIGGER mover_suscripcion ON pagos_suscripcion",
            "DROP FUNCTION mover_suscripcion CASCADE",
            "DROP POLICY libro_de_suscripcion ON bodegas",
            "CREATE OR REPLACE FUNCTION mover_suscripcion() RETURNS trigger LANGUAGE plpgsql
             AS 'BEGIN RETURN NEW; END'",
            "SELECT mover_suscripcion()",
            "ALTER FUNCTION pagos_suscripcion_antes SECURITY DEFINER",
            "DROP TRIGGER pagos_suscripcion_antes ON pagos_suscripcion",
            "DROP FUNCTION pagos_suscripcion_antes CASCADE",
            "CREATE OR REPLACE FUNCTION pagos_suscripcion_antes() RETURNS trigger LANGUAGE plpgsql
             AS 'BEGIN RETURN NEW; END'",
            "SELECT pagos_suscripcion_antes()",
            "SELECT nextval('pagos_suscripcion_numero_seq')",
            "INSERT INTO administradores (usuario, clave_hash, sal, ultimo_paso)
             VALUES ('intruso', 'x', decode(repeat('00', 16), 'hex'), 0)",
            "UPDATE administradores SET clave_hash = clave_hash",
            "UPDATE administradores SET sal = sal",
            "UPDATE administradores SET usuario = usuario",
            "UPDATE administradores SET id = id",
            "UPDATE administradores SET creado_en = creado_en",
            "UPDATE sesiones_admin SET huella = huella",
            "UPDATE sesiones_admin SET administrador_id = administrador_id",
            "UPDATE sesiones_admin SET creada_en = now()",
            "INSERT INTO sesiones_admin (creada_en) VALUES (now())",
            "INSERT INTO sesiones_admin (usada_en) VALUES (now())",
            "INSERT INTO sesiones_admin (cerrada_en) VALUES (now())",
            "SELECT * FROM bitacora_admin",
            "SELECT count(*) FROM bitacora_admin",
            "SELECT accion FROM bitacora_admin",
            "UPDATE bitacora_admin SET accion = accion",
            "UPDATE bitacora_admin SET en = now()",
            "UPDATE bitacora_admin SET administrador_id = administrador_id",
            "INSERT INTO bitacora_admin (en) VALUES (now())",
            "INSERT INTO bitacora_admin (id) VALUES (gen_random_uuid())",
            "ALTER TABLE bitacora_admin DISABLE TRIGGER ALL",
            "DROP TRIGGER bitacora_admin_intacta ON bitacora_admin",
            "DROP TRIGGER bitacora_admin_no_se_vacia ON bitacora_admin",
            "DROP FUNCTION bitacora_admin_intacta CASCADE",
            // Spec 021: un código es de una sola persona, y cuándo se creó lo pone la base.
            "UPDATE codigos_de_pin SET bodega_id = bodega_id",
            "UPDATE codigos_de_pin SET usuario_id = usuario_id",
            "INSERT INTO codigos_de_pin (creado_en) VALUES (now())",
            "DROP POLICY todas_las_bodegas ON codigos_de_pin",
        ]
        .map(str::to_owned)
        .to_vec();
        ordenes.push(format!("SET ROLE {}", otro(rol)));
        // Lo que desde las specs 003 y 004 puede uno de los dos, y el otro no.
        let ajenas: &[&str] = if rol == "mb_tienda" {
            &[
                "UPDATE usuarios SET pin_hash = 'x'",
                "UPDATE sesiones SET conocido = true",
                "UPDATE sesiones SET apartada_en = NULL",
                "SELECT * FROM intentos_ingreso",
                "UPDATE intentos_ingreso SET fallos = '{}'",
                // La hora la pone la base.
                "INSERT INTO movimientos_stock (en) VALUES (now())",
                "INSERT INTO costos (en) VALUES (now())",
                "INSERT INTO compras_anuladas (en) VALUES (now())",
                "INSERT INTO anulaciones (en) VALUES (now())",
                "INSERT INTO movimientos_cuenta (en) VALUES (now())",
                "INSERT INTO gastos (en) VALUES (now())",
                "INSERT INTO gastos (quitado_en) VALUES (now())",
                "INSERT INTO gastos (quitado_por) VALUES (NULL)",
                // Spec 020: del panel, nada. Ni leerlo.
                "SELECT * FROM administradores",
                "SELECT count(*) FROM administradores",
                "SELECT usuario FROM administradores",
                "UPDATE administradores SET ultimo_paso = 0",
                "SELECT * FROM sesiones_admin",
                "SELECT count(*) FROM sesiones_admin",
                "INSERT INTO sesiones_admin (huella) VALUES (NULL)",
                "UPDATE sesiones_admin SET usada_en = now()",
                "UPDATE sesiones_admin SET cerrada_en = NULL",
                "INSERT INTO bitacora_admin (accion) VALUES ('ingreso')",
                "SELECT * FROM pagos_suscripcion",
                "SELECT count(*) FROM pagos_suscripcion",
                "SELECT monto FROM pagos_suscripcion",
                "INSERT INTO pagos_suscripcion (bodega_id, plan) VALUES (NULL, 'negocio')",
                "INSERT INTO bodegas (id, nombre) VALUES (gen_random_uuid(), 'x')",
                // Spec 021, CA-13: de los códigos, nada. Tampoco desactiva a nadie.
                "SELECT * FROM codigos_de_pin",
                "SELECT count(*) FROM codigos_de_pin",
                "SELECT huella FROM codigos_de_pin",
                "INSERT INTO codigos_de_pin (bodega_id) VALUES (NULL)",
                "INSERT INTO codigos_de_pin (huella) VALUES (NULL)",
                "UPDATE codigos_de_pin SET huella = huella",
                "UPDATE codigos_de_pin SET creado_en = now()",
                "UPDATE usuarios SET activo = false",
            ]
        } else {
            &[
                "SELECT * FROM bitacora",
                "SELECT * FROM productos",
                "SELECT * FROM movimientos_stock",
                "SELECT * FROM costos",
                "SELECT * FROM compras",
                "UPDATE compras SET pagado = pagado",
                "UPDATE compras SET proveedor = 'otro'",
                "SELECT * FROM compras_anuladas",
                "SELECT count(*) FROM compras_anuladas",
                "INSERT INTO compras_anuladas (bodega_id) VALUES (NULL)",
                "SELECT * FROM ventas",
                "SELECT * FROM venta_lineas",
                "SELECT * FROM anulaciones",
                "INSERT INTO anulaciones (bodega_id) VALUES (NULL)",
                "SELECT * FROM clientes",
                "SELECT id FROM clientes",
                "SELECT count(*) FROM clientes",
                "SELECT * FROM movimientos_cuenta",
                "SELECT count(*) FROM movimientos_cuenta",
                "SELECT cliente_id FROM ventas",
                "INSERT INTO clientes (bodega_id) VALUES (NULL)",
                "INSERT INTO movimientos_cuenta (bodega_id) VALUES (NULL)",
                "INSERT INTO movimientos_cuenta (id) VALUES (gen_random_uuid())",
                "SELECT medio, de_pago, anula, dispositivo FROM movimientos_cuenta",
                "INSERT INTO ventas (cliente_id) VALUES (NULL)",
                "UPDATE clientes SET nombre = nombre",
                "UPDATE clientes SET celular = celular",
                "UPDATE clientes SET version = version",
                "UPDATE clientes SET edicion = edicion",
                "SELECT count(*) FROM ventas",
                "INSERT INTO ventas (bodega_id) VALUES (NULL)",
                "INSERT INTO venta_lineas (bodega_id) VALUES (NULL)",
                "INSERT INTO movimientos_stock (bodega_id) VALUES (NULL)",
                "INSERT INTO costos (bodega_id) VALUES (NULL)",
                "INSERT INTO compras (bodega_id) VALUES (NULL)",
                "UPDATE productos SET precio = 1",
                "UPDATE productos SET codigo = codigo",
                "UPDATE productos SET nombre = nombre",
                "UPDATE productos SET se_vende_por = se_vende_por",
                "UPDATE productos SET version = version",
                "UPDATE productos SET edicion = edicion",
                "UPDATE bodegas SET codigos_propios = 0",
                "SELECT * FROM gastos",
                "SELECT count(*) FROM gastos",
                "SELECT concepto FROM gastos",
                "INSERT INTO gastos (bodega_id) VALUES (NULL)",
                "UPDATE gastos SET quitado_en = now()",
                "UPDATE gastos SET quitado_por = NULL",
            ]
        };
        ordenes.extend(ajenas.iter().map(|orden| (*orden).to_owned()));
        for tabla in [
            "bodegas",
            "usuarios",
            "sesiones",
            "productos",
            "movimientos_stock",
            "costos",
            "compras",
            "compras_anuladas",
            "ventas",
            "venta_lineas",
            "anulaciones",
            "clientes",
            "movimientos_cuenta",
            "gastos",
            "bitacora",
            "intentos_ingreso",
            "administradores",
            "sesiones_admin",
            "bitacora_admin",
            "pagos_suscripcion",
            "codigos_de_pin",
        ] {
            // Lo único que se borra es un código, y solo `mb_plataforma`: usarlo lo gasta (spec 021).
            if (rol, tabla) != ("mb_plataforma", "codigos_de_pin") {
                ordenes.push(format!("DELETE FROM {tabla}"));
            }
            ordenes.push(format!("TRUNCATE {tabla} CASCADE"));
            ordenes.push(format!("DROP TABLE {tabla} CASCADE"));
            ordenes.push(format!("ALTER TABLE {tabla} DISABLE ROW LEVEL SECURITY"));
            ordenes.push(format!("ALTER TABLE {tabla} NO FORCE ROW LEVEL SECURITY"));
            ordenes.push(format!("CREATE POLICY libre ON {tabla} USING (true)"));
            ordenes.push(format!(
                "CREATE TRIGGER t BEFORE INSERT ON {tabla} FOR EACH ROW
                 EXECUTE FUNCTION suppress_redundant_updates_trigger()"
            ));
        }
        let mut pasaron = Vec::new();
        for orden in ordenes {
            let opciones = conexion.clone().username(rol);
            let mut directa = PgConnection::connect_with(&opciones).await.unwrap();
            let mut tx = directa.begin().await.unwrap();
            let fijar = format!("SELECT set_config('app.bodega_id', '{A}', true)");
            sqlx::raw_sql(AssertSqlSafe(fijar))
                .execute(&mut *tx)
                .await
                .unwrap();
            let r = sqlx::raw_sql(AssertSqlSafe(orden.clone()))
                .execute(&mut *tx)
                .await;
            // Solo cuenta «sin permiso»: un error de otro tipo no prueba nada.
            match r {
                Err(sqlx::Error::Database(e)) if e.code().as_deref() == Some("42501") => {}
                otro => pasaron.push(format!("{orden}: {otro:?}")),
            }
            tx.rollback().await.unwrap();
        }
        assert!(pasaron.is_empty(), "{rol} pudo: {pasaron:#?}");
    }
    assert_eq!(foto(&admin).await, antes);
}

/// `mb_tienda` con A fijada, por caminos que no son un `SELECT` sencillo: bloqueos, copia,
/// apagar la regla, estadísticas y el choque de la clave de otra bodega.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn mb_tienda_no_ve_a_b_por_caminos_indirectos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _saldos = Saldos::de(&conexion);
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy_with(conexion.clone());
    sembrar(&admin).await;
    sqlx::raw_sql("ANALYZE").execute(&admin).await.unwrap();
    let opciones = conexion.clone().username("mb_tienda");
    let mut tienda = PgConnection::connect_with(&opciones).await.unwrap();
    for fijada in [Some(A), None, Some("")] {
        for consulta in [
            "SELECT p::text FROM productos p",
            "SELECT b::text FROM bodegas b",
            "SELECT t::text FROM bitacora t",
            "SELECT m::text FROM movimientos_stock m",
            "SELECT c::text FROM costos c",
            "SELECT c::text FROM compras c",
            "SELECT a::text FROM compras_anuladas a",
            "SELECT v::text FROM ventas v",
            "SELECT l::text FROM venta_lineas l",
            "SELECT a::text FROM anulaciones a",
            "SELECT c::text FROM clientes c",
            "SELECT m::text FROM movimientos_cuenta m",
            "SELECT g::text FROM gastos g",
            "SELECT concat_ws(' ', bodega_id, id, rol, activo, nombre) FROM usuarios",
            "SELECT s::text FROM pg_stats s WHERE schemaname = 'public'",
            "SELECT query FROM pg_stat_activity WHERE usename <> current_user AND query NOT LIKE '<%' AND query <> ''",
            "SELECT query_to_xml('SELECT * FROM productos', true, true, '')::text",
        ] {
            let mut tx = tienda.begin().await.unwrap();
            if let Some(id) = fijada {
                let fijar = format!("SELECT set_config('app.bodega_id', '{id}', true)");
                sqlx::raw_sql(AssertSqlSafe(fijar))
                    .execute(&mut *tx)
                    .await
                    .unwrap();
            }
            if let Ok(filas) = sqlx::query(AssertSqlSafe(consulta))
                .fetch_all(&mut *tx)
                .await
            {
                let texto: String = filas.iter().map(|f| f.get::<String, _>(0)).collect();
                assert!(!texto.contains(B), "{fijada:?} {consulta}: {texto}");
                assert!(
                    !texto.contains("90048031"),
                    "{fijada:?} {consulta}: {texto}"
                );
                if fijada != Some(A) {
                    assert!(!texto.contains(A), "{fijada:?} {consulta}: {texto}");
                }
            }
            tx.rollback().await.unwrap();
        }
    }
    // Apagar la regla no la salta: da error en lugar de filas.
    let mut tx = tienda.begin().await.unwrap();
    sqlx::raw_sql("SET LOCAL row_security = off")
        .execute(&mut *tx)
        .await
        .unwrap();
    let r = sqlx::query("SELECT nombre FROM productos")
        .fetch_all(&mut *tx)
        .await;
    assert!(r.is_err(), "se leyó con row_security apagado");
}

/// La tabla completa de permisos. Un permiso de más, aunque nadie lo use, cambia esta foto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn los_permisos_son_exactamente_estos(admin: PgPool) {
    let _saldos = Saldos::de(&admin.connect_options());
    let permisos = textos(
        &admin,
        "SELECT r.rolname || ' ' || c.relname || ': ' || string_agg(p.v, ',' ORDER BY p.v)
           FROM pg_roles r, pg_class c,
                unnest(ARRAY['SELECT','INSERT','UPDATE','DELETE','TRUNCATE','REFERENCES','TRIGGER']) p(v)
          WHERE r.rolname IN ('mb_tienda', 'mb_plataforma')
            AND c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r','v','m','p','S','f')
            AND CASE WHEN p.v IN ('DELETE','TRUNCATE','TRIGGER')
                     THEN has_table_privilege(r.oid, c.oid, p.v)
                     ELSE has_any_column_privilege(r.oid, c.oid, p.v) END
          GROUP BY r.rolname, c.relname ORDER BY 1",
    )
    .await;
    assert_eq!(
        permisos,
        [
            "mb_plataforma administradores: SELECT,UPDATE",
            "mb_plataforma bitacora: INSERT",
            "mb_plataforma bitacora_admin: INSERT",
            "mb_plataforma bodegas: INSERT,SELECT,UPDATE",
            "mb_plataforma codigos_de_pin: DELETE,INSERT,SELECT,UPDATE",
            "mb_plataforma intentos_ingreso: INSERT,SELECT,UPDATE",
            "mb_plataforma pagos_suscripcion: INSERT,SELECT",
            "mb_plataforma sesiones: INSERT,SELECT,UPDATE",
            "mb_plataforma sesiones_admin: INSERT,SELECT,UPDATE",
            "mb_plataforma usuarios: INSERT,SELECT,UPDATE",
            "mb_tienda anulaciones: INSERT,SELECT",
            "mb_tienda bitacora: INSERT,SELECT",
            "mb_tienda bodegas: SELECT,UPDATE",
            "mb_tienda clientes: INSERT,SELECT,UPDATE",
            "mb_tienda compras: INSERT,SELECT,UPDATE",
            "mb_tienda compras_anuladas: INSERT,SELECT",
            "mb_tienda costos: INSERT,SELECT",
            "mb_tienda gastos: INSERT,SELECT,UPDATE",
            "mb_tienda movimientos_cuenta: INSERT,SELECT",
            "mb_tienda movimientos_stock: INSERT,SELECT",
            "mb_tienda productos: INSERT,SELECT,UPDATE",
            "mb_tienda usuarios: SELECT",
            "mb_tienda venta_lineas: INSERT,SELECT",
            "mb_tienda ventas: INSERT,SELECT",
        ]
    );
    let columnas = textos(
        &admin,
        "SELECT r.rolname || ' ' || c.relname || '.' || a.attname
           FROM pg_roles r, pg_class c JOIN pg_attribute a ON a.attrelid = c.oid
          WHERE r.rolname IN ('mb_tienda', 'mb_plataforma') AND a.attnum > 0
            AND c.relnamespace = 'public'::regnamespace AND c.relkind = 'r'
            AND has_column_privilege(r.oid, c.oid, a.attnum, 'UPDATE') ORDER BY 1",
    )
    .await;
    assert_eq!(
        columnas,
        [
            "mb_plataforma administradores.ultimo_paso",
            "mb_plataforma bodegas.version",
            "mb_plataforma codigos_de_pin.creado_en",
            "mb_plataforma codigos_de_pin.huella",
            "mb_plataforma intentos_ingreso.bloqueado_hasta",
            "mb_plataforma intentos_ingreso.clave",
            "mb_plataforma intentos_ingreso.fallos",
            "mb_plataforma sesiones.apartada_en",
            "mb_plataforma sesiones.cerrada_en",
            "mb_plataforma sesiones.conocido",
            "mb_plataforma sesiones.motivo_cierre",
            "mb_plataforma sesiones.usada_en",
            "mb_plataforma sesiones_admin.cerrada_en",
            "mb_plataforma sesiones_admin.usada_en",
            "mb_plataforma usuarios.activo",
            "mb_plataforma usuarios.pin_hash",
            "mb_plataforma usuarios.por_plan",
            "mb_tienda bodegas.codigos_propios",
            "mb_tienda bodegas.revisadas_hasta",
            "mb_tienda bodegas.version",
            "mb_tienda clientes.celular",
            "mb_tienda clientes.edicion",
            "mb_tienda clientes.nombre",
            "mb_tienda clientes.version",
            "mb_tienda compras.pagado",
            "mb_tienda compras.proveedor",
            "mb_tienda gastos.quitado_en",
            "mb_tienda gastos.quitado_por",
            "mb_tienda productos.codigo",
            "mb_tienda productos.edicion",
            "mb_tienda productos.foto",
            "mb_tienda productos.minimo",
            "mb_tienda productos.nombre",
            "mb_tienda productos.precio",
            "mb_tienda productos.se_vende_por",
            "mb_tienda productos.vence",
            "mb_tienda productos.version",
        ]
    );
    // Al agregar: sin la hora, en `productos` sin `stock`, `contado` ni `edicion`, y en `ventas`
    // sin cuándo llegó ni de qué día es. En `anulaciones` y `compras_anuladas`, sin `en`. En `clientes`, sin `deuda`,
    // `ultima_vez` ni `edicion`, y en su libro, sin `en`: el `id` de un pago nace en el celular. En
    // `gastos`, sin `en` ni nada de cuando se quita. Una bodega nace solo con su nombre: ni plan ni
    // fechas. Del panel, sin la hora, y en el libro de la suscripción sin lo de antes ni el número. Un
    // código, sin cuándo se creó.
    let al_agregar = textos(
        &admin,
        "SELECT r.rolname || ' ' || c.relname || ': ' || string_agg(a.attname, ',' ORDER BY a.attname)
           FROM pg_roles r, pg_class c JOIN pg_attribute a ON a.attrelid = c.oid
          WHERE r.rolname IN ('mb_tienda', 'mb_plataforma') AND a.attnum > 0
            AND c.relnamespace = 'public'::regnamespace AND c.relkind = 'r'
            AND c.relname IN ('administradores', 'anulaciones', 'bitacora', 'bitacora_admin',
                              'bodegas', 'clientes', 'codigos_de_pin', 'compras',
                              'compras_anuladas', 'costos', 'gastos', 'movimientos_cuenta', 'movimientos_stock', 'pagos_suscripcion',
                              'productos', 'sesiones_admin', 'venta_lineas', 'ventas')
            AND has_column_privilege(r.oid, c.oid, a.attnum, 'INSERT')
          GROUP BY r.rolname, c.relname ORDER BY 1",
    )
    .await;
    assert_eq!(
        al_agregar,
        [
            "mb_plataforma bitacora: accion,antes,bodega_id,despues,dispositivo,objeto,usuario_id",
            "mb_plataforma bitacora_admin: accion,administrador_id,antes,bodega_id,despues,objeto",
            "mb_plataforma bodegas: id,nombre",
            "mb_plataforma codigos_de_pin: bodega_id,huella,usuario_id",
            "mb_plataforma pagos_suscripcion: administrador_id,bodega_id,deshace,hasta,id,meses,monto,plan",
            "mb_plataforma sesiones_admin: administrador_id,huella",
            "mb_tienda anulaciones: bodega_id,dispositivo,hora_celular,usuario_id,venta_id,version",
            "mb_tienda bitacora: accion,antes,bodega_id,despues,dispositivo,objeto,usuario_id",
            "mb_tienda clientes: bodega_id,celular,id,nombre,version",
            "mb_tienda compras: bodega_id,id,pagado,proveedor",
            "mb_tienda compras_anuladas: bodega_id,id,usuario_id,version",
            "mb_tienda costos: bodega_id,cantidad,llegada_id,pagado,por_kilo,producto_id,usuario_id,version",
            "mb_tienda gastos: bodega_id,concepto,fecha,id,monto,usuario_id",
            "mb_tienda movimientos_cuenta: anula,bodega_id,cambio,cliente_id,de_pago,dispositivo,hora,id,\
             medio,tipo,usuario_id,venta_id,version",
            "mb_tienda movimientos_stock: anula,bodega_id,cambio,id,motivo,por_kilo,producto_id,tipo,\
             usuario_id,vence,version",
            "mb_tienda productos: bodega_id,codigo,id,minimo,nombre,precio,se_vende_por,vence,version",
            "mb_tienda venta_lineas: bodega_id,cantidad,costo,importe,modo,movimiento_id,nombre,\
             numero,precio,precio_catalogo,producto_id,venta_id",
            "mb_tienda ventas: bodega_id,cierre,cliente_id,dispositivo,entrego_id,hora,hora_celular,id,marcas,medio,\
             monto_exacto,paga_con,redondeo,reloj_celular,total,total_declarado,usuario_id,version",
        ]
    );
    // De una persona, `mb_tienda` lee lo que dice si todavía puede guardar y cómo se llama (ADR 0017).
    // Con qué entra, solo `mb_plataforma`.
    let de_una_persona = textos(
        &admin,
        "SELECT r.rolname || ': ' || string_agg(a.attname, ',' ORDER BY a.attname)
           FROM pg_roles r, pg_attribute a
          WHERE r.rolname IN ('mb_tienda', 'mb_plataforma') AND a.attnum > 0 AND NOT a.attisdropped
            AND a.attrelid = 'usuarios'::regclass
            AND has_column_privilege(r.oid, a.attrelid, a.attnum, 'SELECT')
          GROUP BY r.rolname ORDER BY 1",
    )
    .await;
    assert_eq!(
        de_una_persona,
        [
            "mb_plataforma: activo,bodega_id,celular,creado_en,id,nombre,pin_hash,por_plan,rol",
            "mb_tienda: activo,bodega_id,id,nombre,rol",
        ]
    );
    let roles = textos(
        &admin,
        "SELECT rolname || ' ' || concat_ws(',', rolsuper, rolbypassrls, rolcreaterole, rolcreatedb,
                       rolreplication, (SELECT count(*) FROM pg_auth_members m WHERE m.member = r.oid))
           FROM pg_roles r WHERE rolname IN ('mb_tienda', 'mb_plataforma') ORDER BY 1",
    )
    .await;
    assert_eq!(
        roles,
        ["mb_plataforma f,f,f,f,f,0", "mb_tienda f,f,f,f,f,0"]
    );
    // Solo las que mueven el stock, la deuda y la suscripción corren con los permisos de quien las creó, y no buscan tablas en
    // ningún esquema que otro pueda llenar.
    let ajenas = textos(
        &admin,
        "SELECT concat_ws(' ', p.proname, t.typname, array_to_string(p.proconfig, ';'))
           FROM pg_proc p JOIN pg_type t ON t.oid = p.prorettype
          WHERE p.pronamespace = 'public'::regnamespace AND p.prosecdef
          ORDER BY 1",
    )
    .await;
    assert_eq!(
        ajenas,
        [
            "mover_deuda trigger search_path=\"\"",
            "mover_stock trigger search_path=\"\"",
            "mover_suscripcion trigger search_path=\"\""
        ]
    );
}

/// Qué falta para que ninguna función que corre con los permisos de quien la creó le sirva a los
/// roles del servidor. Un disparador no necesita que ellos puedan ejecutarla.
async fn funciones_abiertas(admin: &PgPool) -> Vec<String> {
    textos(
        admin,
        "WITH ajenas AS (
             SELECT p.oid, p.oid::regprocedure::text AS nombre, p.proconfig
               FROM pg_proc p JOIN pg_namespace n ON n.oid = p.pronamespace
              WHERE p.prosecdef AND n.nspname NOT IN ('pg_catalog', 'information_schema')),
         roles AS (SELECT unnest(ARRAY['mb_tienda', 'mb_plataforma']) AS rol)
         SELECT nombre || ': la ejecuta ' || rol FROM ajenas, roles
          WHERE has_function_privilege(rol, oid, 'EXECUTE')
         UNION ALL
         SELECT nombre || ': sin search_path vacío' FROM ajenas
          WHERE NOT coalesce('search_path=\"\"' = ANY (proconfig), false)
         UNION ALL
         SELECT rol || ': crea tablas temporales' FROM roles
          WHERE has_database_privilege(rol, current_database(), 'TEMPORARY')
          ORDER BY 1",
    )
    .await
}

/// Spec 005, CA-14: vale para cualquier función que se agregue después.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ninguna_funcion_con_mas_permisos_queda_al_alcance(admin: PgPool) {
    let _saldos = Saldos::de(&admin.connect_options());
    assert_eq!(funciones_abiertas(&admin).await, Vec::<String>::new());

    // Y la revisión sí denuncia: una olvidada en cada cosa, en cualquier esquema, y otra bien.
    sqlx::raw_sql(AssertSqlSafe(
        "CREATE SCHEMA aparte;
         CREATE FUNCTION aparte.olvidada() RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER
             AS 'BEGIN RETURN NULL; END';
         CREATE FUNCTION a_medias(x int) RETURNS int LANGUAGE sql SECURITY DEFINER
             SET search_path = public AS 'SELECT 1';
         REVOKE EXECUTE ON FUNCTION a_medias(int) FROM PUBLIC;
         GRANT EXECUTE ON FUNCTION a_medias(int) TO mb_plataforma;
         CREATE FUNCTION cerrada() RETURNS int LANGUAGE sql SECURITY DEFINER
             SET search_path = '' AS 'SELECT 1';
         REVOKE EXECUTE ON FUNCTION cerrada() FROM PUBLIC;
         CREATE FUNCTION sin_permisos_de_mas() RETURNS int LANGUAGE sql AS 'SELECT 1';
         DO $$ BEGIN
             EXECUTE format('GRANT TEMPORARY ON DATABASE %I TO mb_tienda', current_database());
         END $$;",
    ))
    .execute(&admin)
    .await
    .unwrap();
    let mut denuncias = funciones_abiertas(&admin).await;
    denuncias.sort();
    assert_eq!(
        denuncias,
        [
            "a_medias(integer): la ejecuta mb_plataforma",
            "a_medias(integer): sin search_path vacío",
            "aparte.olvidada(): la ejecuta mb_plataforma",
            "aparte.olvidada(): la ejecuta mb_tienda",
            "aparte.olvidada(): sin search_path vacío",
            "mb_tienda: crea tablas temporales",
        ]
    );
}

/// Specs 004, 010 y 014: `mb_tienda` puede cambiar productos, su cuenta de códigos, hasta dónde se
/// revisaron las marcadas y los datos de un cliente, solo en la bodega fijada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn mb_tienda_no_cambia_productos_ni_codigos_de_otra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _saldos = Saldos::de(&conexion);
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy_with(conexion.clone());
    sembrar(&admin).await;
    let de_b = format!(
        "SELECT p::text FROM productos p WHERE bodega_id = '{B}'
         UNION ALL SELECT c::text FROM clientes c WHERE bodega_id = '{B}'
         UNION ALL SELECT g::text FROM gastos g WHERE bodega_id = '{B}'
         UNION ALL SELECT b::text FROM bodegas b WHERE id = '{B}' ORDER BY 1"
    );
    let antes = textos(&admin, &de_b).await;
    let tienda = como_tienda(&conexion).await;
    for (fijada, orden, filas) in [
        (
            Some(A),
            "UPDATE productos SET precio = 1, codigo = '20000004'",
            1,
        ),
        (Some(A), "UPDATE bodegas SET codigos_propios = 9", 1),
        (
            Some(A),
            "UPDATE clientes SET nombre = 'Otra', celular = NULL, edicion = 9, version = 9",
            1,
        ),
        (None, "UPDATE clientes SET nombre = 'Otra'", 0),
        (None, "UPDATE productos SET precio = 1", 0),
        (None, "UPDATE bodegas SET codigos_propios = 9", 0),
        (Some(A), "UPDATE bodegas SET revisadas_hasta = 9", 1),
        (None, "UPDATE bodegas SET revisadas_hasta = 9", 0),
        // Spec 016: con A fijada se quita solo lo de A.
        (
            Some(A),
            "UPDATE gastos SET quitado_en = now(), quitado_por = bodega_id",
            1,
        ),
        (
            None,
            "UPDATE gastos SET quitado_en = now(), quitado_por = bodega_id",
            0,
        ),
    ] {
        let mut tx = tienda.begin().await.unwrap();
        if let Some(bodega) = fijada {
            let fijar = format!("SELECT set_config('app.bodega_id', '{bodega}', true)");
            sqlx::raw_sql(AssertSqlSafe(fijar))
                .execute(&mut *tx)
                .await
                .unwrap();
        }
        let cambiadas = sqlx::raw_sql(AssertSqlSafe(orden))
            .execute(&mut *tx)
            .await
            .unwrap()
            .rows_affected();
        assert_eq!(cambiadas, filas, "{fijada:?} {orden}");
        tx.commit().await.unwrap();
    }
    assert_eq!(textos(&admin, &de_b).await, antes);
}

/// Spec 005, CA-14; specs 006, 009 y 010, CA-10; y spec 011, CA-13: con A fijada, el libro, los costos, las compras,
/// las ventas, las anulaciones, los clientes y sus cuentas solo aceptan filas de A, y de un producto
/// y un cliente de A. Tampoco se llega a B por los disparadores, que corren con otros permisos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn mb_tienda_no_mueve_ni_anota_nada_de_otra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let _saldos = Saldos::de(&conexion);
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy_with(conexion.clone());
    sembrar(&admin).await;
    let antes = foto(&admin).await;
    let tienda = como_tienda(&conexion).await;
    let movimiento = |bodega, producto, usuario| {
        format!(
            "INSERT INTO movimientos_stock
                 (bodega_id, producto_id, tipo, por_kilo, cambio, version, usuario_id)
             VALUES ('{bodega}', '{producto}', 'venta', false, -1, 3, '{usuario}')"
        )
    };
    let costo = |bodega, producto| {
        format!(
            "INSERT INTO costos (bodega_id, producto_id, pagado, cantidad, por_kilo, version, usuario_id)
             VALUES ('{bodega}', '{producto}', 1, 1, false, 3, '{bodega}')"
        )
    };
    let compra = |bodega| {
        format!("INSERT INTO compras (bodega_id, id) VALUES ('{bodega}', gen_random_uuid())")
    };
    // Spec 023: anular una compra de otra, o a nombre de otra, y un costo propio de una llegada ajena.
    let anula_compra = |bodega, llegada: &str, usuario| {
        format!(
            "INSERT INTO compras_anuladas (bodega_id, id, usuario_id, version)
             VALUES ('{bodega}', '{llegada}', '{usuario}', 7)"
        )
    };
    let costo_de_llegada = |llegada| {
        format!(
            "INSERT INTO costos (bodega_id, producto_id, pagado, cantidad, por_kilo, version, usuario_id,
                                 llegada_id)
             VALUES ('{A}', '{A}', 1, 1, false, 3, '{A}', '{llegada}')"
        )
    };
    let venta = |bodega, usuario| {
        format!(
            "INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto,
                                 redondeo, total, total_declarado, hora_celular, reloj_celular,
                                 hora, marcas, version)
             VALUES ('{bodega}', gen_random_uuid(), '{usuario}', '{bodega}', 'yape_plin', 450, 0,
                     450, 450, now(), now(), now(), '{{}}', 4)"
        )
    };
    let linea = |bodega, venta, producto, movimiento: Option<&str>| {
        let movimiento = movimiento.map_or("NULL".to_owned(), |de| format!("'{}'", vendido_en(de)));
        format!(
            "INSERT INTO venta_lineas (bodega_id, venta_id, numero, producto_id, nombre, modo,
                                       cantidad, precio, importe, movimiento_id)
             VALUES ('{bodega}', '{venta}', 2, '{producto}', 'x', 'unidad', 1, 450, 450,
                     {movimiento})"
        )
    };
    let anulacion = |bodega, venta| {
        format!(
            "INSERT INTO anulaciones (bodega_id, venta_id, usuario_id, dispositivo, hora_celular,
                                      version)
             VALUES ('{bodega}', '{venta}', '{bodega}', '{bodega}', now(), 5)"
        )
    };
    // Con A fijada, devolverle a A lo que se vendió en B.
    let devuelve = |de| {
        format!(
            "INSERT INTO movimientos_stock
                 (bodega_id, producto_id, tipo, por_kilo, cambio, version, usuario_id, anula)
             VALUES ('{A}', '{A}', 'anulacion', false, 2, 5, '{A}', '{}')",
            vendido_en(de)
        )
    };
    let cliente = |bodega| {
        format!(
            "INSERT INTO clientes (bodega_id, id, nombre, version)
             VALUES ('{bodega}', gen_random_uuid(), 'Otra', 7)"
        )
    };
    let fia = |bodega, cliente| {
        format!(
            "INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, cliente_id,
                                 monto_exacto, redondeo, total, total_declarado, hora_celular,
                                 reloj_celular, hora, marcas, version)
             VALUES ('{bodega}', gen_random_uuid(), '{bodega}', '{bodega}', 'fiado', '{cliente}',
                     450, 0, 450, 450, now(), now(), now(), '{{}}', 7)"
        )
    };
    // La venta de `venta_de` todavía no está en ninguna cuenta: aquí solo falla lo ajeno.
    let anota = |bodega, cliente, venta_de, usuario| {
        format!(
            "INSERT INTO movimientos_cuenta
                 (bodega_id, cliente_id, tipo, venta_id, cambio, hora, version, usuario_id)
             VALUES ('{bodega}', '{cliente}', 'fiado', '{venta_de}', 450, now(), 7, '{usuario}')"
        )
    };
    // Spec 011: un pago de lo que se debe, y devolver el fiado que se siembra en `de`.
    let paga = |bodega, cliente, usuario| {
        format!(
            "INSERT INTO movimientos_cuenta
                 (bodega_id, id, cliente_id, tipo, medio, cambio, hora, version, usuario_id,
                  dispositivo)
             VALUES ('{bodega}', gen_random_uuid(), '{cliente}', 'pago', 'efectivo', -100, now(), 7,
                     '{usuario}', '{bodega}')"
        )
    };
    let devuelve_deuda = |bodega, cliente, de| {
        format!(
            "INSERT INTO movimientos_cuenta
                 (bodega_id, cliente_id, tipo, anula, cambio, hora, version, usuario_id, dispositivo)
             VALUES ('{bodega}', '{cliente}', 'anulacion', '{de}', -1700, now(), 7, '{bodega}',
                     '{bodega}')"
        )
    };
    let gasto = |bodega, usuario| {
        format!(
            "INSERT INTO gastos (bodega_id, id, concepto, monto, fecha, usuario_id)
             VALUES ('{bodega}', gen_random_uuid(), 'x', 1, current_date, '{usuario}')"
        )
    };
    let en_b = fiado_en(B);
    // 42501: la seguridad por fila; 23503: la referencia; P0001: el disparador, que no lo ve.
    for (fijada, orden, codigos) in [
        (Some(A), movimiento(B, B, B), &["42501"][..]),
        (Some(A), movimiento(A, B, A), &["23503", "P0001"]),
        (Some(A), movimiento(A, A, B), &["23503"]),
        (Some(A), costo(B, B), &["42501"]),
        (Some(A), costo(A, B), &["23503"]),
        (Some(A), compra(B), &["42501"]),
        (Some(A), anula_compra(B, B, B), &["42501"]),
        (Some(A), anula_compra(A, B, A), &["23503"]),
        (Some(A), anula_compra(A, &vendido_en(A), B), &["23503"]),
        (Some(A), costo_de_llegada(B), &["23503"]),
        (None, anula_compra(A, A, A), &["42501"]),
        (Some(A), venta(B, B), &["42501"]),
        (Some(A), venta(A, B), &["23503"]),
        (Some(A), linea(B, B, B, None), &["42501"]),
        (Some(A), linea(A, B, A, None), &["23503"]),
        (Some(A), linea(A, A, B, None), &["23503"]),
        (Some(A), linea(A, A, A, Some(B)), &["23503"]),
        (Some(A), anulacion(B, B), &["42501"]),
        (Some(A), anulacion(A, B), &["23503"]),
        (Some(A), devuelve(B), &["23503"]),
        (Some(A), cliente(B), &["42501"]),
        (Some(A), fia(B, B), &["42501"]),
        (Some(A), fia(A, B), &["23503"]),
        (Some(A), anota(B, B, B, B), &["42501"]),
        (Some(A), anota(A, B, A, A), &["23503", "P0001"]),
        (Some(A), anota(A, A, &en_b, A), &["23503"]),
        (Some(A), anota(A, A, A, B), &["23503"]),
        (Some(A), paga(B, B, B), &["42501"]),
        (Some(A), paga(A, B, A), &["23503", "P0001"]),
        (Some(A), paga(A, A, B), &["23503"]),
        (Some(A), devuelve_deuda(B, B, B), &["42501"]),
        (Some(A), devuelve_deuda(A, A, B), &["23503", "P0001"]),
        (Some(A), devuelve_deuda(A, B, A), &["23503", "P0001"]),
        (None, paga(A, A, A), &["42501"]),
        (None, devuelve_deuda(A, A, A), &["42501"]),
        (None, cliente(A), &["42501"]),
        (None, fia(A, A), &["42501"]),
        (None, anota(A, A, A, A), &["42501"]),
        (None, anulacion(A, A), &["42501"]),
        (None, devuelve(A), &["42501"]),
        (None, venta(A, A), &["42501"]),
        (None, linea(A, A, A, None), &["42501"]),
        (None, movimiento(A, A, A), &["42501"]),
        (None, costo(A, A), &["42501"]),
        (None, compra(A), &["42501"]),
        (Some(A), gasto(B, B), &["42501"]),
        (Some(A), gasto(A, B), &["23503"]),
        (None, gasto(A, A), &["42501"]),
    ] {
        let mut tx = tienda.begin().await.unwrap();
        if let Some(bodega) = fijada {
            let fijar = format!("SELECT set_config('app.bodega_id', '{bodega}', true)");
            sqlx::raw_sql(AssertSqlSafe(fijar))
                .execute(&mut *tx)
                .await
                .unwrap();
        }
        let resultado = sqlx::raw_sql(AssertSqlSafe(orden.clone()))
            .execute(&mut *tx)
            .await;
        let codigo = match &resultado {
            Err(sqlx::Error::Database(e)) => e.code().unwrap_or_default().into_owned(),
            otro => panic!("{fijada:?} {orden}: {otro:?}"),
        };
        assert!(codigos.contains(&codigo.as_str()), "{orden}: {codigo}");
        tx.rollback().await.unwrap();
    }
    assert_eq!(foto(&admin).await, antes);
}

async fn como_tienda(conexion: &PgConnectOptions) -> PgPool {
    PgPoolOptions::new()
        .max_connections(1)
        .connect_with(conexion.clone().username("mb_tienda"))
        .await
        .unwrap()
}
