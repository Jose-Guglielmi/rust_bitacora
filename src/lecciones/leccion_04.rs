/// Lección 4: El sistema de Ownership y Borrowing
/// Este sistema garantiza que no haya fugas de memoria ni punteros nulos.

/// 4.1: El concepto de 'Move'
/// Cuando asignamos un String a otra variable, los datos no se copian; se MUEVEN.
pub fn explicar_move() {
    let s1 = String::from("Hola Rust");
    let s2 = s1; // El valor se MOVIO a s2. s1 ya no es válido.

    // println!("{s1}"); // ¡Esto daría ERROR! El compilador te protege.
    println!("s2 tiene el valor: {s2}");
}

/// 4.2: Borrowing (Préstamo con referencias)
/// Usamos '&' para que una función 'mire' el valor sin tomar posesión.
pub fn explicar_borrowing() {
    let s1 = String::from("Referencia");
    
    // Pasamos una referencia (&s1), no el valor real.
    let longitud = calcular_longitud(&s1); 

    println!("La longitud de '{s1}' es {longitud}.");
}

/// Función auxiliar que recibe una referencia inmutable
fn calcular_longitud(s: &String) -> usize {
    s.len()
} // Aquí 's' sale de scope, pero no pasa nada porque no era el dueño.

/// 4.3: Referencias Mutables
/// Solo puedes tener UNA referencia mutable a la vez para evitar carreras de datos.
pub fn explicar_referencia_mutable() {
    let mut s = String::from("Hola");
    
    modificar_string(&mut s);
    
    println!("String modificado: {s}");
}

fn modificar_string(s: &mut String) {
    s.push_str(", mundo!");
}