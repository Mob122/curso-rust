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
