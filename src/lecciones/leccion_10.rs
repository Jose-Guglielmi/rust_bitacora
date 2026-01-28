// CAPÍTULO 10: GENÉRICOS, TRAITS Y LIFETIMES
use std::fmt::Display;

pub fn genericos_rust() {
    println!("--- 1. GENÉRICOS (Evitar duplicación) ---");
    demo_genericos();

    println!("\n--- 2. TRAITS (Comportamiento compartido) ---");
    demo_traits();

    println!("\n--- 3. LIFETIMES (Validando referencias) ---");
    demo_lifetimes();
}

// ==========================================
// 1. GENÉRICOS (GENERICS) <T>
// ==========================================

// Definimos una estructura que puede contener CUALQUIER tipo 'T'.
#[derive(Debug)]
struct Punto<T> {
    x: T,
    y: T,
}

// También podemos tener múltiples tipos genéricos <T, U>
#[derive(Debug)]
struct PuntoMixto<T, U> {
    x: T,
    y: U,
}

// Implementación de métodos para un tipo genérico específico
impl<T> Punto<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// Restricción: Este método solo existe si T es f32 (float)
impl Punto<f32> {
    fn distancia_al_origen(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

fn demo_genericos() {
    // Rust infiere que T es un entero (i32)
    let entero = Punto { x: 5, y: 10 };
    
    // Rust infiere que T es un flotante (f64)
    let flotante = Punto { x: 1.0, y: 4.0 };

    println!("Punto entero: {:?}", entero);
    println!("Punto flotante: {:?}", flotante);

    // Ejemplo mixto
    let mixto = PuntoMixto { x: 5, y: "Hola" }; // T=i32, U=&str
    println!("Mixto: {:?}", mixto);
}

// ==========================================
// 2. TRAITS (INTERFACES)
// ==========================================

// Definimos el comportamiento: "Algo que puede resumirse"
pub trait Resumen {
    // Solo firmamos el método, quien lo use debe programar el cuerpo
    fn resumir(&self) -> String;

    // Método por defecto (opcional sobreescribirlo)
    fn resumen_default(&self) -> String {
        String::from("(Leer más...)")
    }
}

// Estructura 1: Noticia
pub struct Noticia {
    pub titular: String,
    pub autor: String,
    pub contenido: String,
}

// Implementamos el Trait para Noticia
impl Resumen for Noticia {
    fn resumir(&self) -> String {
        format!("{}, por {}", self.titular, self.autor)
    }
}

// Estructura 2: Tweet
pub struct Tweet {
    pub usuario: String,
    pub contenido: String,
}

// Implementamos el Trait para Tweet
impl Resumen for Tweet {
    fn resumir(&self) -> String {
        format!("{}: {}", self.usuario, self.contenido)
    }
}

// Función que acepta CUALQUIER cosa que implemente el trait Resumen
// Sintaxis "impl Trait"
fn notificar(item: &impl Resumen) {
    println!("¡Noticia de último minuto! {}", item.resumir());
}

fn demo_traits() {
    let tweet = Tweet {
        usuario: String::from("rust_fan"),
        contenido: String::from("¡Los traits son poderosos!"),
    };

    let noticia = Noticia {
        titular: String::from("Rust gana popularidad"),
        autor: String::from("Juan Pérez"),
        contenido: String::from("Bla bla bla..."),
    };

    // Polimorfismo: La misma función acepta tipos distintos
    notificar(&tweet);
    notificar(&noticia);
    
    // Usando el método por defecto
    println!("Default: {}", tweet.resumen_default());
}

// ==========================================
// 3. LIFETIMES (TIEMPOS DE VIDA) 'a
// ==========================================

/* El problema: Rust necesita saber cuánto tiempo viven las referencias
   para evitar "Dangling Pointers" (punteros colgando a memoria vacía).
   
   Regla de oro: Si una función devuelve una referencia, esa referencia 
   debe estar ligada a uno de los parámetros de entrada.
*/

// <'a>: Definimos un lifetime genérico 'a.
// Le decimos a Rust: "x" e "y" viven al menos tanto como 'a, 
// y el resultado también vivirá tanto como 'a.
fn mayor<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// Estructuras con referencias: También necesitan lifetimes
// Explicación: "ImportanteExcerpt" no puede vivir más que la 'parte' a la que hace referencia.
struct ImportanteExcerpt<'a> {
    parte: &'a str,
}

fn demo_lifetimes() {
    let string1 = String::from("cadena larga");
    let resultado;
    
    {
        let string2 = String::from("xyz");
        // Aquí pasamos referencias. Rust verifica que 'string2' viva lo suficiente
        // para ser devuelta en 'resultado'.
        resultado = mayor(string1.as_str(), string2.as_str());
        println!("La cadena más larga es: {}", resultado);
    } 
    // Si intentáramos usar 'resultado' aquí afuera, fallaría si string2 murió antes.

    // Ejemplo struct con lifetime
    let novela = String::from("Llamadme Ismael. Hace unos años...");
    let primera_sentencia = novela.split('.').next().expect("No hay puntos");
    
    let i = ImportanteExcerpt {
        parte: primera_sentencia,
    };
    
    println!("Extracto: {}", i.parte);
}

// ==========================================
// BONUS: COMBINANDO TODO
// ==========================================

// Esta función usa:
// 1. Generics (T)
// 2. Trait Bounds (Display)
// 3. Lifetimes ('a)
fn mostrar_y_anunciar<'a, T>(x: &'a str, y: T) -> &'a str
where
    T: Display, // T debe poder imprimirse
{
    println!("Anuncio: {}", y);
    x
}