// fn main() {
//     let mut actual_comida = String::new();

//     agregar_harina(&mut actual_comida);

//     mostrar_mi_comida(&actual_comida);
// }

// fn agregar_harina(comida: &mut String) {
//     comida.push_str("Agregar harina");
// }

// fn mostrar_mi_comida(meal: &String) {
//     println!("Mi comida es: {}", meal);
// }

// fn main() {
//     // let carro = String::from("Rojo");
//     // let ref1 = &carro;
//     // let ref2 = &carro;

//     // println!("{ref1} y {ref2} y {}", &carro);

//     let mut carro = String::from("Rojo");
//     let ref1 = &mut carro;
//     ref1.push_str(" y Harina");
//     let ref2 = &carro;
    
//     println!("{ref2}");
// }

// fn main() {
//     let mut cafe = String::from("Cafe");
//     // let a = &cafe;

//     // // let b = a; 
//     // let b = &cafe;

//     let a = &mut cafe;
//     let b = a;

//     // println!("b: {b}");
// }

// fn main() {

// }

// // Referencia colgante porque la variable ciudad se destruye al salir de la función crear_ciudad.
// fn crear_ciudad() -> &String {
//     let ciudad = String::from("Lima");    
//     &ciudad
// }

fn main() {
    // let registros = [true, false, true];
    // let primero = registros[0]; 
    // println!("{primero} y {registros:?}");

    // let lenguajes = [String::from("Rust"), String::from("Python"), String::from("Java")];
    // let primero = &lenguajes[0];
    // println!("{primero} y {lenguajes:?}");

    // let registros = (true, false, true);
    // let primero = registros.0; 
    // println!("{primero} y {registros:?}");

    // let lenguajes = (String::from("Rust"), String::from("Python"), String::from("Java"));
    // let primero = &lenguajes.0;
    // println!("{primero} y {lenguajes:?}");
    
    /*
    ¡Modelemos un viaje por carretera!

    Define una función `start_trip` que cree y devuelva
    una cadena (String) con el texto "The plan is...".

    Invoca la función `start_trip` en `main` y guarda su
    valor de retorno en una variable llamada `trip`.

    Queremos pasar esta cadena a tres funciones distintas
    que la modifiquen sin transferir su propiedad (ownership).

    Define una función `visit_philadelphia` que concatene
    el texto "Philadelphia" al final de la cadena. Invoca
    esta función en `main`. Luego, utiliza `push_str` sobre la cadena
    para añadir " and " al final. Asegúrate de
    incluir los espacios.

    Define una función `visit_new_york` que concatene
    el texto "New York" al final de la cadena. Invoca esta función
    en `main`. Repite la lógica anterior para añadir " and "
    al final de la cadena.

    Define una función `visit_boston` que concatene
    el texto "Boston." al final de la cadena. Invoca esta función
    en `main`. Añade un punto al final de la
    cadena/oración.

    Define una función `show_itinerary` que imprima
    la versión final de la cadena. Busca la forma de hacerlo
    sin transferir su propiedad.

    Invoca `show_itinerary`. El resultado final debería ser:

    "The plan is...Philadelphia and New York and Boston."
    */
    let mut viaje = inicio_viaje();

    visitar_filipinas(&mut viaje);
    println!("1. {viaje}");

    visitar_new_york(&mut viaje);
    println!("2. {viaje}");

    visitar_boston(&mut viaje);
    println!("3. {viaje}");

    imprimir_itinerario(&viaje);
}

fn inicio_viaje() -> String {
    String::from("Iniciar viaje a Bolivia")
}

fn visitar_filipinas(viaje: &mut String) {
    viaje.push_str(" A Filipinas");
}

fn visitar_new_york(viaje: &mut String) {
    viaje.push_str(", A New York");
}

fn visitar_boston(viaje: &mut String) {
    viaje.push_str("y A Boston");
}

fn imprimir_itinerario(viaje: &String) {
    println!("\nEl itinerario es {viaje}\n");
}