use std::collections::{HashMap, btree_map::Entry};

#[derive(Debug)]
enum SpreadsheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}

//Un vector le permite almacenar un número variable de valores uno al lado del otro.
pub fn vectores() {
    //Creamos un vector vacio.
    let mut v: Vec<i32> = Vec::new();

    //Agregamos valores al vector. tiene que ser mutable para que deje modificarlo
    v.push(5);
    v.push(4);
    v.push(3);
    v.push(2);

    //Vector de String(&str)
    let a: Vec<&str> = vec!["Hola", "Como", "Estas"];

    //obtenemos un valor del vector por indexación
    let b: &&str = &a[0];

    println!("{b}"); //Muestra "Hola"

    //obtenemos valor por get
    let third: Option<&&str> = a.get(9); //Retorna un option para usarlo con un match.

    match third {
        Some(a) => println!("{a}"), //Muestra "Como"
        None => println!("No disponible"),
    }

    let mut v = vec![1, 2, 3, 4, 5];

    let first = &v[0];

    //v.push(6); No podemos modificarlo. ya que usamos first que contiene datos de v

    println!("The first element is: {first}");

    v.push(6); //ahora si podemos modificarlo ya que no se usa v o ya se uso

    //Iterar un vector
    let vector = vec![1, 2, 3, 4, 5, 6, 7];

    for i in &vector {
        println!("Iteracion del vector: {i}");
    }

    //Iterar mutables, nos permite cambiar su valor en el momento.
    let mut v = vec![100, 50, 90];

    for i in &mut v {
        println!("{i}"); //100
        *i += 50;
        println!("Sumado: {i}"); //Sumado: 150
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];

    println!("{row:?}");

    //Para leer los datos de cada indice del vector
    for cell in &row {
        match cell {
            SpreadsheetCell::Int(a) => println!("Encontré un entero: {a}"),
            SpreadsheetCell::Text(t) => println!("Encontré texto: {t}"),
            _ => (), // Ignoramos el resto (como Float)
        }
    }

    //Otra manera es usar if let. mas limpio, y podemos usarlo si queremos ver un tipo solo, sin obligarnos a comprobar todo el enum
    for cell in &row {
        if let SpreadsheetCell::Int(a) = cell {
            println!("{a}");
        }
    }

    {
        //Vive dentro de las {} si sale, se borra de la memoria.
        let o = vec![1, 2, 3, 4, 5];
        println!("{o:?}");
    }
    //println!("{o:?}"); da error.
}

pub fn string() {
    //Creamos una cadena de String vacia. (Seria como un vector).
    let mut s = String::new();

    //Cuando hacemos un new usamos push_str para que no de advertencia.
    s.push_str("holaaaa");
    println!("Push_str: {s}");

    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2; //s1 deja de estar disponible. si lo queremos ver da error. mientras que s2 no da error si lo queremos ver

    println!("s3: {s3}, s2: {s2}, s1: No esta disponible");

    println!("\n");

    //Iterar String.
    for a in s3.chars() {
        print!("{a}");
    }

    println!("\n");

    //Iterar String pero muestra los bytes sin procesas Ej: l es 108
    for a in s3.bytes() {
        println!("{a}");
    }
}

pub fn hash_map() {
    //HashMap<K, V> k: Clave (String), V: valor

    let clave = String::from("Sueldo");
    //Todos los valores que metamos en un mismo hashMap tiene que tener el mismo tipo de valor
    let valor = 120;

    let mut mapa = HashMap::new();

    mapa.insert(clave, valor);

    //aqui no se puede acceder a clave(variables), se los comio le hashmap.
    //print!("clave: {clave}");

    //Si no encuentra la clave muestra un 0 por defecto
    println!("Hash Map: {}", mapa.get("Sueldo").copied().unwrap_or(0));

    //Podemos iterarlo
    for (clave, valor) in &mapa {
        println!("Clave: {clave}, Valor: {valor}");
    }

    //Remplazando valor
    let mut map1 = HashMap::new();

    map1.insert(String::from("Sueldo"), 190);

    println!(
        "antes del remplazo de datos: {}",
        map1.get("Sueldo").copied().unwrap_or(0)
    );

    map1.insert(String::from("Sueldo"), 120);

    println!(
        "Remplazo de datos: {}",
        map1.get("Sueldo").copied().unwrap_or(0)
    );

    //                no actualiza los datos. solo agrega si no existe la clave.

    //Insertar clave valor solo si no existe una clave
    let mut map2 = HashMap::new();

    //Valor por defecto del map
    map2.insert(String::from("Sueldo"), 200);

    println!(
        "Vemos la clave de sueldo antes de actualizar: {}",
        map2.get("Sueldo").copied().unwrap_or(0)
    );

    //verificamos si existe la clave "Sueldo" si existe no hace nada
    map2.entry(String::from("Sueldo")).or_insert(400);

    println!(
        "Verificamos la clave sueldo si existe, no hace nada: {}",
        map2.get("Sueldo").copied().unwrap_or(0)
    );

    println!(
        "Aqui no existe la clave mapa, por eso da 0: {}",
        map2.get("Mapa").copied().unwrap_or(0)
    );

    //como no existe tiempo. lo agrega al mapa
    map2.entry(String::from("Mapa")).or_insert(600);

    println!(
        "Retorno del entry si no existe la clave: {}",
        map2.entry(String::from("Mapa")).or_insert(600)
    );

    //es &mut lo que con *x lo podemos modificar
    let x = map2.entry(String::from("Mapa")).or_insert(600);

    //el map2 retorna la direccion de memoria que podemos modificarlo
    *x += 600;

    println!(
        "Aqui ya existe mapa asi que lo mostramos: {}",
        map2.get("Mapa").copied().unwrap_or(0)
    );

    /*

    map3.entry("hello"): Buscas el casillero "hello".

    .or_insert(0): ¿Está vacío? Sí. -> Escribe un 0.

    let count: Ahora count es tu dedo apuntando a ese 0 dentro del mapa.

    println!("{count}"): Imprime 0 (porque es lo que hay ahora mismo).

    *count += 1: Sin sacar el dedo del casillero, cambias el valor. 0 se convierte en 1.

    Estado del Mapa: {"hello": 1}

    */

    //    actualizamos un valor en funcion al anterior
    let text = "hello world wonderful world";

    let mut map3 = HashMap::new();

    for word in text.split_whitespace() {

        //aca count es una direccion de memoria 0xf02123131....
        let count = map3.entry(word).or_insert(0);

        //Aqui count es un valor i32 completamente modificable.
        *count += 1;
    }
}
