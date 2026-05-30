use axum::{
    routing::{get, post, put, delete},
    Router,
};
use sqlx::PgPool;
use crate::service::aeropuerto_service::{
    obtener_aeropuerto,
    obtener_aeropuerto_por_id,
    crear_aeropuerto,
    actualizar_aeropuerto,
    eliminar_aeropuerto,
};

pub fn Aeropuerto_router(pool: PgPool) -> Router {
    Router::new()
        .route("/Aeropuertos", get(obtener_aeropuerto))
        .route("/Aeropuertos", post(crear_aeropuerto))
        .route("/Aeropuertos/{id_aeropuerto}", put(obtener_aeropuerto_por_id))
        .route("/Aeropuertos/{id_aeropuerto}", put(actualizar_aeropuerto))
        .route("/Aeropuertos/{id_aeropuerto}", delete(eliminar_aeropuerto))
        .with_state(pool)
}