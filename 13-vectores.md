# Vectores en Rust

Un vector es una colección de elementos del mismo tipo que se almacenan en una ubicación contigua de memoria. En Rust, los vectores son proporcionados por la biblioteca estándar y se representan mediante el tipo `Vec<T>`, donde `T` es el tipo de los elementos que contiene el vector.

La diferencia principal entre un vector y un array es que los vectores pueden cambiar de tamaño dinámicamente, mientras que los arrays tienen un tamaño fijo determinado en tiempo de compilación.

## 1. Definición de Vectores

Los vectores se pueden definir de varias maneras en Rust. La forma más común es utilizando la macro `vec!`:

```rust
let mut numeros = vec![1, 2, 3, 4, 5];
```

o también se puede crear un vector vacío y luego agregar elementos:

```rust
let mut numeros: Vec<i32> = Vec::new();
numeros.push(1);
numeros.push(2);
```

## 2. Métodos Comunes de Vectores

Rust proporciona varios métodos útiles para trabajar con vectores. Algunos de los más comunes incluyen:

- `push(elemento)`: Agrega un elemento al final del vector.
- `insert(indice, elemento)`: Inserta un elemento en una posición específica del vector.
- `pop()`: Elimina y devuelve el último elemento del vector.
- `remove(indice)`: Elimina y devuelve el elemento en la posición especificada.
- `len()`: Devuelve el número de elementos en el vector.

- `get(indice)`: Devuelve un enum `Option` que contiene una referencia al elemento en la posición especificada, o `None` si el índice está fuera de rango.

## 3. Sobreescritura de Elementos

Para sobrescribir un elemento en un vector, se puede utilizar la sintaxis de índice con una asignación. Por ejemplo:

```rust
let mut numeros = vec![1, 2, 3, 4, 5];
numeros[2] = 10; // Sobrescribe el tercer elemento (índice 2) con el valor 10.
```