//! Spec 023 con el programa de verdad. CA-13: ni el código, ni un PIN, ni el nombre, ni el celular de un vendedor
//! aparecen en registros, errores, direcciones o bitácoras. CA-2: quien no creó su PIN le cuesta al servidor lo
//! mismo que un número sin cuenta.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::cell::RefCell;

use comun::panel::*;
use comun::pin::*;
use comun::vendedores::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const DUENO: &str = "900000001";
const VECINO: &str = "900000003";
/// Nombres que no salen solos en ningún otro lado.
const NOMBRE: &str = "María Quilcahuaman";
const OTRO_NOMBRE: &str = "Rosa Huamaccto";

/// El programa, y todo error que fue dando.
struct Anota {
    programa: Programa,
    errores: RefCell<Vec<Respuesta>>,
}

impl Anota {
    fn arrancar(nombre: &str, prueba: &Prueba) -> Self {
        let archivo = archivo_de_clave(&format!("{nombre}.clave"), CLAVE);
        let mut programa = Programa::arrancar(
            nombre,
            &prueba.url("mb_tienda"),
            &prueba.url("mb_plataforma"),
            &[("CLAVE_PIN_ARCHIVO", &archivo)],
        );
        programa.esperar_que_escuche();
        Self {
            programa,
            errores: RefCell::default(),
        }
    }

    fn pide(&self, metodo: &str, ruta: &str, token: &str, cuerpo: Option<Value>) -> Respuesta {
        let token = (!token.is_empty()).then_some(token);
        self.programa.pedir(metodo, ruta, token, cuerpo)
    }

    /// Un pedido que tiene que dar ese error. El error se guarda para mirarlo al final.
    #[track_caller]
    fn falla(&self, estado: u16, r: Respuesta) {
        assert_eq!(r.estado, estado, "{}", r.texto);
        self.errores.borrow_mut().push(r);
    }
}

/// Un número como podría quedar escrito: seguido, en grupos o con guiones.
fn de_todas_formas(cifras: &str, grupo: usize) -> Vec<String> {
    let trozos: Vec<&str> = (0..cifras.len())
        .step_by(grupo)
        .map(|i| &cifras[i..(i + grupo).min(cifras.len())])
        .collect();
    vec![cifras.to_owned(), trozos.join(" "), trozos.join("-")]
}

