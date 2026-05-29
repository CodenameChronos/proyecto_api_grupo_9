use sqlx::{PgPool, Row};
use crate::models::reserva::{Reserva, NuevaReserva};

pub struct ReservasRepository {
    pool: PgPool,
}

impl ReservasRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn obtener_reservas(&self) -> sqlx::Result<Vec<Reserva>> {
        let filas = sqlx::query("SELECT id_reserva, id_vuelo, id_pasajero, asiento, precio_boleto FROM Reservas")
            .fetch_all(&self.pool)
            .await?;
        let reservas = filas.into_iter().map (|fila|{
            Reserva {
                id_reserva: fila.get("id_reserva"),
                id_vuelo: fila.get("id_vuelo"),
                id_pasajero: fila.get("id_pasajero"),
                asiento: fila.get("asiento"),
                precio_boleto: fila.get("precio_boleto"),
            }
        }).collect();
        Ok(reservas)
    }

    pub async fn obtener_reserva_por_id(&self, id_reserva: i32) -> sqlx::Result<Reserva> {
        let fila = sqlx::query("SELECT id_reserva, id_vuelo, id_pasajero, asiento, precio_boleto FROM Reservas WHERE id_reserva = $1")
            .bind(id_reserva)
            .fetch_one(&self.pool)
            .await?;
        Ok(Reserva {
            id_reserva: fila.get("id_reserva"),
            id_vuelo: fila.get("id_vuelo"),
            id_pasajero: fila.get("id_pasajero"),
            asiento: fila.get("asiento"),
            precio_boleto: fila.get("precio_boleto"),
        })
    }

    pub async fn crear_reserva(&self, nueva_reserva: NuevaReserva) -> sqlx::Result<Reserva> {
        let fila = sqlx::query("INSERT INTO Reservas (id_vuelo, id_pasajero, asiento, precio_boleto) VALUES ($1, $2, $3, $4) RETURNING id_reserva, id_vuelo, id_pasajero, asiento, precio_boleto")
            .bind(nueva_reserva.id_vuelo)
            .bind(nueva_reserva.id_pasajero)
            .bind(nueva_reserva.asiento)
            .bind(nueva_reserva.precio_boleto)
            .fetch_one(&self.pool)
            .await?;
        Ok(Reserva {
            id_reserva: fila.get("id_reserva"),
            id_vuelo: fila.get("id_vuelo"),
            id_pasajero: fila.get("id_pasajero"),
            asiento: fila.get("asiento"),
            precio_boleto: fila.get("precio_boleto"),
        })
    }

    pub async fn actualizar_reserva(&self, id_reserva: i32, nueva_reserva: NuevaReserva) -> sqlx::Result<Reserva> {
        let fila = sqlx::query("UPDATE Reservas SET id_vuelo = $1, id_pasajero = $2, asiento = $3, precio_boleto = $4 WHERE id_reserva = $5 RETURNING id_reserva, id_vuelo, id_pasajero, asiento, precio_boleto")
            .bind(nueva_reserva.id_vuelo)
            .bind(nueva_reserva.id_pasajero)
            .bind(nueva_reserva.asiento)
            .bind(nueva_reserva.precio_boleto)
            .bind(id_reserva)
            .fetch_one(&self.pool)
            .await?;
        Ok(Reserva {
            id_reserva: fila.get("id_reserva"),
            id_vuelo: fila.get("id_vuelo"),
            id_pasajero: fila.get("id_pasajero"),
            asiento: fila.get("asiento"),
            precio_boleto: fila.get("precio_boleto"),
        })
    }

    pub async fn eliminar_reserva(&self, id_reserva: i32) -> sqlx::Result<()> {
        sqlx::query("DELETE FROM Reservas WHERE id_reserva = $1")
            .bind(id_reserva)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

}