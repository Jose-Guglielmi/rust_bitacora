/// # Lección 6: Enums y Pattern Matching Avanzado
/// 
/// Los Enums en Rust son "Tipos de Datos Algebraicos". Esto significa que cada variante
/// puede almacenar diferentes tipos de datos, permitiendo modelar estados complejos de forma segura.

/// ## 6.1: Enums con Datos Enlazados
/// Modelamos un sistema de procesamiento de pagos con diferentes métodos.
pub enum MetodoPago {
    /// Efectivo no requiere datos adicionales
    Efectivo,
    /// Tarjeta requiere el número y la marca (emisor)
    Tarjeta { numero: String, emisor: String },
    /// Cripto requiere la dirección de la billetera y la moneda
    Cripto(String, String), 
}

/// ## 6.2: Implementación de Lógica en Enums
impl MetodoPago {
    /// Procesa el pago según el método seleccionado.
    /// 
    /// Este método utiliza `match`, que es **exhaustivo**: si olvidas una variante,
    /// el código no compilará.
    pub fn procesar(&self, monto: f64) {
        match self {
            MetodoPago::Efectivo => {
                println!("Procesando ${monto} en efectivo. No se requiere validación digital.");
            }
            MetodoPago::Tarjeta { numero, emisor } => {
                println!(
                    "Conectando con {emisor}... Cargando ${monto} a la tarjeta ****{}",
                    &numero[numero.len() - 4..] // Mostramos solo los últimos 4 dígitos
                );
            }
            MetodoPago::Cripto(wallet, moneda) => {
                println!("Verificando transacción en la blockchain de {moneda}...");
                println!("Destino: {wallet} | Monto: {monto} {moneda}");
            }
        }
    }
}

/// ## 6.3: El Tipo `Option<T>` y `if let`
/// En Rust, `Option` reemplaza la necesidad de un valor 'null'.
/// 
/// - `Some(T)`: Hay un valor de tipo T.
/// - `None`: No hay valor.
pub fn buscar_en_inventario(id: u32) -> Option<String> {
    if id == 42 {
        Some(String::from("Laptop Pro de Rust"))
    } else {
        None
    }
}

/// ## 6.4: Ejecución de la Lección Completa
/// Esta función demuestra cómo interactuar con toda la lógica definida arriba.
pub fn ejecutar_ejemplos_avanzados() {
    println!("--- 1. Uso de Enums con Estructuras y Tuplas ---");
    
    let mis_pagos = vec![
        MetodoPago::Efectivo,
        MetodoPago::Tarjeta {
            numero: String::from("1234567890123456"),
            emisor: String::from("Visa"),
        },
        MetodoPago::Cripto(String::from("0xAbC123..."), String::from("ETH")),
    ];

    for pago in mis_pagos {
        pago.procesar(99.99);
    }

    println!("\n--- 2. Manejo Seguro de Ausencia de Valores (Option) ---");
    
    let id_buscado = 42;
    let resultado = buscar_en_inventario(id_buscado);

    // 'if let' es una forma abreviada de match cuando solo nos interesa un caso
    if let Some(nombre_producto) = resultado {
        println!("¡Producto encontrado!: {nombre_producto}");
    } else {
        println!("Error: El producto con ID {id_buscado} no existe.");
    }
}