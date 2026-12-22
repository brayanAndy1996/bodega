// Contrato de `GET /v1/salud`. Copiar tal cual: de aquí sale contrato/openapi.json.
// Los dos tipos van en `contratos`; la anotación de la ruta y `Api`, en `servidor`.

/// Si la base de datos contesta.
#[derive(Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EstadoBase {
    Responde,
    NoResponde,
}

/// Respuesta de `GET /v1/salud`.
#[derive(Serialize, Deserialize, ToSchema)]
pub struct Salud {
    pub base: EstadoBase,
    #[schema(example = "0.1.0")]
    pub version: String,
}

/// Dice si el servidor está vivo y si la base de datos responde.
#[utoipa::path(
    get,
    path = "/v1/salud",
    operation_id = "salud",
    tag = "sistema",
    responses(
        (status = 200, description = "El servidor y la base responden", body = Salud),
        (status = 503, description = "El servidor vive, pero la base no responde", body = Salud)
    )
)]
async fn salud() -> (StatusCode, Json<Salud>) {
    todo!()
}

#[derive(OpenApi)]
#[openapi(
    info(title = "Mi Bodega", description = "API de Mi Bodega", version = "0.1.0"),
    paths(salud)
)]
struct Api;
