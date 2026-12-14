// fn impar_o_par(numero: i32) {
//     let resultado = if numero % 2 == 0 { "par" } else { "impar" };
//     println!("El número es {}", resultado);
// }


fn main() {
    // if true {
    //     println!("Hola mundo");
    // }

    // if false {
    //     println!("Esto no se ejecutará");
    // }

    // let estacion = "primavera";

    // if estacion == "verano" {
    //     println!("Es verano");
    // } else if estacion == "invierno" {
    //     println!("Es invierno");
    // } else if estacion == "primavera" {
    //     println!("Es primavera");
    // } else if estacion == "otoño" {
    //     println!("Es otoño");
    // } else {
    //     println!("No es una estación válida");
    // }

    // impar_o_par(17);
    // impar_o_par(100);

    // let evaluacion = false;

    // match evaluacion {
    //     true => println!("La evaluación es verdadera"),
    //     false => println!("La evaluación es falsa"),
    // };

    // let valor = match evaluacion {
    //     true => 8,
    //     false => 17,
    // };

    // println!("El valor es {}", valor);


    // let estacion = "primavera";

    // match estacion {
    //     "verano" => println!("Es verano"),
    //     "invierno" => println!("Es invierno"),
    //     "primavera" => println!("Es primavera"),
    //     "otoño" => println!("Es otoño"),
    //     _ => println!("No es una estación válida"),
    // }

    // let numero = 8;

    // match numero {
    //      2 | 4 | 6 | 8 | 10 => println!("El número es par"),
    //     1 | 3 | 5 | 7 | 9 => println!("El número es impar"),
    //     _ => println!("El número no está entre 1 y 10"),
    // }


    // match numero {
    //     valor if valor % 2 == 0 => println!("El número {} es par", valor),
    //     valor if valor % 2 != 0 => println!("El número {} es impar", valor),
    //     _ => unreachable!() // unreachable!() se usa para indicar que este caso nunca debería ocurrir.
    // }

    // let mut segundos = 21;

    // loop {
    //     if segundos <= 0 {
    //         println!("¡Tiempo terminado!");
    //         break;
    //     }

    //     if segundos % 2 == 0 {
    //         println!("El número {} es par", segundos);
    //         segundos -= 3;
    //         continue;
    //     }

    //     println!("Segundos restantes: {}", segundos);
    //     segundos -= 1;
    // }

    // while segundos > 0 {
    //     if segundos % 2 == 0 {
    //         println!("El número {} es par", segundos);
    //         segundos -= 3;
    //         continue;
    //     }

    //     println!("Segundos restantes: {}", segundos);
    //     segundos -= 1;
    // } 

    // cuenta_atras(5);

    /*
    Define una función `color_to_number` que acepte un parámetro 'color' (una cadena de texto).
    Utiliza sentencias `if`, `else if` y `else` para devolver un valor numérico correspondiente según las siguientes reglas:
    1. Si el color es "rojo", devuelve 1.
    2. Si el color es "verde", devuelve 2.
    3. Si el color es "azul", devuelve 3.
    4. Si el color es cualquier otra cadena de texto, devuelve 0.

    Refactoriza la función anterior para usar la sentencia `match` en lugar de `if`, `else if` y `else`.

    Define una función `factorial` que calcule el factorial de un número. El factorial es el producto
    de multiplicar un número por cada incremento
    de número anterior, comenzando desde 1.

    Ejemplos:
    El factorial de 5 es 5 * 4 * 3 * 2 * 1 = 120
    La función factorial(5) debería devolver 120.

    El factorial de 4 es 4 * 3 * 2 * 1 = 24
    La función factorial(4) debería devolver 24.

    Implementa dos soluciones/funciones para el problema.

    La primera solución no debe usar recursión.

    La segunda solución sí debe usar recursión.
    */

    println!("El número correspondiente al color rojo es: {}", color_a_numero("rojo"));
    println!("El número correspondiente al color rojo refactorizado es: {}", color_a_numero_refactorizado("rojo"));

    let mut factorial = 6;
    let mut total = 1;

    while factorial > 0 {
        total = total * factorial;
        factorial -= 1;
    }

    println!("El factorial sin recursividad es {}", total);
    println!("El factorial con recursividad es {}", calcular_factorial(6));
}

fn color_a_numero(color: &str) -> i32 {
    if color == "rojo" { 1 } else if color == "verde" { 2 } else if color == "azul" { 3 } else { 0 }
}

fn color_a_numero_refactorizado(color: &str) -> i32 {
    match color {
        "rojo" => 1,
        "verde" => 2,
        "azul" => 3,
        _ => 0
    }
}

fn calcular_factorial(factorial: i32) -> i32 {
    if factorial == 1 || factorial == 0 {
        1
    } else {
        factorial * calcular_factorial(factorial-1)
    }
}



// fn cuenta_atras(segundos: i32) {
//     if segundos == 0 {
//         println!("¡Tiempo terminado!");        
//     } else {
//         println!("Cuenta atrás iniciada desde {} segundos", segundos);
    
//         cuenta_atras(segundos-1);
//     }

// }