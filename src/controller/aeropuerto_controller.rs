use axum::{
    routing::{get, post, put, delete},
    Router,
};
use sqlx::PgPool;
use crate::service::aeropuerto_service::{
    obtener_aeropuerto,
    crear_aeropuerto,
    actualizar_aeropuerto,
    eliminar_aeropuerto,
};

pub fn Aeropuerto_router(pool: PgPool) -> Router {
    Router::new()
        .route("/Aeropuertos", get(obtener_aeropuerto))
        .route("/Aeropuertos", post(crear_aeropuerto))
        .route("/Aeropuertos", put(actualizar_aeropuerto))
        .route("/Aeropuertos", delete(eliminar_aeropuerto))
        .with_state(pool)
}