// fn main() {
//     let edad = 23;

//     {
//         let es_linda = true;
//     } // es_lindo deja de existir aquí.


//     // La variable edad existe aquí, por lo que podemos usarla.
// } // La variable edad deja de existir aquí.

fn main() {
    // let tiempo = 2025;
    // let anio = tiempo; // Todos implementan el trait Copy, por lo que podemos copiar el valor de tiempo en anio sin problemas.

    // println!("El tiempo es {} y el año es {}", tiempo, anio); 
    
    // let texto: String = String::new();
    // let dulce = String::from("dulce");
    
    // let mut nombre = String::from("Martin");

    // println!("El nombre es {}", nombre);
    
    // nombre.push_str(" Reyes");
    // println!("El nombre es {}", nombre);

    // nombre.push_str(" Rojas");
    // println!("El nombre es {}", nombre);

    // let persona = String::from("Martin");
    // let genio: String = persona; // persona deja de existir aquí, ya que String no implementa el trait Copy.

    // println!("El genio es {}", genio); 

    // let persona = String::from("Martin");
    // drop(persona); // persona deja de existir aquí, ya que String no implementa el trait Copy.

    // let persona = String::from("Martin");
    // let genio = persona.clone(); // persona sigue existiendo aquí, ya que hemos creado una copia de la cadena original utilizando el método clone().

    // println!("El genio es {}", genio);

    // let mi_valor_pila = 2;
    // let mi_referencia_entera = &mi_valor_pila; // Creamos una referencia a la variable mi_valor_pila.

    // println!("El valor de mi_referencia_entera es: {}", *mi_referencia_entera);

    // let mi_valor_heap = String::from("Martin");
    // let mi_referencia_heap = &mi_valor_heap; // Creamos una referencia a la variable mi_valor_heap.
    // println!("El valor de mi_referencia_heap es: {}", *mi_referencia_heap);

    // let helado = "Galleta y Crema";
    // let postre = helado; // Todos implementan el trait Copy, por lo que podemos copiar el valor de helado en postre sin problemas.

    // let manzanas = 6;
    // imprimir_mi_valor(manzanas);

    // let naranjas = String::from("Naranjas");
    // imprimir_mi_valor_string(&naranjas);
    // println!("El valor de naranjas es: {}", naranjas); // Esto generará un error de compilación, ya que la propiedad de la cadena se transfirió a la función imprimir_mi_valor_string y naranjas ya no es válida.

    // let hamburguesa = String::from("Hamburguesa");
    // agregar_una_cadena(hamburguesa);    
    // let pastel = hacer_pastel_horno();   
    // println!("El pastel es: {}", pastel);

    // let mut actual_comida = String::new();
    // actual_comida = agregar_harina(actual_comida);

    /*
    Declara una variable `is_concert` establecida como un valor booleano.
    Declara una variable `is_event` asignada a `is_concert`.
    ¿Rust transferirá la propiedad (ownership)? Indica tu respuesta y, a continuación, confírmala
    intentando imprimir ambas variables.

    Declara una variable `sushi` y asígnale el literal de cadena "Salmon".
    Declara una variable `dinner` y asígnale la variable `sushi`.
    ¿Rust transferirá la propiedad? Indica tu respuesta y, a continuación, confírmala
    intentando imprimir ambas variables.

    Repite el ejemplo anterior, pero utiliza un `String` almacenado en el *heap* (memoria dinámica).
    ¿Rust transferirá la propiedad? Explica por qué el resultado es diferente
    al de la operación anterior.

    El método `clear` modifica un `String` (en el *heap*) para dejarlo sin contenido.
    Declara una función `eat_meal` que acepte un parámetro `meal`
    de tipo `String`. Dentro del cuerpo de `eat_meal`, invoca el método `clear`
    sobre el parámetro `meal`.

    En la función `main`, invoca la función `eat_meal` y pásale
    tu `String` con el valor "Salmon". Explica qué sucede cuando se ejecuta la función `eat_meal`.
    Describe el proceso completo de transferencia de propiedad del `String` "Salmon"
    a lo largo del programa.

    Supongamos que queremos conservar el `String` después de llamar a `eat_meal`.
    ¿Cómo podemos seguir teniendo acceso al `String` dentro de la función `main`?
    Imprime el `String` (que ahora estará vacío).
    */

    let es_concierto = true;
    let es_evento = es_concierto;

    // No va a transferir porque esta haciendo una copia gracias al Trait Copy para variables estaticas (stack), es decir, son variables independientes.
    println!("El concierto es {}", es_concierto);
    println!("El evento es {}", es_evento);

    let sushi = "Salmon";
    let cena = sushi;

    // No hay transferencia porque también para los tipos de referencia se hace una copia gracias al Trait Copy.
    println!("Sushi es {}", sushi);
    println!("La cena es {}", cena);

    let sushi = String::from("Salmon");
    // let cena = sushi;

    // Si hay tranferencia porque una variable dinámica no tiene el Trait Copy, por ende se transfiere a la otra variable.

    // Lo que sucede es que cuando se llama a la función `comer_comida`, la propiedad del `String` "Salmon" se transfiere a la variable `comida` dentro de la función. Esto significa que después de llamar a `comer_comida`, la variable `sushi` ya no es válida y no se puede utilizar en el ámbito de la función `main`. La función `comer_comida` modifica el contenido del `String` al llamar al método `clear`, dejando el `String` vacío.
    let comida: String = comer_comida(sushi);
    println!("El valor de comida es: {}", comida);
}

// fn imprimir_mi_valor(valor: i32) {
//     println!("El valor es: {}", valor);
// }

// fn imprimir_mi_valor_string(valor: &String) {
//     println!("El valor es: {}", valor);
// }

// fn agregar_una_cadena(mut cadena: String)  {
//     cadena.push_str(" y Ensalada");
//     println!("El valor de cadena es: {}", cadena);
// }

// fn hacer_pastel_horno() -> String {
//     String::from("Pastel de Chocolate")
// }

// fn agregar_harina(mut comida: String) -> String {
//     comida.push_str("Agregar Harina");
//     comida
// }

fn comer_comida(mut comida: String) -> String {
    comida.clear();
    comida
}