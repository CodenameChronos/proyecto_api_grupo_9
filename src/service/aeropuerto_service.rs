use axum::{extract::{Path, State}, Json};
use sqlx::PgPool;
use crate::models::aeropuerto::{Aeropuerto, NuevoAeropuerto, ActualizarAeropuerto};
use crate::repository::aeropuerto_repository::AeropuertoRepository;

pub async fn obtener_aeropuerto(State(pool): State<PgPool>) -> Json<Vec<Aeropuerto>> {
    let repo = AeropuertoRepository::new(pool);
    match repo.obtener_aeropuerto().await {
        Ok(Aeropuertos) => Json(Aeropuertos),
        Err(_) => Json(vec![]), 
    }
}

pub async fn obtener_aeropuerto_por_id(State(pool): State<PgPool>, Path(id_aeropuerto): Path<i32>) -> Json<Aeropuerto>  {
    let repo = AeropuertoRepository::new(pool);
    match repo.obtener_aeropuerto_por_id(id_aeropuerto).await {
        Ok(aeropuerto) => Json(aeropuerto),
        Err(_) => Json(Aeropuerto {
            id_aeropuerto: 0,
            codigo_iata: "Error al buscar el aeropuerto".to_string(),
            nombre: "Error al buscar el aeropuerto".to_string(),
            ciudad: "Error al buscar el aeropuerto".to_string(),
        }),
    }
}

pub async fn crear_aeropuerto(State(pool): State<PgPool>, Json(nuevo_Aeropuerto): Json<NuevoAeropuerto>) -> Json<Aeropuerto> {
    let repo = AeropuertoRepository::new(pool);
    
    match repo.crear_aeropuerto(nuevo_Aeropuerto).await {
        Ok(aeropuerto) => Json(aeropuerto),
        Err(_) => Json(Aeropuerto {
            id_aeropuerto: 0,
            codigo_iata: "Error al crear aeropuerto".to_string(),
            nombre: "Error al crear aeropuerto".to_string(),
            ciudad: "Error al crear aeropuerto".to_string(),
        }),
    }
}

pub async fn actualizar_aeropuerto(State(pool): State<PgPool>, Json(Aeropuerto_actualizado): Json<Aeropuerto>,) -> Json<Aeropuerto> {
    let repo = AeropuertoRepository::new(pool);
    let id = Aeropuerto_actualizado.id_aeropuerto;
    let nuevo_aeropuerto = NuevoAeropuerto {
        codigo_iata: Aeropuerto_actualizado.codigo_iata,
        nombre: Aeropuerto_actualizado.nombre,
        ciudad: Aeropuerto_actualizado.ciudad,
    };
    match repo.actualizar_aeropuerto(id, nuevo_aeropuerto).await {
        Ok(aeropuerto) => Json(aeropuerto),
        Err(_) => Json(Aeropuerto {
            id_aeropuerto: 0,
            codigo_iata: "Error al actualizar aeropuerto".to_string(),
            nombre: "Error al actualizar aeropuerto".to_string(),
            ciudad: "Error al actualizar aeropuerto".to_string(),
        }), 
    }
}

pub async fn eliminar_aeropuerto(State(pool): State<PgPool>, Path(id_Aeropuerto): Path<i32>) -> Json<bool> {
    let repo = AeropuertoRepository::new(pool);
    match repo.eliminar_aeropuerto(id_Aeropuerto).await {
        Ok(_) => Json(true),
        Err(_) => Json(false), 
    }
}

