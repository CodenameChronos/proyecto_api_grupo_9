use sqlx::{PgPool, Row};
use crate::models::avion::{Avion, NuevoAvion};

pub struct AvionesRepository {
    pool: PgPool,
}

impl AvionesRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn obtener_aviones(&self) -> sqlx::Result<Vec<Avion>> {
        let filas = sqlx::query("SELECT id_avion, modelo, capacidad_pasajeros, fabricante FROM Aviones")
            .fetch_all(&self.pool)
            .await?;
        let aviones = filas.into_iter().map (|fila|{
            Avion {
                id_avion: fila.get("id_avion"),
                Modelo: fila.get("modelo"),
                capacidad_pasajeros: fila.get("capacidad_pasajeros"),
                fabricante: fila.get("fabricante"),
            }
        }).collect();
        Ok(aviones)
    }

    pub async fn crear_avion(&self, nuevo_avion: NuevoAvion) -> sqlx::Result<Avion> {
        let fila = sqlx::query("INSERT INTO Aviones (modelo, capacidad_pasajeros, fabricante) VALUES ($1, $2, $3) RETURNING id_avion, modelo, capacidad_pasajeros, fabricante")
            .bind(nuevo_avion.Modelo)
            .bind(nuevo_avion.capacidad_pasajeros)
            .bind(nuevo_avion.fabricante)
            .fetch_one(&self.pool)
            .await?;
        Ok(Avion {
            id_avion: fila.get("id_avion"),
            Modelo: fila.get("modelo"),
            capacidad_pasajeros: fila.get("capacidad_pasajeros"),
            fabricante: fila.get("fabricante"),
        })
    }

    pub async fn actualizar_avion(&self, id_avion: i32, nuevo_avion: NuevoAvion) -> sqlx::Result<Avion> {
        let fila = sqlx::query("UPDATE Aviones SET modelo = $1, capacidad_pasajeros = $2, fabricante = $3 WHERE id_avion = $4 RETURNING id_avion, modelo, capacidad_pasajeros, fabricante")
            .bind(nuevo_avion.Modelo)
            .bind(nuevo_avion.capacidad_pasajeros)
            .bind(nuevo_avion.fabricante)
            .bind(id_avion)
            .fetch_one(&self.pool)
            .await?;
        Ok(Avion {
            id_avion: fila.get("id_avion"),
            Modelo: fila.get("modelo"),
            capacidad_pasajeros: fila.get("capacidad_pasajeros"),
            fabricante: fila.get("fabricante"),
        })
    }

    pub async fn eliminar_avion(&self, id_avion: i32) -> sqlx::Result<()> {
        sqlx::query("DELETE FROM Aviones WHERE id_avion = $1")
            .bind(id_avion)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

}