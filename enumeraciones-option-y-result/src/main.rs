


// fn main() {
//     let a = Option::Some(5);
//     let b = Option::Some("hello");
//     let c = Option::Some(true);

//     let a: Option<i32> = Option::Some(5);
//     let a = Option::Some::<i32>(5);

//     let d: Option<&str> = Option::None;

// }


// fn main() {
//     let instrumentos_musicales = [
//         String::from("Guitarra"),
//         String::from("Piano"),
//         String::from("Batería"),
//     ];

//     let bateria: Option<&String> = instrumentos_musicales.get(2);
//     // println!("El instrumento es: {:?}", bateria);

//     // // let validar_instrumento =  bateria.unwrap();
//     // let validar_instrumento =  bateria.expect("El instrumento no existe en el arreglo.");
//     // println!("El instrumento validado es: {:?}", validar_instrumento);

//     tocar(bateria);
//     println!("{:?}", bateria); 

    

//     let instrumento_inexistente: Option<&String> = instrumentos_musicales.get(5);
//     // println!("El instrumento es: {:?}", instrumento_inexistente);
//     // instrumento_inexistente.unwrap(); // Esto causará un pánico porque el valor es None.

//     tocar(instrumento_inexistente);
// }

// fn tocar(opcion_instrumento: Option<&String>) {
//     match opcion_instrumento {
//         Some(instrumento) => println!("Tocando el instrumento: {:?}", instrumento),
//         None => println!("No hay instrumento para tocar."),
//     }
// }

// fn es_articulo_en_inventario(articulo_es_en_sistema: bool, articulo_es_en_inventario: bool) -> Option<bool> {
//     if articulo_es_en_sistema && articulo_es_en_inventario {
//         Some(true)
//     } else if articulo_es_en_sistema {
//         Some(false)
//     } else {
//         None
//     }
// } 

// fn main() {
//     let disponibilidad = es_articulo_en_inventario(false,false);
//     // println!("Disponibilidad del artículo: {:?}", disponibilidad);  

//     match disponibilidad {
//         Some(true) => println!("El artículo está en el sistema y en el inventario."),
//         Some(false) => println!("El artículo está en el sistema pero no en el inventario."),
//         None => println!("El artículo no está en el sistema."),
//     }
// }

// fn main() {
//     let valor_presente = Some(8);
//     let valor_ausente: Option<i32> = None;

//     println!("{}", valor_presente.unwrap_or(0));
//     println!("{}", valor_ausente.unwrap_or(0));
// }

// #[derive(Debug, Clone, Copy)]
// enum MiOpcion {
//     Algo(i32),
//     None
// }

// impl MiOpcion {
//     fn unwrap(self) -> i32 {
//         match self {
//             MiOpcion::Algo(valor) => valor,
//             MiOpcion::None => panic!("Intento de desempaquetar un valor None."),
//         }
//     }

//     fn unwrap_or(self, valor_predeterminado: i32) -> i32 {
//         match self {
//             MiOpcion::Algo(valor) => valor,
//             MiOpcion::None => valor_predeterminado,
//         }
//     }
// }

// fn main() {
//     let opcion_algo = MiOpcion::Algo(10);
//     println!("Valor desempaquetado: {}", opcion_algo.unwrap());
//     println!("Valor desempaquetado o predeterminado: {}", opcion_algo.unwrap_or(0));

//     let opcion_none = MiOpcion::None;
//     // println!("Valor desempaquetado: {}", opcion_none.unwrap()); // Esto causará un pánico.
//     println!("Valor desempaquetado o predeterminado: {}", opcion_none.unwrap_or(0));
// }

// fn main() {
//     let ok: Result<i32, &str> = Ok(5);
//     println!("Resultado exitoso: {:?}", ok);

//     let desastre: Result<i32, &str> = Err("Algo salio mal");
//     println!("Resultado con error: {:?}", desastre);
// }

// fn main() {
//     let texto = "50";
//     let texto_a_numero = texto.parse::<i32>();

//     println!("Resultado de parse: {:?}", texto_a_numero);
// }

// fn dividir(numerador: f64, denominador: f64) -> Result<f64, String> {
//     if denominador == 0.0 {
//         Err(String::from("Error: División por cero"))
//     } else {
//         Ok(numerador / denominador)
//     }
// }

// fn main() {
//     let resultado = dividir(10.0, 5.0);

//     // match resultado {
//     //     Ok(valor) => println!("Resultado de la división: {}", valor),
//     //     Err(mensaje_error) => println!("{}", mensaje_error),
//     // }

//     println!("{}", resultado.is_ok()); // true si es Ok, false si es Err.
//     println!("{}", resultado.is_err()); // true si es Err, false si es Ok.
// }

// fn operacion(bien_exitoso: bool) -> Result<&'static str, &'static str> {
//     if bien_exitoso {
//         Ok("Operación exitosa")
//     } else {
//         Err("Error")
//     }
// }

// fn main() {
//     let mi_resultado = operacion(true);

