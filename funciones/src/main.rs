// fn main() {
//     abrir_tienda("Callao");
//     hornear_pizza(20, "queso");
//     valor_agregado();
//     valor_agregado();
//     valor_agregado();

//     abrir_tienda("Miraflores");
// }

// fn abrir_tienda(barrio: &str) {
//     println!("La tienda está abierta en el barrio: {}", barrio);
// }

// fn hornear_pizza(numero: i32, cubierta: &str) {
//     println!("La pizza está horneándose con número {} y cubierta de {}", numero, cubierta);
// }

// fn valor_agregado() {
//     println!("El valor agregado es la calidad del servicio");
// }

// fn main() {
//     let resultado = cuadrado(5);

//     println!("El cuadrado de 5 es: {}", resultado);

//     let resultado = cuadrado(13);

//     println!("El cuadrado de 13 es: {}", resultado);
// }

// fn cuadrado(numero: i32) -> i32 {
//      numero * numero
// }

// fn main() {
//     let resultado = misterio();
// }

// fn misterio() -> () {
//     println!("El resultado de misterio es: {}", 5 + 3);
// }

fn main() {
    // let multiplicar = 3;

    // let calculo_bloque = {
    //     println!("El valor de multiplicar es: {}", multiplicar);   

    //     let multiplicar: i32 = 5;

    //     println!("El valor de multiplicar es: {}", multiplicar);

    //     multiplicar * 2
    // };

    // println!("El valor de calculo_bloque es: {}", calculo_bloque);
    // println!("El valor de multiplicar es: {}", multiplicar);

    /*
    Defina una función apply_to_jobs que acepte un
    Parámetro 'número' (un i32) y un parámetro 'título'
    (una cuerda). Debería imprimir la cadena:
    "Estoy postulando a {número} {título} trabajos".

    Ejemplo:
    apply_to_jobs(35, "Desarrollador Rust")
    -> "Estoy postulando a 35 trabajos de desarrollador de Rust"

    Defina una función is_even que acepte un 'número'
    parámetro (un i32). La función debería devolver un verdadero
    si el número es par y falso si el número es
    extraño.
    Ejemplos:
    is_even(8) -> verdadero
    is_even(9) -> falso

    Definir una función de alfabetos que acepte un 'texto'
    parámetro (un &str). La función debería devolver un
    tupla de dos booleanos. El primer booleano debería comprobar
    si el texto contiene la letra 'a'. el segundo
    Booleano debe comprobar si el texto contiene la letra.
    'z'. Puede utilizar el método 'contiene' para comprobar si un
    La cadena contiene un carácter específico. Ver la documentación:
    https://doc.rust-lang.org/std/primitive.str.html#method.contains

    Ejemplos:
    println!("{:?}", alfabetos("osos hormigueros")); -> (verdadero, falso)
    println!("{:?}", alfabetos("zoología")); -> (falso, verdadero)
    println!("{:?}", alfabetos("cebra")); -> (verdadero, cierto)
    */
    aplicar_trabajo(8, "Ingeniero de Sistemas");

    println!("El número 8 es par? {}", es_par(8));
    println!("El número 9 es par? {}", es_par(9));

    dbg!(alfabeto("osos hormigueros"));
    dbg!(alfabeto("zoología"));
    dbg!(alfabeto("cebra"));

    
}

fn aplicar_trabajo(numero: i32, titulo: &str) {
    println!("Estoy postulando a {numero} {titulo} trabajos")
} 

fn es_par(numero: i32) -> bool {
    numero % 2 == 0
}

fn alfabeto(texto: &str) -> (bool, bool) {
    let contiene_a = texto.contains('a');
    let contiene_z = texto.contains('z');

    (contiene_a, contiene_z)
}