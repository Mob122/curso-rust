// // #[derive(Debug)] // Esto permite imprimir la estructura usando {:?} porque lo que hace es implementar el trait Debug para la estructura Cafe.
// // struct Cafe {
// //     precio: f64,
// //     nombre: String,
// //     es_caliente: bool,
// // }

// // fn main() {
// //     // let cafe = ("Caramelo Macchiato", 4.5, true); 

// //     // let mut beverage = Cafe {
// //     //     nombre: String::from("Mocha"),
// //     //     precio: 4.99,
// //     //     es_caliente: true,
// //     // };

// //     // beverage.nombre = String::from("Caramelo Macchiato");
// //     // beverage.precio = 4.5;

// //     // println!("El café {} cuesta ${} y es caliente: {}", beverage.nombre, beverage.precio, beverage.es_caliente);

// //     let mut mocha = hacer_cafe(String::from("Mocha"), 4.99, true);
    
// //     // println!("El café {} cuesta ${} y es caliente: {}", mocha.nombre, mocha.precio, mocha.es_caliente);
    
// //     // let caramelo_macchiato = Cafe {
// //     //     nombre: String::from("Caramelo Macchiato"),
// //     //     ..mocha
// //     // };
// //     // println!("El café {} cuesta ${} y es caliente: {}", caramelo_macchiato.nombre, caramelo_macchiato.precio, caramelo_macchiato.es_caliente); 

// //     // tomar_cafe(&mut mocha);

// //     // println!("Después de tomar el café, {} cuesta ${} y es caliente: {}", mocha.nombre, mocha.precio, mocha.es_caliente);

// //     println!("{:?}", mocha);
// // }


// // fn hacer_cafe(nombre: String, precio: f64, es_caliente: bool) -> Cafe {
// //     Cafe {
// //         nombre,
// //         precio,
// //         es_caliente,
// //     }
// // } 

// // fn tomar_cafe(cafe: &mut Cafe) {    
// //     println!("Disfrutando del café {} que cuesta ${} y es caliente: {}", cafe.nombre, cafe.precio, cafe.es_caliente);
// //     cafe.es_caliente = false;
// //     cafe.precio = 0.0;
// // }

// #[derive(Debug)]
// struct MiloJCancion {
//     titulo: String,
//     lanzamiento: u32,
//     duracion_segundos: u32,    
// }

// impl MiloJCancion {
//     fn new(titulo: String, lanzamiento: u32, duracion_segundos: u32) -> Self {
//         Self {
//             titulo,
//             lanzamiento,
//             duracion_segundos,
//         }
//     }
// }

// impl MiloJCancion {
//     // Estructura inmutable (el parametro self toma la propiedad de la estructura).
//     // Referencia de la estructura inmutable (el parametro self toma una referencia inmutable de la estructura, no se mueve la propiedad de la estructura y no permite modificarla).
//     fn mostrar_info_cancion(&self) {
//         println!("Titulo: {}", self.titulo);
//         println!("Lanzamiento: {}", self.lanzamiento);
//         println!("Año desde lanzamiento: {}", self.anio_desde_lanzamiento());
//         println!("Duración: {} segundos", self.duracion_segundos);
//     }
    
//     // Estructura mutable (el parametro self toma la propiedad de la estructura y permite modificarla).
//     // Referencia de la estructura mutable (el parametro self toma una referencia mutable de la estructura, no se mueve la propiedad de la estructura y permite modificarla).
//     fn doble_largo(&mut self) {
//         self.duracion_segundos  = self.duracion_segundos * 2;
//         // println!("{:?}", self);
//     }

//     fn es_mas_largo(&self, otra: &Self) -> bool {
//         self.duracion_segundos > otra.duracion_segundos
//     }

//     fn anio_desde_lanzamiento(&self) -> u32 {
//         2026 - self.lanzamiento
//     }

// }

// fn main() {
//     // let mut cancion = MiloJCancion {
//     //     titulo: String::from("Canción de ejemplo"),
//     //     lanzamiento: 2024,
//     //     duracion_segundos: 180,
//     // };

//     // cancion.mostrar_info_cancion();    
//     // cancion.doble_largo();
//     // cancion.mostrar_info_cancion();    

//     // let milagrosa = MiloJCancion {
//     //     titulo: String::from("Milagrosa"),
//     //     lanzamiento: 2024,
//     //     duracion_segundos: 180,
//     // };

//     // let solificante = MiloJCancion {
//     //     titulo: String::from("Solificante"),
//     //     lanzamiento: 2024,
//     //     duracion_segundos: 200,
//     // };

//     // if milagrosa.es_mas_largo(&solificante) {
//     //     println!("La canción {} es más larga que {}", milagrosa.titulo, solificante.titulo);
//     // } else {
//     //     println!("La canción {} es más corta que {}", milagrosa.titulo, solificante.titulo);
//     // }

//     // milagrosa.mostrar_info_cancion();

//     let milagrosa = MiloJCancion::new(String::from("Milagrosa"), 2024, 180);
// }

// // Patrón de diseño Builder: Permite construir un objeto paso a paso y proporciona una interfaz fluida para configurar sus propiedades. Esto es útil cuando un objeto tiene muchas propiedades opcionales o cuando se desea crear objetos complejos de manera más legible y mantenible.
// #[derive(Debug)]
// struct Computadora {
//     cpu: String,
//     memoria: u32,
//     capacidad_disco_duro: u32
// }

