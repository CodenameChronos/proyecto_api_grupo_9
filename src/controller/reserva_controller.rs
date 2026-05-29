use axum::{
    routing::{get, post, put, delete},
    Router,
};
use sqlx::PgPool;
use crate::service::reserva_service::{
    obtener_reservas,
    obtener_reserva_por_id,
    crear_reserva,
    actualizar_reserva,
    actualizar_reserva_por_id,
    eliminar_reserva,
    eliminar_reserva_por_id,
};

pub fn reserva_router(pool: PgPool) -> Router {
    Router::new()
        .route("/reservas", get(obtener_reservas))
        .route("/reservas", post(crear_reserva))
        .route("/reservas", put(actualizar_reserva))
        .route("/reservas", delete(eliminar_reserva))
        .route("/reservas/{id_reserva}", get(obtener_reserva_por_id))
        .route("/reservas/{id_reserva}", put(actualizar_reserva_por_id))
        .route("/reservas/{id_reserva}", delete(eliminar_reserva_por_id))
        .with_state(pool)
}