/// Se hace de todo con dos vendedoras: bien, mal, y con la base que falla en cada paso con un error que trae la
/// fila entera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_nada_de_un_vendedor_en_lo_que_escribe_el_servidor(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let dueno = prueba.bodega_al_dia(1).await;
    prueba.con_dueno(3).await;
    let admin = prueba.con_administrador().await;
    let p = Anota::arrancar("ca13_vendedores", &prueba);
    let al_arrancar = p.programa.registro();
    let agrega = |n, nombre: &str, celular: &str, pin: &str| {
        let cuerpo = datos_de_vendedor(nombre, celular, pin);
        p.pide("PUT", &ruta_vendedor(n), &dueno, Some(cuerpo))
    };
    let codigo = |n, pin: &str| {
        p.pide(
            "POST",
            &ruta_codigo_de(n),
            &dueno,
            Some(json!({ "pin": pin })),
        )
    };
    let quita = |n| p.pide("DELETE", &ruta_vendedor(n), &dueno, None);
    let usa = |cuerpo: Value| p.pide("POST", OLVIDADO, "", Some(cuerpo));
    let entra = |celular: &str, pin: &str| {
        let cuerpo = json!({ "celular": celular, "pin": pin, "dispositivo": aparato(2) });
        p.pide("POST", "/v1/sesiones", "", Some(cuerpo))
    };

    // El primero queda anulado; el segundo es el que vale.
    let mut codigos = vec![
        las_cifras(&agrega(1, NOMBRE, MARIA, PIN)),
        las_cifras(&agrega(1, NOMBRE, MARIA, PIN)),
    ];
    let bien = con_codigo(MARIA, &codigos[1], PIN_NUEVO, 2);

    // Lo que sale mal por lo que escribió una persona, también en un lugar equivocado.
    let doce: i64 = codigos[1].parse().unwrap();
    let datos = datos_de_vendedor(NOMBRE, MARIA, PIN);
    let put = |cuerpo: Value| p.pide("PUT", &ruta_vendedor(2), &dueno, Some(cuerpo));
    p.falla(403, agrega(2, OTRO_NOMBRE, ROSA, OTRO_PIN));
    p.falla(403, codigo(1, OTRO_PIN));
    p.falla(422, agrega(2, OTRO_NOMBRE, ROSA, "48021"));
    p.falla(422, agrega(2, OTRO_NOMBRE, NOMBRE, PIN));
    p.falla(422, agrega(2, &NOMBRE.repeat(3), ROSA, PIN));
    p.falla(400, put(con(datos.clone(), NOMBRE, MARIA)));
    p.falla(400, put(con(datos.clone(), "celular", 900_000_002)));
    p.falla(400, put(json!(format!("{NOMBRE} {MARIA} {PIN}"))));
    p.falla(
        400,
        p.pide("DELETE", &format!("{VENDEDORES}/{MARIA}"), &dueno, None),
    );
    p.falla(409, agrega(1, OTRO_NOMBRE, MARIA, PIN));
    p.falla(409, agrega(2, OTRO_NOMBRE, VECINO, PIN));
    p.falla(404, codigo(9, PIN));
    p.falla(404, quita(9));
    p.falla(401, usa(con_codigo(MARIA, &codigos[0], PIN_NUEVO, 2)));
    p.falla(401, usa(con_codigo(ROSA, &codigos[1], PIN_NUEVO, 2)));
    p.falla(400, usa(con(bien.clone(), "codigo", doce)));
    p.falla(422, usa(con_codigo(MARIA, &codigos[1], "123456", 2)));
    p.falla(401, entra(MARIA, PIN_NUEVO));

    // Con la base que falla en cada paso.
    let otra = || agrega(2, OTRO_NOMBRE, ROSA, PIN);
    for (tabla, al_cambiar, pedido) in [
        ("usuarios", false, "agregar"),
        ("codigos_de_pin", false, "agregar"),
        ("bitacora", false, "agregar"),
        ("codigos_de_pin", false, "código"),
        ("bitacora", false, "código"),
        ("usuarios", true, "quitar"),
        ("bitacora", false, "quitar"),
        ("usuarios", true, "usar"),
        ("sesiones", false, "usar"),
        ("bitacora", false, "usar"),
    ] {
        if al_cambiar {
            romper_cambios(&prueba, tabla).await;
        } else {
            romper(&prueba, tabla).await;
        }
        let r = match pedido {
            "agregar" => otra(),
            "código" => codigo(1, PIN),
            "quitar" => quita(1),
            _ => usa(bien.clone()),
        };
        reparar(&prueba, tabla).await;
        assert_eq!(r.par(), NO_DISPONIBLE, "{pedido}, sin {tabla}");
        p.falla(503, r);
    }

    // Lo bueno: María entra, trabaja, sale y vuelve.
    let maria = usa(bien.clone()).token(201);
    p.falla(401, usa(bien));
    let cliente = datos_de_cliente("Clienta inventada", None);
    let crea = |n, token: &str| p.pide("PUT", &ruta_cliente(n), token, Some(cliente.clone()));
    crea(1, &maria).json(201);
    p.falla(403, p.pide("GET", VENDEDORES, &maria, None));
    // Lo que se mira al guardar: si la base no deja leer a la persona, tampoco se dice quién es.
    prueba.sql("REVOKE SELECT ON usuarios FROM mb_tienda").await;
    let r = crea(2, &maria);
    prueba
        .sql("GRANT SELECT (bodega_id, id, rol, activo, nombre) ON usuarios TO mb_tienda")
        .await;
    p.falla(503, r);
    romper_cambios(&prueba, "sesiones").await;
    let sale = |token: &str| p.pide("DELETE", "/v1/sesiones/actual?todas=si", token, None);
    let r = sale(&maria);
    reparar(&prueba, "sesiones").await;
    p.falla(503, r);
    assert_eq!(sale(&maria).par(), (204, ""));
    let otra_vez = entra(MARIA, PIN_NUEVO).token(201);
    codigos.push(las_cifras(&otra()));
    codigos.push(las_cifras(&codigo(1, PIN)));
    p.pide("GET", VENDEDORES, &dueno, None).json(200);
    quita(1).json(200);
    p.falla(401, crea(3, &otra_vez));
    p.falla(401, entra(MARIA, PIN_NUEVO));
    codigos.push(las_cifras(&codigo(1, PIN)));
    let vista = p.pide("GET", &ruta_bodega(1), &admin, None).json(200);
    let ultimo = vista["si_activas"][0].as_str().unwrap();
    let baja = datos_de_activacion("basico", 1, 3_000, ultimo);
    p.pide("PUT", &ruta_activacion(1, 1), &admin, Some(baja))
        .json(200);
    p.falla(409, codigo(1, PIN));
    p.falla(409, otra());

    let registro = p.programa.registro();
    assert!(registro.len() > al_arrancar.len(), "ningún fallo se anotó");
    assert!(!registro.contains("panicked"), "algo reventó: {registro}");
    // En la base, el código y los PIN, en ninguna parte; el nombre y el celular, solo en `usuarios`.
    let mut secretos: Vec<String> = codigos.iter().flat_map(|c| de_todas_formas(c, 4)).collect();
    secretos.extend([PIN, OTRO_PIN, PIN_NUEVO, &dueno, &maria, &otra_vez].map(str::to_owned));
    let suyos: Vec<&str> = secretos.iter().map(String::as_str).collect();
    assert_eq!(prueba.donde_estan(&suyos).await, Vec::<String>::new());
    let mut personales = [MARIA, ROSA]
        .iter()
        .flat_map(|celular| de_todas_formas(celular, 3))
        .collect::<Vec<_>>();
    personales.extend(["Quilcahuaman", "Huamaccto"].map(str::to_owned));
    let suyos: Vec<&str> = personales.iter().map(String::as_str).collect();
    let hallados = prueba.donde_estan(&suyos).await;
    assert!(hallados.len() >= 4, "{hallados:?}");
    for hallado in &hallados {
        assert!(hallado.starts_with("usuarios: "), "{hallado}");
    }
    // Ni en el registro ni en un error.
    let errores = p.errores.take();
    let errores = errores.iter().map(|r| ("un error", r.texto.as_str()));
    let ajenos = ["no cabe", "$argon2", DUENO, VECINO].map(str::to_owned);
    for (donde, texto) in errores.chain([("el registro", registro.as_str())]) {
        for secreto in secretos.iter().chain(&personales).chain(&ajenos) {
            assert!(!texto.contains(secreto), "{donde} lleva {secreto}: {texto}");
        }
    }
    // Lo anotado: qué se hizo y con quién, por su identificador.
    let mut anotado = prueba.anotado_de_vendedores().await;
    anotado.sort();
    anotado.dedup();
    assert_eq!(
        anotado,
        [
            "vendedor_con_codigo|900000001|1",
            "vendedor_creado|900000001|1",
            "vendedor_creado|900000001|2",
            "vendedor_quitado|900000001|1",
        ]
    );
}

