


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

use std::vec;

fn main() {
    let mut salsas = vec![
        String::from("Salsa de tomate"),
        String::from("Salsa de queso"),
        String::from("Salsa picante"),
    ];

    // if let Some(salsa) = salsas.pop() {
    //     println!("La salsa seleccionada es: {}", salsa);
    // }

    while let Some(salsa) = salsas.pop() {
        println!("La salsa seleccionada es: {}", salsa);
    }
}