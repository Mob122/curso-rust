# Enumeraciones Option y Result en Rust

En Rust, las enumeraciones `Option` y `Result` son tipos de datos que se utilizan para manejar valores que pueden estar presentes o ausentes, así como para manejar errores de manera segura.

## 1. Enumeración `Option`

La enumeración `Option` se utiliza para representar un valor que puede estar presente (`Some`) o ausente (`None`). Esto es útil para manejar situaciones donde un valor puede no estar disponible, evitando el uso de punteros nulos.

```rust
enum Option<T> {
    Some(T),
    None,
}
```

### *1.1. Uso*

Para utilizar `Option`, puedes crear una variable que contenga un valor o `None`. Por ejemplo:

```rust
let valor_presente: Option<i32> = Some(10);
let valor_ausente: Option<i32> = None;
```

### *1.2. Variantes*

#### 1.2.1. `Option::None`

La variante `None` se utiliza para indicar que no hay un valor presente. 

#### 1.2.2. `Option::Some(T)`

La variante `Some(T)` se utiliza para indicar que hay un valor presente de tipo `T`.

### *1.3. Métodos Útiles*

#### 1.3.1. `unwrap()`

El método `unwrap()` se utiliza para obtener el valor contenido en un `Option`. Si el valor es `None`, el programa entrará en pánico y se detendrá. Por ejemplo:

```rust
let valor: Option<i32> = Some(10);
let numero = valor.unwrap(); // Devuelve 10.
```

#### 1.3.2. `expect()`

El método `expect()` es similar a `unwrap()`, pero permite proporcionar un mensaje de error personalizado en caso de que el valor sea `None`. Por ejemplo:

```rust
let valor: Option<i32> = None;
let numero = valor.expect("Se esperaba un valor, pero se encontró None."); // Entrará en pánico con el mensaje proporcionado.
```

#### 1.3.3. `unwrap_or()`

El método `unwrap_or()` permite proporcionar un valor predeterminado en caso de que el `Option` sea `None`. Por ejemplo:

```rust
let valor: Option<i32> = None;
let numero = valor.unwrap_or(0); // Devuelve 0 si el valor es None.
```

## 2. Enumeración `Result`

La enumeración `Result` se utiliza para representar el resultado de una operación que puede tener éxito (`Ok`) o fallar (`Err`). Esto es útil para manejar errores de manera explícita y segura.

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

### *2.1. Uso*

Para utilizar `Result`, puedes crear una variable que contenga un valor exitoso o un error. Por ejemplo:

```rust
fn dividir(dividendo: i32, divisor: i32) -> Result<i32, String> {
    if divisor == 0 {
        Err(String::from("Error: División por cero"))
    } else {
        Ok(dividendo / divisor)
    }
}
let resultado_exitoso = dividir(10, 2);
let resultado_error = dividir(10, 0);
```

### *2.2. Variantes*

#### 2.2.1. `Result::Ok(T)`

La variante `Ok(T)` se utiliza para indicar que la operación fue exitosa y contiene un valor de tipo `T`.

#### 2.2.2. `Result::Err(E)`

La variante `Err(E)` se utiliza para indicar que la operación falló y contiene un error de tipo `E`.

### *2.3. Métodos Útiles*

#### 2.3.1. `unwrap()`

El método `unwrap()` se utiliza para obtener el valor contenido en un `Result`. Si el valor es `Err`, el programa entrará en pánico y se detendrá. Por ejemplo:

```rust
let resultado: Result<i32, String> = Ok(10);
let numero = resultado.unwrap(); // Devuelve 10.
```

#### 2.3.2. `expect()`

El método `expect()` es similar a `unwrap()`, pero permite proporcionar un mensaje de error personalizado en caso de que el valor sea `Err`. Por ejemplo:

```rust
let resultado: Result<i32, String> = Err(String::from("Error: División por cero"));
let numero = resultado.expect("Se esperaba un valor, pero se encontró Err."); // Entrará en pánico con el mensaje proporcionado.
```

#### 2.3.3. `unwrap_or()`

El método `unwrap_or()` permite proporcionar un valor predeterminado en caso de que el `Result` sea `Err`. Por ejemplo:

```rust
let resultado: Result<i32, String> = Err(String::from("Error: División por cero"));
let numero = resultado.unwrap_or(0); // Devuelve 0 si el resultado es Err.
```

#### 2.3.4. `is_ok()` y `is_err()`

Los métodos `is_ok()` y `is_err()` se utilizan para verificar si un `Result` es exitoso (`Ok`) o fallido (`Err`). Por ejemplo:

```rust
let resultado: Result<i32, String> = Ok(10);

if resultado.is_ok() {
    println!("La operación fue exitosa.");
} else {
    println!("La operación falló.");
}

let resultado_error: Result<i32, String> = Err(String::from("Error: División por cero"));
if resultado_error.is_err() {
    println!("La operación falló.");
}
```

## 3. Tips

- El uso de `match` es una forma segura de manejar los valores de `Option` y `Result`, permitiéndote manejar cada caso explícitamente.

- Los `preludios` en Rust son un conjunto de tipos y funciones que se importan automáticamente en cada módulo. Esto incluye `Option` y `Result`, lo que significa que no necesitas importarlos explícitamente para usarlos.

- `&'static` es un tiempo de vida que indica que la referencia es válida durante toda la duración del programa. Esto es útil para valores que no cambian y se almacenan en el binario del programa.