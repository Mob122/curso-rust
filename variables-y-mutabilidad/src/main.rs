// #![allow(unused_variables)]
// const TASA_DE_CAMBIO: f64 = 1.2; // constante global, se recomienda usar mayúsculas y guiones bajos para separar palabras.
const PUNTOS_ATERRIZAJE: i32 = 6;

// type Metros = i32;

// #[allow(unused_variables)]
fn main() {
//     let manzanas = 50; 
//     let naranjas = 14 + 3;
//     let _frutas = manzanas + naranjas; // _ agregarlo para evitar advertencias.

//     println!("Este año, mi jardin tiene {0} manzanas", manzanas - 10); // {} se le denomina interpolar.    
//     println!("Este año, mi jardin tiene {manzanas} manzanas y {naranjas} naranjas, lo que hace un total de {_frutas} frutas.");

    // let mut repeticiones = 10;

    // println!("Yo planeo hacer {repeticiones} repeticiones de abdominales hoy.");

    // repeticiones = 15;

    // println!("Yo ahora planeo hacer {repeticiones} repeticiones de abdominales hoy.");

    // let gramos_de_proteina = "100.345";
    // let gramos_de_proteina = 100.345;
    // let mut gramos_de_proteina = 100;

    // gramos_de_proteina = 200;

    // let precio_cafe = 5.99;    

    // {   
    //     let precio_cafe = 4.99;
    //     println!("El precio {precio_cafe} dentro del scope");
    // }

    // println!("El precio {precio_cafe} fuera del scope");

    // println!("La tasa de cambio es: {TASA_DE_CAMBIO}");
    // #[allow(unused_variables)]
    // let longitud_carrera_milla: Metros = 1600;
    // #[allow(unused_variables)]
    // let longitud_carrera_dos_millas: Metros = 3200;

    // println!("La longitud de la carrera de una milla es: {longitud_carrera_milla} metros");
    // println!("La longitud de la carrera de dos millas es: {longitud_carrera_dos_millas} metros");

    let estacion: &str = "invierno";
    let mut punto_corte: i32 = 28;
    punto_corte = 35;

    let tiempo_evento = "06:00";
    let tiempo_evento = 6;

    println!("La estacion es {estacion}, el punto de corte es {punto_corte}, el tiempo del evento es {tiempo_evento} y la tasa de cambio es {PUNTOS_ATERRIZAJE}");
    println!("La estacion es {}, el punto de corte es {} y el tiempo del evento es {}", estacion, punto_corte, tiempo_evento);
    println!("La estacion es {0}, el punto de corte es {1} y el tiempo del evento es {2}", estacion, punto_corte, tiempo_evento);

    #[allow(unused_variables)]
    let bebida_favorita = "té";
}
