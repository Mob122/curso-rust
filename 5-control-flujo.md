# Control de Flujo en Rust

El control de flujo es un concepto fundamental en la programación que permite dirigir la ejecución de un programa según ciertas condiciones o repeticiones. En este capítulo, exploraremos las estructuras de control de flujo más comunes, incluyendo condicionales y bucles.

## 1. `if` y `else`

if` y `else` son estructuras de control que permiten ejecutar bloques de código basados en condiciones booleanas.

```rust
fn main() {
    let numero = 10;

    if numero > 5 {
        println!("El número es mayor que 5");
    } else {
        println!("El número es 5 o menor");
    }
}
```

## 2. `match`

`match` es una poderosa estructura de control que permite comparar un valor con múltiples patrones y ejecutar el bloque de código correspondiente.

```rust
fn main() {
    let numero = 2;

    match numero {
        1 => println!("Uno"),
        2 => println!("Dos"),
        3 => println!("Tres"),
        _ => println!("Otro número"),
    }
}
```

## 3. `iterate`

`iterate` es un concepto que se refiere a la repetición de un bloque de código varias veces. En Rust, esto se puede lograr utilizando bucles como `loop`, `while` y `for`.

### *3.1. `loop`*

`loop` es un bucle infinito que se ejecuta hasta que se encuentra una instrucción de salida, como `break`.

```rust
fn main() {
    let mut contador = 0;

    loop {
        contador += 1;
        println!("Contador: {}", contador);

        if contador >= 5 {
            break; // Salir del bucle cuando el contador sea mayor o igual a 5.
        }
    }
}
```

También se puede usar la palabra reservada `continue` para saltar a la siguiente iteración del bucle.

```rust
fn main() {
    let mut contador = 0;

    loop {
        contador += 1;

        if contador % 2 == 0 {
            continue; // Saltar a la siguiente iteración si el contador es par.
        }

        println!("Contador impar: {}", contador);

        if contador >= 5 {
            break; // Salir del bucle cuando el contador sea mayor o igual a 5.
        }
    }
}
```

### *3.2. `while`*

`while` es un bucle que se ejecuta mientras una condición sea verdadera.

```rust
fn main() {
    let mut contador = 0;

    while contador < 5 {
        println!("Contador: {}", contador);
        contador += 1;
    }
```

## 4. Recursión

La recursión es una técnica en la que una función se llama a sí misma para resolver un problema. En Rust, se puede utilizar la recursión para implementar algoritmos de manera elegante.

```rust
fn main() {
    cuenta_atras(5);
}

fn cuenta_atras(segundos: i32) {
    if segundos == 0 {
        println!("¡Tiempo terminado!");
    } else {
        println!("Cuenta atrás iniciada desde {} segundos", segundos);
        cuenta_atras(segundos - 1);
    }
}
```

## 4. Debugging

Debugging (en español depuración) es el proceso de identificar y corregir errores en un programa. Rust proporciona herramientas integradas para facilitar la depuración, como el uso de `println!` para imprimir valores y el uso de `dbg!` para inspeccionar variables.

```rust
fn main() {
    let numero = 10;
    dbg!(numero); // Imprime el valor de la variable numero para depuración.
}
```

## 6. Tips

- `if` solo acepta expresiones booleanas. Asegúrate de que la condición evaluada sea verdadera o falsa.

- Puedes anidar múltiples `if` y `else` para manejar varias condiciones.

    ```rust
    fn main() {
        let numero = 10;

        if numero > 10 {
            println!("El número es mayor que 10");
        } else if numero == 10 {
            println!("El número es igual a 10");
        } else {
            println!("El número es menor que 10");
        }
    }
    ```

- `unreachable!()` es una macro que indica que un bloque de código nunca debería ser alcanzado. Se puede usar en casos donde se espera que todas las condiciones posibles hayan sido manejadas.

    ```rust
    fn main() {
        let numero = 4;

        match numero {
            1 => println!("Uno"),
            2 => println!("Dos"),
            3 => println!("Tres"),
            _ => unreachable!(), // Este caso nunca debería ocurrir.
        }
    }
    ```