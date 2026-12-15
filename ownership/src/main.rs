// fn main() {
//     let edad = 23;

//     {
//         let es_linda = true;
//     } // es_lindo deja de existir aquí.


//     // La variable edad existe aquí, por lo que podemos usarla.
// } // La variable edad deja de existir aquí.

fn main() {
    let tiempo = 2025;
    let anio = tiempo; // Todos implementan el trait Copy, por lo que podemos copiar el valor de tiempo en anio sin problemas.

    println!("El tiempo es {} y el año es {}", tiempo, anio); 
}