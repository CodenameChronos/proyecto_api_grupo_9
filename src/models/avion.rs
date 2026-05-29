use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, PartialEq,)]
pub struct Avion{
    pub id_avion: i32,
    pub Modelo: String,
    pub capacidad_pasajeros: i32,
    pub fabricante:String,
}

#[derive(Debug, Clone, Serialize, Deserialize,)]
pub struct NuevoAvion{
   pub Modelo: String,
   pub capacidad_pasajeros: i32,
   pub fabricante:String,
}

#[derive(Debug, Clone, Serialize, Deserialize,)]
pub struct ActualizarAvion{
    pub Modelo: String,
    pub capacidad_pasajeros: i32,
    pub fabricante:String,
}