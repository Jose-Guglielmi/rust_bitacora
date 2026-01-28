use std::io;

fn main() {
    println!("--- 🐶 Calculadora de Años Perro ---");

    // 1. Pedimos el dato (Esta función maneja la entrada/salida)
    let edad_humana = solicitar_edad();

    // 2. Hacemos el cálculo (Esta es la lógica pura)
    let edad_perruna = calcular_edad_perro(edad_humana);

    // 3. Mostramos el resultado
    println!("Tu edad en años perro es: {} años.", edad_perruna);
}

// --- LÓGICA DE NEGOCIO (Fácil de testear) ---
// Esta función NO sabe nada de teclados ni consolas. Solo recibe un número y devuelve otro.
fn calcular_edad_perro(anios: u32) -> u32 {
    anios * 7
}

// --- LÓGICA DE ENTRADA (Input/Output) ---
// Esta función se encarga de lidiar con el usuario "sucio" (que puede escribir letras en vez de números)
fn solicitar_edad() -> u32 {
    println!("Por favor, ingresa tu edad:");

    // Usamos un loop infinito para insistir hasta que nos den un número válido
    loop {
        let mut entrada = String::new();

        // Leemos la línea del teclado
        io::stdin()
            .read_line(&mut entrada)
            .expect("Falló al leer la línea");

        // INTENTO DE PARSEO (Manejo de Errores)
        // 1. .trim(): Quita el "Enter" (\n) del final.
        // 2. .parse(): Intenta convertir el texto a u32 (entero positivo).
        let entrada_parseada: Result<u32, _> = entrada.trim().parse();

        match entrada_parseada {
            Ok(numero) => return numero, // ¡Éxito! Retornamos el número y rompemos el loop/función.
            Err(_) => println!("Eso no parece un número. Intenta de nuevo:"), // Fallo, el loop se repite.
        }
    }
}

// --- TUS TESTS (Control de Calidad) ---
#[cfg(test)]
mod tests {
    use super::*; // Importamos las funciones de arriba

    #[test]
    fn test_calculo_correcto() {
        let resultado = calcular_edad_perro(11);
        assert_eq!(resultado, 77, "10 años humanos deberían ser 70 de perro");
    }

    #[test]
    fn test_calculo_cero() {
        let resultado = calcular_edad_perro(0);
        assert_eq!(resultado, 0);
    }
}