use axum::{extract::{Path, State}, Json};
use sqlx::PgPool;
use crate::models::avion::{Avion, NuevoAvion, ActualizarAvion};
use crate::repository::avion_repository::AvionesRepository;

pub async fn obtener_aviones(State(pool): State<PgPool>) -> Json<Vec<crate::models::avion::Avion>> {
    let repo = AvionesRepository::new(pool);
    match repo.obtener_aviones().await {
        Ok(aviones) => Json(aviones),
        Err(_) => Json(vec![]), 
    }
}

pub async fn crear_avion(State(pool): State<PgPool>, Json(nuevo_avion): Json<NuevoAvion>) -> Json<crate::models::avion::Avion> {
    let repo = AvionesRepository::new(pool);
    match repo.crear_avion(nuevo_avion).await {
        Ok(avion) => Json(avion),
        Err(_) => Json(Avion {
            id_avion: 0,
            Modelo: "Error al crear avión".to_string(),
            capacidad_pasajeros: 0,
            fabricante: "Error al crear avión".to_string(),
        }), 
    }
}

pub async fn actualizar_avion(State(pool): State<PgPool>, Json(avion_actualizado): Json<Avion>,) -> Json<Avion> {
    let repo = AvionesRepository::new(pool);
    let id = avion_actualizado.id_avion;
    let nuevo_avion = NuevoAvion {
        Modelo: avion_actualizado.Modelo,
        capacidad_pasajeros: avion_actualizado.capacidad_pasajeros,
        fabricante: avion_actualizado.fabricante,
    };
    match repo.actualizar_avion(id, nuevo_avion).await {
        Ok(avion) => Json(avion),
        Err(_) => Json(Avion {
            id_avion: 0,
            Modelo: "Error al actualizar avión".to_string(),
            capacidad_pasajeros: 0,
            fabricante: "Error al actualizar avión".to_string(),
        }), 
    }
}

pub async fn actualizar_avion_por_id(State(pool): State<PgPool>, Path(id_avion): Path<i32>, Json(avion_actualizado): Json<ActualizarAvion>) -> Json<Avion> {
    let repo = AvionesRepository::new(pool);
    let nuevo_avion = NuevoAvion {
        Modelo: avion_actualizado.Modelo,
        capacidad_pasajeros: avion_actualizado.capacidad_pasajeros,
        fabricante: avion_actualizado.fabricante,
    };
    match repo.actualizar_avion(id_avion, nuevo_avion).await {
        Ok(avion) => Json(avion),
        Err(_) => Json(Avion {
            id_avion: 0,
            Modelo: "Error al actualizar avión".to_string(),
            capacidad_pasajeros: 0,
            fabricante: "Error al actualizar avión".to_string(),
        }), 
    }
}

pub async fn eliminar_avion(State(pool): State<PgPool>, Path(id_avion): Path<i32>) -> Json<bool> {
    let repo = AvionesRepository::new(pool);
    match repo.eliminar_avion(id_avion).await {
        Ok(_) => Json(true),
        Err(_) => Json(false), 
    }
}