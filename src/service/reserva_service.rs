use axum::{extract::{Path, State}, Json};
use rust_decimal::prelude::dec;
use sqlx::PgPool;
use crate::models::reserva::{Reserva, NuevaReserva, ActualizarReserva};
use crate::repository::reserva_repository::ReservasRepository;

pub async fn obtener_reservas(State(pool): State<PgPool>) -> Json<Vec<Reserva>> {
    let repo = ReservasRepository::new(pool);
    match repo.obtener_reservas().await {
        Ok(reservas) => Json(reservas),
        Err(_) => Json(vec![]), 
    }
}

pub async fn obtener_reserva_por_id(State(pool): State<PgPool>, Path(id_reserva): Path<i32>) -> Json<Reserva>  {
    let repo = ReservasRepository::new(pool);
    match repo.obtener_reserva_por_id(id_reserva).await {
        Ok(reserva) => Json(reserva),
        Err(_) => Json(Reserva {
            id_reserva: 0,
            id_vuelo: 0,
            id_pasajero: 0,
            asiento: "Error al buscar la reserva".to_string(),
            precio_boleto: dec!(0.0),
        }),
    }
}

pub async fn crear_reserva(State(pool): State<PgPool>, Json(nueva_reserva): Json<NuevaReserva>) -> Json<Reserva> {
    let repo = ReservasRepository::new(pool);
    match repo.crear_reserva(nueva_reserva).await {
        Ok(reserva) => Json(reserva),
        Err(_) => Json(Reserva {
            id_reserva: 0,
            id_vuelo: 0,
            id_pasajero: 0,
            asiento: "Error al crear reserva".to_string(),
            precio_boleto: dec!(0.0),
        }),
    }
}

pub async fn actualizar_reserva(State(pool): State<PgPool>, Json(reserva_actualizada): Json<Reserva>,) -> Json<Reserva> {
    let repo = ReservasRepository::new(pool);
    let id = reserva_actualizada.id_reserva;
    let nueva_reserva = NuevaReserva {
        id_vuelo: reserva_actualizada.id_vuelo,
        id_pasajero: reserva_actualizada.id_pasajero,
        asiento: reserva_actualizada.asiento,
        precio_boleto: reserva_actualizada.precio_boleto,
    };
    match repo.actualizar_reserva(id, nueva_reserva).await {
        Ok(reserva) => Json(reserva),
        Err(_) => Json(Reserva {
            id_reserva: 0,
            id_vuelo: 0,
            id_pasajero: 0,
            asiento: "Error al actualizar reserva".to_string(),
            precio_boleto: dec!(0.0),
        }),
    }
}                           

pub async fn actualizar_reserva_por_id(State(pool): State<PgPool>, Path(id_reserva): Path<i32>, Json(reserva_actualizada): Json<ActualizarReserva>) -> Json<Reserva> {
    let repo = ReservasRepository::new(pool);
    let nueva_reserva = NuevaReserva {
        id_vuelo: reserva_actualizada.id_vuelo,
        id_pasajero: reserva_actualizada.id_pasajero,
        asiento: reserva_actualizada.asiento,
        precio_boleto: reserva_actualizada.precio_boleto,
    };
    match repo.actualizar_reserva(id_reserva, nueva_reserva).await {
        Ok(reserva) => Json(reserva),
        Err(_) => Json(Reserva {
            id_reserva: 0,
            id_vuelo: 0,
            id_pasajero: 0,
            asiento: "Error al actualizar reserva".to_string(),
            precio_boleto: dec!(0.0),
        }),
    }
}

pub async fn eliminar_reserva(State(pool): State<PgPool>, Json(id_reserva): Json<i32>) -> Json<bool> {
    let repo = ReservasRepository::new(pool);
    match repo.eliminar_reserva(id_reserva).await {
        Ok(_) => Json(true),
        Err(_) => Json(false), 
    }
}

pub async fn eliminar_reserva_por_id(State(pool): State<PgPool>, Path(id_reserva): Path<i32>) -> Json<bool> {
    let repo = ReservasRepository::new(pool);
    match repo.eliminar_reserva(id_reserva).await {
        Ok(_) => Json(true),
        Err(_) => Json(false), 
    }
}