// impl Computadora {
//     fn new(cpu: String, memoria: u32, capacidad_disco_duro: u32) -> Self {
//         Self {
//             cpu,
//             memoria,
//             capacidad_disco_duro
//         }
//     }

//     fn actualizar_cpu(&mut self, nueva_cpu: String) -> &mut Self {
//         self.cpu = nueva_cpu;
//         self
//     }

//     fn actualizar_memoria(&mut self, nueva_memoria: u32) -> &mut Self {
//         self.memoria = nueva_memoria;
//         self
//     }

//     fn actualizar_capacidad_disco_duro(&mut self, nueva_capacidad: u32) -> &mut Self {
//         self.capacidad_disco_duro = nueva_capacidad;
//         self
//     }
// }

// fn main() {
//     let mut computadora = Computadora::new(String::from("Intel Core i7"), 16, 512);
//     println!("{:?}", computadora);

//     computadora
//     .actualizar_cpu(String::from("AMD Ryzen 9"))
//     .actualizar_memoria(32)
//     .actualizar_capacidad_disco_duro(1024);

//     println!("{:?}", computadora);
// }

// // Estructura tipo Tupla: Es una estructura que no tiene nombre para sus campos, y se accede a ellos mediante índices. Se utiliza cuando los campos son pocos y no es necesario darles nombres descriptivos. Se define con paréntesis en lugar de llaves, y se accede a sus campos mediante índices numéricos (0, 1, 2, ...). Se utiliza cuando los campos son pocos y no es necesario darles nombres descriptivos. Se define con paréntesis en lugar de llaves, y se accede a sus campos mediante índices numéricos (0, 1, 2, ...).

// // Horas, minutos.
// struct CortaDuracion(u32, u32);

// impl CortaDuracion {
//     fn new(horas: u32, minutos: u32) -> Self {
//         Self(horas, minutos)
//     }
// }

// // Años, meses.
// struct LargaDuracion(u32, u32);

// fn main() {
//     let turno_trabajo = CortaDuracion::new(8, 0);
//     println!("{} horas y {} minutos", turno_trabajo.0, turno_trabajo.1);

//     let era = LargaDuracion(2024, 6);
//     println!("{} años y {} meses", era.0, era.1);

//     ir_al_trabajo(turno_trabajo);    

    
//     // let turno_trabajo = (8, 0);
//     // let era = (2024, 6);

//     // ir_al_trabajo(turno_trabajo);
//     // ir_al_trabajo(era);
// }

// fn ir_al_trabajo(longitud: CortaDuracion) {
//     println!("Paso en el trabajo {} horas y {} minutos", longitud.0, longitud.1);
// }

// Estructura vacía: Es una estructura que no tiene campos, y se utiliza cuando se necesita un tipo de datos que no almacena información, pero que puede tener métodos asociados.
// struct Vacio;

// fn main() {
//     let mi_estructura_vacia = Vacio;
// }

#[derive(Debug)]
struct Vuelo {
    origen: String,
    destino: String,
    precio: f64,
    pasajeros: u32
}

impl Vuelo {
    fn new(origen: String, destino: String, precio: f64, pasajeros: u32) -> Self {
        Self {
            origen,
            destino, 
            precio,
            pasajeros
        }
    }

    fn cambiar_destino(&mut self, nuevo_destino: String) -> &mut Self {
        self.destino = nuevo_destino;
        self
    }

    fn incrementar_precio(&mut self) -> &mut Self {
        self.precio *= 1.2;
        self
    }

    fn itinerario(&mut self) -> &mut Self {
        println!("{} pasajero, $ {} : {} -> {}", self.pasajeros, self.precio, self.origen, self.destino);
        self
    }


}

fn main() {
    /*
    Define una estructura `Vuelo` con los siguientes campos:
    - un campo `origin` (String)
    - un campo `destination` (String)
    - un campo `price` (f64)
    - un campo `passengers` (u32)

    Deriva la implementación del rasgo (trait) `Debug` para la estructura `Flight`.

    Define una función constructora `new` que devuelva una nueva
    instancia de `Flight`.

    Define un método `change_destination` que acepte un nuevo
    destino y sobrescriba el valor del campo `destination`.

    Define un método `increase_price` que incremente el valor
    de `price` en un 20 % (multiplica el campo `price` por 1,20).
    Asegúrate de guardar el nuevo valor en el campo `price`.

    Define un método `itinerary` que imprima los campos
    `origin` y `destination` con el siguiente formato:
    (origin -> destination).

    Utiliza la función constructora para crear una nueva instancia de `Flight`
    dentro de la función `main`. Invoca todos los métodos definidos.
    Imprime la estructura en formato `Debug` para confirmar que
    se actualiza tal como esperas.

    Utiliza la sintaxis de actualización de estructuras (struct update syntax) para copiar los campos
    `price` y `passengers` a una nueva instancia de `Flight`. Asegúrate de proporcionar
    nuevos valores de tipo `String` para los campos restantes, a fin de garantizar
    que la propiedad (ownership) no se transfiera. Asigna el nuevo `Flight` a una variable distinta.
    */

    let mut lima_a_china = Vuelo::new(String::from("Lima"), String::from("Moscu"), 3000.0, 1);

    lima_a_china.itinerario();

    lima_a_china.cambiar_destino(String::from("China")).incrementar_precio().itinerario();
}