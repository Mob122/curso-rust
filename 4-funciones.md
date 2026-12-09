# Funciones en Rust

## 1. Funciones

Las funciones son bloques de código que realizan una tarea específica y pueden ser reutilizadas en diferentes partes de un programa. 

***Consideraciones importantes sobre las variables en Rust:***

- `fn` es la palabra clave utilizada para declarar una función.

- Las funciones pueden recibir parámetros de entrada y devolver un valor de salida.

## 2. Parametros y Argumentos

Un parámetro es una variable que se define en la declaración de la función y se utiliza para recibir valores cuando la función es llamada. Un argumento es el valor que se pasa a la función cuando se llama.

A continuación, se muestra un ejemplo de una función que recibe un parámetro y devuelve un valor:

```rust
// Esta función recibe dos parámetros de tipo i32 y devuelve su suma.
fn sumar(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    // Llamamos a la función sumar con los argumentos 5 y 3.
    let resultado = sumar(5, 3);
    println!("El resultado de la suma es: {}", resultado);
}
```

## 3. Tipos de Return

### *3.1. Return implícito*

El return implícito es cuando una función devuelve un valor sin utilizar la palabra clave `return`. En Rust, el último valor evaluado en una función se devuelve automáticamente.

```rust
fn multiplicar(a: i32, b: i32) -> i32 {
    a * b // Este valor se devuelve implícitamente
}
```

### *3.2. Return explícito*

El return explícito es cuando una función devuelve un valor utilizando la palabra clave `return`. Esto puede ser útil para salir de una función antes de que se complete su ejecución.

```rust
fn dividir(a: i32, b: i32) -> i32 {
    if b == 0 {
        return 0; // Retorno explícito en caso de división por cero.
    }
    return a / b; // Retorno explícito si no hay división por cero.
}
```

##  5. Tips

- `unit` es un tipo especial en Rust que representa la ausencia de un valor. Se utiliza como el tipo de retorno de funciones que no devuelven ningún valor. Se denota con `()` y se puede utilizar para indicar que una función no tiene un valor de retorno significativo.

- El producto de un bloque `{}` puede ser asignado a una variable, y el valor de la última expresión dentro del bloque se convierte en el valor de retorno del bloque.