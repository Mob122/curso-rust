// fn main() {
//     // // let peliculas_marvel = ["Iron Man", "El Increíble Hulk", "Iron Man 2" ];
    
//     // let diametros_pizza = Vec::<i32>::new();
//     // println!("{diametros_pizza:?}");

//     // let pastas = Vec::<&str>::new();
//     // println!("{pastas:?}");
    
//     // // vec!
//     // let colores = vec!["rojo", "verde", "azul"];
//     // println!("{colores:?}");
    

//     // let mut diametros_pizza = vec![8, 10, 12, 14];

//     // diametros_pizza.push(17);
//     // diametros_pizza.push(20);

//     // diametros_pizza.insert(0, 1);

//     // let ultimo_diametro = diametros_pizza.pop();
//     // println!("El último diámetro es: {ultimo_diametro:?}");

//     // let primer_diametro = diametros_pizza.remove(0);
//     // println!("El primer diámetro es: {primer_diametro:?}");

//     // println!("{diametros_pizza:?}");


//     let peperoni = String::from("peperoni");
//     let champinon = String::from("champiñon");
//     let pina = String::from("piña");

//     let mut pizzas = vec![peperoni, champinon, pina];

//     // let referencia = &pizzas[2];

//     // println!("La pizza es: {referencia}");

//     // let rebanada_pizza = &pizzas[0..2];

//     // println!("Las pizzas son: {rebanada_pizza:?}");

//     // let opcion = pizzas.get(50);

//     // match opcion {
//     //     Some(pizza) => println!("La pizza es: {pizza}"),
//     //     None => println!("No hay pizza en esa posición"),
//     // }

//     // let mut pizzas_deliciosas = pizzas;
//     // let referencia_pizza = &pizzas_deliciosas[1];
//     // println!("{}", referencia_pizza); 

//     // pizzas_deliciosas.push(String::from("cuatro quesos"));

//     pizzas[1] = String::from("jamón y queso");
//     println!("{pizzas:?}");

//     let pizza_objetivo = &mut pizzas[2];    
//     pizza_objetivo.push_str(" y manzana");
//     println!("{pizzas:?}");

//     let pizza_otra = &pizzas[2];
//     let pizza_otra_2 = &pizzas[2];
//     println!("La pizza es: {pizza_otra} y {pizza_otra_2}");
//     println!("{pizzas:?}");
// }

// fn main() {
//     let mut estaciones = Vec::<&str>::with_capacity(4);
//     println!("Longitud: {}, Capacidad: {}", estaciones.len(), estaciones.capacity());

//     estaciones.push("Verano");
//     estaciones.push("Otoño");
//     estaciones.push("Invierno");
//     estaciones.push("Primavera");

//     println!("Longitud: {}, Capacidad: {}", estaciones.len(), estaciones.capacity());

//     estaciones.push("Verano 2");

//     println!("Longitud: {}, Capacidad: {}", estaciones.len(), estaciones.capacity());
// }
