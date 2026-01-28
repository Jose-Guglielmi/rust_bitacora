/// Lección 5: Structs (Estructuras)
/// Permiten empaquetar datos relacionados en una sola unidad.

/// 5.1: Definición de una Struct clásica
/// Usamos String en lugar de &str para que la struct sea dueña (owner) de sus datos.
pub struct Usuario {
    pub nombre: String,
    pub email: String,
    pub activo: bool,
    pub edad: u32,
}

/// 5.2: Métodos (impl)
/// Aquí definimos funciones que pertenecen a la estructura.
impl Usuario {
    /// Función asociada (similar a un constructor)
    pub fn nuevo(nombre: String, email: String, edad: u32) -> Usuario {
        Usuario {
            nombre,
            email,
            activo: true,
            edad,
        }
    }

    /// Un método que toma una referencia de 'self'
    pub fn presentar(&self) {
        println!("Hola, mi nombre es {} y tengo {} años.", self.nombre, self.edad);
    }
}

/// 5.3: Tuple Structs
/// Útiles cuando no necesitas nombres para los campos, solo el tipo.
pub struct Color(pub i32, pub i32, pub i32);

pub fn ejecutar_ejemplos() {
    // Instanciación
    let user1 = Usuario::nuevo(
        String::from("Rustaceo"),
        String::from("guia@rust.com"),
        24
    );

    user1.presentar();

    // Uso de Tuple Struct
    let negro = Color(0, 0, 0);
    println!("Color RGB: ({}, {}, {})", negro.0, negro.1, negro.2);
}