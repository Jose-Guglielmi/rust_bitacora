/// Lección 3: Conceptos Comunes de Programación
/// Cubre: Variables, Tipos de Datos y Control de Flujo.

/// 3.1: Shadowing (Sombreado)
/// El shadowing nos permite declarar una nueva variable con el mismo nombre
/// que una anterior, permitiendo incluso cambiar el tipo de dato.
pub fn demostracion_shadowing() {
    let x = 5;
    let x = x + 1; // Aquí 'sombreamos' la x anterior
    {
        let x = x * 2;
        println!("Valor de x en el scope interno: {x}"); // 12
    }
    println!("Valor de x en el scope externo: {x}"); // 6
}

/// 3.2: Tipos de Datos y Control de Flujo
/// Rust es un lenguaje de tipado estático, pero tiene inferencia de tipos.
pub fn tipos_y_control_flujo(valor: i32) {
    // Uso de if como expresión (muy idiomático en Rust)
    let condicion = if valor > 0 {
        "positivo"
    } else if valor < 0 {
        "negativo"
    } else {
        "cero"
    };

    println!("El número {valor} es {condicion}.");

    // Uso de Loop con retorno de valor
    let mut contador = 0;
    let resultado = loop {
        contador += 1;
        if contador == 10 {
            break contador * 2; // El loop puede devolver un valor
        }
    };
    println!("Resultado del loop: {resultado}");
}