//     let contenido = match mi_resultado {
//         Ok(valor) => valor.to_string(),
//         Err(mensaje_error) => mensaje_error.to_string(),
//     };

//     println!("{}", mi_resultado.unwrap());
// }

// fn main() {
//     let mut salsas = vec![
//         String::from("Salsa de tomate"),
//         String::from("Salsa de queso"),
//         String::from("Salsa picante"),
//     ];

//     // if let Some(salsa) = salsas.pop() {
//     //     println!("La salsa seleccionada es: {}", salsa);
//     // }

//     while let Some(salsa) = salsas.pop() {
//         println!("La salsa seleccionada es: {}", salsa);
//     }
// }

// Proyecto.
#[derive(Debug)]
struct Comida {
    nombre: String,
}

#[derive(Debug)]
struct Restaurante {
    reservas: u32,
    tiene_plaga_ratones: bool
}

impl Restaurante {
    fn especialidad_chef(&self) -> Option<Comida>  {        
        if self.tiene_plaga_ratones {
            return None;
        };
        
        if self.reservas < 12 {
            Some(Comida { nombre: String::from("Ceviche") })        
        } else {
            Some(Comida { nombre: "Pollo a la brasa".to_string() })
        }
    }

    fn entregar_hamburguesa(&self, direccion: &str) -> Result<Comida, String> {
        if self.tiene_plaga_ratones {
            return Err("Lo siento, nosotros tenemos algun problema".to_string());
        } 
        
        if direccion.is_empty() {
           return Err("No se ha proporcionado una direccion".to_string());
        } 
        
        Ok(Comida { nombre: "Hamburguesa".to_string() })        
    }
}

fn main() {
    /*
    Define una estructura `Food` con un único campo `name`
    de tipo `String`. Deriva una implementación de `Debug`.

    Define una estructura `Restaurant` con un campo `reservations`
    de tipo `u32` y un campo `has_mice_infestation` de tipo
    `bool`. Deriva una implementación de `Debug`.

    Define un método `chef_special` en `Restaurant`.
    Este método debe devolver el plato estrella del restaurante.
    Debe retornar un `Option` que contenga una estructura `Food`.

    Si el restaurante tiene una plaga de ratones, devuelve la
    variante `None`. ¡No hay plato especial del chef!

    Si el restaurante tiene menos de 12 reservas, devuelve una
    instancia de `Food` con el nombre "Uni Sashimi", envuelta en
    la variante `Some`. Si tiene 12 o más reservas,
    devuelve una instancia de `Food` con el nombre "Strip Steak",
    también envuelta en la variante `Some`.

    Define un método `deliver_burger` en `Restaurant`.
    Debe aceptar un `address` (una porción de cadena o *string slice*),
    que representará el lugar donde entregar el pedido. Debe
    retornar un tipo `Result`, donde la variante `Ok` contenga una
    estructura `Food` y la variante `Err` contenga un `String`.

    Si el restaurante tiene una plaga de ratones, devuelve la
    variante `Err` que contenga el `String` "Sorry, we have a
    mice problem".

    Si la dirección proporcionada es una cadena vacía, devuelve la
    variante `Err` con el `String` "No delivery address specified".
    PISTA: Puedes usar el método `is_empty` en una cadena para comprobar
    si tiene 0 caracteres.
    https://doc.rust-lang.org/std/string/struct.String.html#method.is_empty

    De lo contrario, ¡el pedido está listo para ser entregado! Devuelve la
    variante `Ok` que contenga una estructura `Food` con el `name` "Burger".

    En la función `main`, crea una instancia de `Restaurant`
    con 11 reservas y una plaga de ratones.

    Invoca el método `chef_special` e imprime su valor de retorno. Debería ser la variante `None`.

    Invoca el método `deliver_burger` con el argumento `"123 Elm Street"` e imprime su valor de retorno. Debería ser la variante `Err`.

    Crea otra instancia de `Restaurant` con 15 reservas y sin infestación de ratones.

    Invoca el método `chef_special` e imprime su valor de retorno. Debería ser la variante `Some` conteniendo un `"Strip Steak"`.

    Invoca el método `deliver_burger` con una dirección vacía como argumento. Imprime su valor de retorno. Debería ser la variante `Err`.

    Invoca de nuevo el método `deliver_burger` con una dirección válida como argumento. Imprime su valor de retorno. Debería ser la variante `Ok`, conteniendo una estructura `Food` con el nombre `"Burger"`.
    */
    let restaurante = Restaurante {
        reservas: 11,
        tiene_plaga_ratones: true
    };

    println!("{:?}", restaurante.especialidad_chef());
    println!("{:?}", restaurante.entregar_hamburguesa("123 Callao Centro"));

    let restaurante_2 = Restaurante {
        reservas: 15,
        tiene_plaga_ratones: false
    };

    println!("{:?}", restaurante_2.especialidad_chef());
    println!("{:?}", restaurante_2.entregar_hamburguesa("123 Callao Centro"));


}