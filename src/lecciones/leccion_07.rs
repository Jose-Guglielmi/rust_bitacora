/// Esta oficina (módulo) maneja la seguridad.
pub mod sistema_seguridad {

    /// Esta struct es pública, pero sus campos no lo son por defecto.
    pub fn abrir_puerta_principal() {
        println!("Puerta principal abierta.");
        activar_sensores_internos(); // Esto funciona porque estamos DENTRO del mismo módulo.
    }

    /// Esta función NO tiene 'pub'. Es PRIVADA.
    /// Nadie fuera de este archivo puede llamarla.
    fn activar_sensores_internos() {
        println!("Sensores internos activados (Acceso restringido).");
    }

    /// Módulo anidado: Una caja fuerte dentro de la oficina.
    pub mod caja_fuerte {
        pub fn consultar_saldo() {
            println!("Consultando saldo... Acceso concedido.");
            // Podemos usar 'super' para subir un nivel en la jerarquía
            super::registrar_acceso();
        }
    }

    fn registrar_acceso() {
        println!("Log: Se ha accedido a la caja fuerte.");
    }
}
// uso en el main
/*

use crate::Lecciones::leccion_07; //caso 1
0
mod lecciones; //caso 2


fn main() {
    // 2. Para usar algo, escribimos la ruta completa:
    // lecciones -> leccion_07 -> sistema_seguridad -> abrir_puerta_principal
    lecciones::leccion_07::sistema_seguridad::abrir_puerta_principal();

    // 3. Esto daría ERROR porque es privada:
    // lecciones::leccion_07::sistema_seguridad::activar_sensores_internos();

    // 4. Usando un atajo con 'use' para no escribir tanto:
    use lecciones::leccion_07::sistema_seguridad::caja_fuerte;

    caja_fuerte::consultar_saldo();
}

src/
├── main.rs          <-- El "Jefe". Conoce a todos los módulos.
└── lecciones/       <-- Una carpeta que actúa como un contenedor.
    ├── mod.rs       <-- El "Secretario" de la carpeta. Dice qué hay adentro.
    └── leccion_07.rs <-- La oficina específica con el código.


  Concepto,        Qué hace,                                         Metáfora
  mod,             Declara un nuevo módulo o archivo.,               """Aquí hay una habitación""."
  pub,             Hace que un elemento sea visible desde afuera.,   """La puerta está abierta""."
  use,             Crea un atajo para una ruta larga.,               """Poner un marcador en el libro""."
  super,           Accede al módulo padre (un nivel arriba).,        """Subir un piso por las escaleras""."

*/
