pub fn gestion_memoria() {
    //. & (Ampersand): Crea una referencia. Pregunta "¿DÓNDE está el dato?".
    //. * (Asterisco): Desreferencia. Pregunta "¿QUÉ HAY en esa dirección?".

    let numero = 10; // El dato real (La casa)
    let direccion = &numero; // La referencia (El papelito con la dirección)

    println!("El número es: {}", numero); // Imprime 10
    println!("La dirección es: {:p}", direccion); // Imprime algo raro como 0x7ffee... (dirección de memoria)

    // Si quiero leer el valor usando el papelito, uso el asterisco:
    let valor_leido = *direccion;
    println!("El valor dentro de la dirección es: {}", valor_leido); // Imprime 10

    //. &numero -> Crea un puntero/flecha hacia el número.
    //. *direccion -> Sigue la flecha para obtener el número.

    let mut real = 50; // El dato real (mutable)

    // Creamos un "puntero mutable" (un papelito que permite cambios)
    let puntero = &mut real;

    // ERROR: puntero += 1;
    // Rust te diría: "¡Eh! No puedes sumar 1 al papelito.
    // ¿Quieres sumar 1 a la dirección de memoria? No te dejo."

    // CORRECTO: *puntero += 1;
    // "Ve a la dirección que dice el papelito (*), entra y suma 1 al valor."
    *puntero += 1;

    println!("El valor real ahora es: {}", real); // Imprime 51
}
