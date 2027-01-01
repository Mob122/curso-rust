// #[derive(Debug)]
// struct CofreTesoro<T> {
//     capitan: String,
//     tesoro: T,
// }

// impl CofreTesoro<String> {
//     fn limpiar_tesoro(&mut self) {
//         self.tesoro = self.tesoro.trim().to_string();
//     }
// }

// impl CofreTesoro<[&str; 3]> {
//     fn tesoro_de_monto(&self) -> usize {
//         self.tesoro.len()
//     }
// }

// impl<T> CofreTesoro<T> {
//     fn capitan_mayuscula(&self) -> String {
//         self.capitan.to_uppercase()
//     }
// }

// fn main() {
//     let cofre_oro = CofreTesoro {
//         capitan: String::from("Jack Sparrow"),
//         tesoro: "Oro"
//     };
//     println!("{}", cofre_oro.capitan_mayuscula());

//     let mut cofre_plata = CofreTesoro {
//         capitan: String::from("Hector Barbossa"),
//         tesoro: String::from("    Plata      ")
//     };

//     cofre_plata.limpiar_tesoro();

//     println!("{:?}", cofre_plata);

//     let cofre_especial = CofreTesoro {
//         capitan: String::from("Davy Jones"),
//         tesoro: ["Perlas", "Rubíes", "Esmeraldas"]
//     };

//     println!("El cofre especial tiene {} tesoros.", cofre_especial.tesoro_de_monto());    
//     println!("{:?}", cofre_especial);
// }

// enum Sandwich<T> {
//     Simple,
//     Ingredientes(T),
// }

// fn main() {
//     let champinon = Sandwich::Ingredientes("Champinones");
//     let cebolla = Sandwich::Ingredientes("Cebolla".to_string());

//     let cubierta =  "Mayonesa".to_string();
//     let tocino = Sandwich::Ingredientes(&cubierta);

//     let mut simple: Sandwich<String> = Sandwich::Simple;
//     simple = Sandwich::Ingredientes("Lechuga".to_string());
// }

#[derive(Debug)]
enum ContenidoDigital {
    ArchivoAudio,
    ArchivoVideo
}

#[derive(Debug)]
struct ChatMensajeria<T> {
    contenido: T,
    tiempo: String
}

impl ChatMensajeria<ContenidoDigital> {
    fn consumir_entretenimiento(&self) {
        println!("Viendo un {:?}", self.contenido)
    }
}

impl<T> ChatMensajeria<T> {
    fn recuperar_tiempo(&self) -> String {
        self.tiempo.clone()
    }
}



fn main() {
    /*
    Vamos a modelar un sistema de chat en tiempo real donde los usuarios pueden
    compartir archivos de audio y video.

    Define una enumeración `DigitalContent` con dos variantes:
    `AudioFile` y `VideoFile`. Deriva una implementación de `Debug`.

    Define una estructura `ChatMessage` con dos campos: `content`
    y `time`. La estructura debe definir un tipo genérico, `T`,
    que corresponderá al tipo del campo `content`.
    El campo `time` debe ser siempre un `String`.
    Deriva una implementación de `Debug`.

    Añade un bloque `impl` para las estructuras `ChatMessage` cuyo tipo `T`
    sea la enumeración `DigitalContent`. Define un método `consume_entertainment`
    que imprima el valor del campo `content` en
    formato `Debug`. Por ejemplo: "Watching the AudioFile".

    Añade un bloque `impl` para las estructuras `ChatMessage` con cualquier tipo `T`.
    Define un método `retrieve_time` que devuelva un `String`.
    Debe retornar un clon del campo `time` de
    la estructura.

    En `main`, crea un `ChatMessage` con el campo `content` establecido como un
    segmento de cadena (*string slice*).

    Crea otro `ChatMessage` con el campo `content` establecido como un `String`.

    Crea otro `ChatMessage` con el campo `content` establecido como una
    variante de `DigitalContent`.

    Invoca el método `consume_entertainment` en el
    `ChatMessage` que almacena una variante de `DigitalContent`.

    Invoca el método `retrieve_time` en las 3 instancias de `ChatMessage`
    e imprime el contenido de cada `String` resultante.
    */

    let chat = ChatMensajeria {
        contenido: "Hola segmento de cadena",
        tiempo: String::from("Ahora")
    };

    let chat_2 = ChatMensajeria {
        contenido: String::from("Hola desde un String heap"),
        tiempo: String::from("Ahora 2")
    };

    let chat_3 = ChatMensajeria {
        contenido: ContenidoDigital::ArchivoAudio,
        tiempo: String::from("Ahora 3")
    };

    chat_3.consumir_entretenimiento();

    println!("{}", chat.recuperar_tiempo());
    println!("{}", chat_2.recuperar_tiempo());
    println!("{}", chat_3.recuperar_tiempo());
}