use axum::{extract::{Path, State}, Json};
use sqlx::PgPool;
use crate::models::pasajero::{self, ActualizarPasajero, NuevoPasajero, Pasajero};
use crate::repository::pasajero_repository::PasajerosRepository;

pub async fn obtener_pasajeros(State(pool): State<PgPool>) -> Json<Vec<Pasajero>> {
    let repo = PasajerosRepository::new(pool);
    match repo.obtener_pasajeros().await {
        Ok(pasajeros) => Json(pasajeros),
        Err(_) => Json(vec![]), 
    }
}

pub async fn obtener_pasajero_por_id(State(pool): State<PgPool>, Path(id_pasajero): Path<i32>) -> Json<Pasajero>  {
    let repo = PasajerosRepository::new(pool);
    match repo.obtener_pasajero_por_id(id_pasajero).await {
        Ok(pasajero) => Json(pasajero),
        Err(_) => Json(Pasajero {
            id_pasajero: 0,
            nombre: "Error al buscar el pasajero".to_string(),
            pasaporte: "Error al buscar el pasajero".to_string(),
            nacionalidad: "Error al buscar el pasajero".to_string(),
        }),
    }
}

pub async fn crear_pasajero(State(pool): State<PgPool>, Json(nuevo_pasajero): Json<NuevoPasajero>) -> Json<Pasajero> {
    let repo = PasajerosRepository::new(pool);
    match repo.crear_pasajero(nuevo_pasajero).await {
        Ok(pasajero) => Json(pasajero),
        Err(_) => Json(Pasajero {
            id_pasajero: 0,
            nombre: "Error al crear pasajero".to_string(),
            pasaporte: "Error al crear pasajero".to_string(),
            nacionalidad: "Error al crear pasajero".to_string(),
        }),
    }
}

pub async fn actualizar_pasajero(State(pool): State<PgPool>, Json(pasajero_actualizado): Json<Pasajero>,) -> Json<Pasajero> {
    let repo = PasajerosRepository::new(pool);
    let id = pasajero_actualizado.id_pasajero;
    let nuevo_pasajero = NuevoPasajero {
        nombre: pasajero_actualizado.nombre,
        pasaporte: pasajero_actualizado.pasaporte,
        nacionalidad: pasajero_actualizado.nacionalidad,
    };
    match repo.actualizar_pasajero(id, nuevo_pasajero).await {
        Ok(pasajero) => Json(pasajero),
        Err(_) => Json(Pasajero {
            id_pasajero: 0,
            nombre: "Error al actualizar pasajero".to_string(),
            pasaporte: "Error al actualizar pasajero".to_string(),
            nacionalidad: "Error al actualizar pasajero".to_string(),
        }), 
    }
}

pub async fn actualizar_pasajero_por_id(State(pool): State<PgPool>, Path(id_pasajero): Path<i32>, Json(pasajero_actualizado): Json<ActualizarPasajero>) -> Json<Pasajero> {
    let repo = PasajerosRepository::new(pool);
    let nuevo_pasajero = NuevoPasajero {
        nombre: pasajero_actualizado.nombre,
        pasaporte: pasajero_actualizado.pasaporte,
        nacionalidad: pasajero_actualizado.nacionalidad,
    };
    match repo.actualizar_pasajero(id_pasajero, nuevo_pasajero).await {
        Ok(pasajero) => Json(pasajero),
        Err(_) => Json(Pasajero {
            id_pasajero: 0,
            nombre: "Error al actualizar pasajero".to_string(),
            pasaporte: "Error al actualizar pasajero".to_string(),
            nacionalidad: "Error al actualizar pasajero".to_string(),
        }), 
    }
}

pub async fn eliminar_pasajero(State(pool): State<PgPool>, Path(id_pasajero): Path<i32>) -> Json<bool> {
    let repo = PasajerosRepository::new(pool);
    match repo.eliminar_pasajero(id_pasajero).await {
        Ok(_) => Json(true),
        Err(_) => Json(false), 
    }
}

pub async fn eliminar_pasajero_por_id(State(pool): State<PgPool>, Path(id_pasajero): Path<i32>) -> Json<bool> {
    let repo = PasajerosRepository::new(pool);
    match repo.eliminar_pasajero(id_pasajero).await {
        Ok(_) => Json(true),
        Err(_) => Json(false), 
    }
}