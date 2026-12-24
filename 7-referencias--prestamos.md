# References y Borrowing en Rust (En español, Referencias y Préstamos)

Las referencias y el préstamo son conceptos fundamentales en Rust que permiten acceder a los datos sin transferir la propiedad. Cuando se presta una variable, se crea una referencia a ella, lo que permite que otras partes del código accedan a los datos sin tomar posesión de ellos.

## 1. Parametros de Referencia Inmutable y Mutable

En Rust, puedes pasar referencias a funciones para evitar la transferencia de propiedad. Hay dos tipos de referencias: inmutables y mutables.

- Las referencias inmutables (`&T`) permiten leer los datos sin modificarlos.

- Las referencias mutables (`&mut T`) permiten modificar los datos a los que se hace referencia.

## 2. Propietarios con Referencia Inmutable y Mutable

En Rust, puedes tener múltiples referencias inmutables a un valor al mismo tiempo, pero solo puedes tener una referencia mutable a la vez. Esto garantiza que no haya conflictos de acceso a los datos.

```rust
fn main() {
    let mut x = 5;
    let y = &x; // Referencia inmutable.
    let z = &x; // Otra referencia inmutable.
    println!("y: {}, z: {}", y, z); // Esto es válido.
}
```

```rust
fn main() {
    let mut x = 5;
    let y = &mut x; // Referencia mutable.
    *y += 1; // Modificando el valor a través de la referencia mutable.
    println!("x: {}", x); // Esto es válido.
}
```

## 3. Referencias Colgantes (Dangling References)

Una referencia colgante es una referencia que apunta a una dirección de memoria que ya no es válida. En Rust, el compilador garantiza que no se puedan crear referencias colgantes, lo que evita muchos errores de seguridad.

## 4. Propietarios con Arreglos y Tuplas

Los propietarios de los arreglos y tuplas en Rust también pueden tener referencias inmutables y mutables. Esto permite acceder a los elementos de un arreglo o tupla sin transferir la propiedad de los datos.

Aquí hay un ejemplo de cómo usar referencias con arreglos y tuplas:

```rust
fn main() {
    let arr = [String::from("Hola"), String::from("Mundo"), String::from("Rust")];
    let first = &arr[0]; // Referencia inmutable al primer elemento del arreglo.   
    println!("First element: {}", first);
}
```

## 5. Tips

- Una referencia mutable no implementa el trait `Copy`, lo que significa que no se puede copiar. Esto evita que se creen múltiples referencias mutables al mismo tiempo.

