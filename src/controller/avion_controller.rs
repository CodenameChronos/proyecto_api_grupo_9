use axum::{
    routing::{get, post, put, delete},
    Router,
};
use sqlx::PgPool;
use crate::service::avion_service::{
    obtener_aviones,
    crear_avion,
    actualizar_avion,
    actualizar_avion_por_id,
    eliminar_avion,
};

pub fn avion_router(pool: PgPool) -> Router {
    Router::new()
        .route("/aviones", get(obtener_aviones))
        .route("/aviones", post(crear_avion))
        .route("/aviones", put(actualizar_avion))
        .route("/aviones", delete(eliminar_avion))
        .route("/aviones/{id_avion}", put(actualizar_avion_por_id))
        .with_state(pool)
}