/// Un dato en la dirección queda en el registro de cualquier proxy: las rutas de esta spec solo llevan el
/// identificador que inventó la app, y `todas`.
///
/// Pasa hoy: lo dice el contrato, y está para que siga así.
#[test]
fn ca_13_en_la_direccion_solo_va_un_identificador() {
    let contrato = contrato();
    let mut van = 0;
    for (metodo, ruta, operacion) in operaciones(&contrato) {
        if !ruta.starts_with(VENDEDORES) && operacion["operationId"] != "salir" {
            continue;
        }
        van += 1;
        for dato in operacion["parameters"].as_array().into_iter().flatten() {
            let bien = dato["name"] == "todas"
                || (dato["name"] == "vendedor_id" && dato["schema"]["format"] == "uuid");
            assert!(bien, "{metodo} {ruta}: {dato}");
        }
    }
    assert_eq!(van, 5);
}

/// Lo que el proceso usó de procesador desde que arrancó, en centésimas de segundo.
#[cfg(target_os = "linux")]
fn procesador(programa: &Programa) -> u64 {
    let estado = std::fs::read_to_string(format!("/proc/{}/stat", programa.proceso())).unwrap();
    // Después del nombre, que va entre paréntesis: el 12 y el 13 son los suyos.
    let campos: Vec<&str> = estado.rsplit(')').next().unwrap().split(' ').collect();
    campos[12].parse::<u64>().unwrap() + campos[13].parse::<u64>().unwrap()
}

/// Cifrar un PIN es casi todo el trabajo de un ingreso. Quien no creó el suyo también lo cuesta: se mide el
/// procesador que usa el programa, y no cuánto tarda, que depende de quién más corre. Saltárselo costaría diez
/// veces menos.
///
#[cfg(target_os = "linux")]
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_sin_pin_se_cifra_igual(_: PgPoolOptions, conexion: PgConnectOptions) {
    const VECES: usize = 5;
    let prueba = Prueba::nueva(conexion);
    prueba.bodega_al_dia(1).await;
    prueba.por_entrar(1, 1, ("María", MARIA)).await;
    let p = Anota::arrancar("ca02_vendedores", &prueba);
    let mut gasta = [0, 0];
    for vuelta in 0..4 {
        prueba.olvidar_intentos().await;
        for (cual, celular) in [NADIE, MARIA].into_iter().enumerate() {
            let antes = procesador(&p.programa);
            for _ in 0..VECES {
                let r = p.pide("POST", "/v1/sesiones", "", Some(ingreso(celular, OTRO_PIN)));
                assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
            }
            // La primera vuelta solo calienta.
            if vuelta > 0 {
                gasta[cual] += procesador(&p.programa) - antes;
            }
        }
    }
    let [nadie, sin_pin] = gasta;
    assert!(nadie >= 5, "no se alcanza a medir: {nadie}");
    assert!(sin_pin * 3 >= nadie, "sin PIN: {sin_pin}, nadie: {nadie}");
}
