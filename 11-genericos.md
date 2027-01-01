# Genéricos en Rust

Los genéricos son una forma de escribir código que puede trabajar con diferentes tipos de datos sin tener que repetir el mismo código para cada tipo.

También un ***genérico es a un tipo*** lo que un ***parámetro es a un argumento***. Es un sustituto para un valor futuro.

## 1. Definición de Funciones Genéricas

Las funciones genéricas se definen utilizando corchetes angulares `<>` para especificar los parámetros de tipo. Por ejemplo, la función `identidad` que se muestra a continuación es genérica y puede trabajar con cualquier tipo de dato:

```rust
fn identidad<T>(valor: T) -> T {
    valor
}
``` 

## 2. Operador Turbofish

El operador turbofish `::<>` se utiliza para especificar explícitamente el tipo de dato que se desea utilizar con una función genérica. Por ejemplo:

```rust
let resultado = identidad::<i32>(5);
```

## 3. Multiple Genéricos

Las funciones genéricas pueden tener múltiples parámetros de tipo. Por ejemplo:

```rust
fn combinar<T, U>(valor1: T, valor2: U) -> (T, U) {
    (valor1, valor2)
}   
```

## 4. Structs Genéricos

Los structs también pueden ser genéricos. Por ejemplo:

```rust
struct Punto<T> {
    x: T,
    y: T,
}
```

## 5. Enums Genéricos

Los enums también pueden ser genéricos. Por ejemplo:

```rust
enum Resultado<T, E> {
    Ok(T),
    Err(E),
}
```

## 6. Tips

- Monomorfización: Rust genera una versión específica de la función genérica para cada tipo de dato que se utiliza, lo que puede aumentar el tamaño del binario si se usan muchos tipos diferentes.