use std::fs::File;
use std::io::{self, ErrorKind, Read};

// Función principal que orquesta los ejemplos
pub fn leccion_9_manejo_errores() {
    println!("--- 1. Errores Irrecuperables (Panic) ---");
    //panic_ejemplos(); // Descomentar para probar (tumbará el programa)

    println!("\n--- 2. Errores Recuperables (Result & Match) ---");
    manejo_basico_result();

    println!("\n--- 3. Manejo Avanzado (ErrorKind) ---");
    manejo_tipos_errores();

    println!("\n--- 4. Atajos (Unwrap & Expect) ---");
    atajos_unwrap_expect();

    println!("\n--- 5. Propagación de Errores (?) ---");
    // Llamamos a la función que usa '?' y manejamos su resultado aquí
    match leer_usuario_con_propagacion() {
        Ok(s) => println!("Usuario leído con éxito: {}", s),
        Err(e) => println!("Error propagado recibido: {}", e),
    }
}

fn panic_ejemplos() {
    /*
        NOTA: En Cargo.toml, para hacer el binario más pequeño y evitar
        el 'unwinding' (limpieza de memoria), puedes añadir:
        
        [profile.release]
        panic = 'abort'
    */

    // Provocar el pánico manualmente
    panic!("crash and burn");

    // Pánico automático por acceso inválido
    // let v = vec![1, 2, 3];
    // v[99]; // Esto causa un panic! interno
}

fn manejo_basico_result() {
    let f = File::open("hello.txt");

    // El tipo de f es: Result<File, std::io::Error>
    let _archivo = match f {
        Ok(file) => file,
        Err(error) => {
            // No siempre queremos panic, a veces solo queremos avisar
            println!("Advertencia: El archivo no existe. Error: {:?}", error);
            // Retornamos un valor dummy o manejamos la lógica sin explotar
            return; 
        },
    };
}

fn manejo_tipos_errores() {
    // LECCIÓN CLAVE: Distinguir QUÉ tipo de error ocurrió
    let f = File::open("hola_avanzado.txt");

    let _archivo = match f {
        Ok(file) => file,
        Err(error) => match error.kind() {
            // Si el error es "NotFound", creamos el archivo
            ErrorKind::NotFound => match File::create("hola_avanzado.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("No se pudo crear el archivo: {:?}", e),
            },
            // Si es otro error (ej: permisos), entramos en pánico
            other_error => {
                panic!("Hubo un problema abriendo el archivo: {:?}", other_error)
            }
        },
    };
}

fn atajos_unwrap_expect() {
    // .unwrap(): "Dame el valor. Si es error, entra en pánico automático".
    // let f = File::open("hello.txt").unwrap(); 

    // .expect(): Igual que unwrap, pero con TU mensaje (Vital para debuggear).
    // let f = File::open("hello.txt").expect("¡Falló al abrir hello.txt! Revisa si existe.");
}

// ESTA FUNCIÓN ES CRUCIAL PARA ENTENDER EL OPERADOR '?'
// Nota el tipo de retorno: Result<String, io::Error>
fn leer_usuario_con_propagacion() -> Result<String, io::Error> {
    
    // El operador ? hace 3 cosas:
    // 1. Intenta ejecutar la acción.
    // 2. Si es Ok, extrae el valor y continúa.
    // 3. Si es Err, hace un 'return Err(e)' INMEDIATAMENTE fuera de esta función.
    
    let mut f = File::open("hello.txt")?; // Si falla, retorna el error aquí mismo.
    
    let mut s = String::new();
    f.read_to_string(&mut s)?; // Si falla leyendo, retorna el error.
    
    Ok(s) // Si todo sale bien, devolvemos el String envuelto en Ok.
}