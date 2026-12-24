# Rebanadas en Rust

Una rebanada (slice) es una referencia a una secuencia contigua de elementos en una colección, como un arreglo o un vector. Las rebanadas permiten acceder a una parte de la colección sin necesidad de copiar los datos.

## 1. Crear una Rebanada

Para crear una rebanada, simplemente se toma una referencia a una parte de una colección. Por ejemplo, si tenemos un vector y queremos crear una rebanada que contenga los elementos del índice 1 al 3 (exclusivo), podemos hacer lo siguiente:

```rust
fn main() {
    let nombre_completo = String::from("Martin Abel Reyes Rojas");
    let referencia_string = &nombre_completo[0..6]; // Rebanada de los primeros 6 caracteres (OJO: Se basa en bytes, no en caracteres).
    println!("Referencia a la cadena: {}", referencia_string);
}
```

## 2. Longitud de una Rebanada

La longitd de una rebanada de cadena se refiere a un recuento de sus bytes, no de sus caracteres. Esto es importante tenerlo en cuenta, ya que algunos caracteres pueden ocupar más de un byte.

```rust
fn main() {
    let nombre_completo = String::from("Martin Abel Reyes Rojas");
    let referencia_string = &nombre_completo[0..6]; // Rebanada de los primeros 6 bytes.
    println!("Longitud de la rebanada: {}", referencia_string.len()); // Imprime la longitud en bytes.
}
```

Algunos atajos útiles para crear rebanadas son:

- `&nombre_completo[..]`: Crea una rebanada que contiene toda la cadena.

- `&nombre_completo[1..]`: Crea una rebanada que contiene todos los elementos desde el índice 1 hasta el final.

- `&nombre_completo[..3]`: Crea una rebanada que contiene los primeros 3 elementos.

## 3. Tips

- Colocar &str en un parametro de función permite recibir tanto cadenas literales como rebanadas de cadenas, lo cual garantiza flexibilidad en el manejo de cadenas, como se muestra en el siguiente ejemplo:

    ```rust
    fn imprimir_cadena(cadena: &str) {
        println!("{}", cadena);
    }

    fn main() {
        let nombre_completo = String::from("Martin Abel Reyes Rojas");
        let referencia_string = &nombre_completo[0..6]; // Rebanada de los primeros 6 bytes.
        
        imprimir_cadena(referencia_string); // Se puede pasar la rebanada directamente.
        imprimir_cadena("Hola, mundo!"); // También se puede pasar una cadena literal.
    }
    ``` 

- Rust no permite rebanadas mutables de cadenas literales, ya que estas son inmutables. Sin embargo, se pueden crear rebanadas mutables de vectores o arreglos mutables.