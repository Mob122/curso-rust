# Estructuras en Rust

Una estructura (struct) en Rust es un tipo de dato compuesto que permite agrupar múltiples valores bajo un mismo nombre. Cada valor dentro de una estructura se llama campo y puede tener un tipo diferente. Las estructuras son útiles para representar entidades más complejas y organizar datos relacionados.

## 1. Tipos de Estructuras

### *1.1 Estructuras con Campos Nombrados*

Estas estructuras permiten definir campos con nombres específicos, lo que facilita el acceso a los valores.

```rust
struct Cafe {
    nombre: String,
    precio: f32,
    disponible: bool,
}
```

### *1.2 Estructuras con Campos Posicionales*

Estas estructuras permiten definir campos sin nombres, accediendo a ellos mediante índices.

```rust
struct CafePosicional(String, f32, bool);
```

### *1.3. Estructuras Unitarias*

Estas estructuras no tienen campos, simplemente son una forma de crear un tipo de dato nuevo.

```rust
struct CafeUnitario;
```

## 2. Creación de Instancias

Para crear una instancia de una estructura, se utiliza la sintaxis de inicialización con llaves `{}` para estructuras con campos nombrados y paréntesis `()` para estructuras con campos posicionales.

### *2.1 Instanciando Estructuras con Campos Nombrados*

```rust
let cafe1 = Cafe {
    nombre: String::from("Espresso"),
    precio: 2.5,
    disponible: true,
};
```

### *2.2 Instanciando Estructuras con Campos Posicionales*

```rust
let cafe2 = CafePosicional(String::from("Latte"), 3.0, true);
``` 

### *2.3 Instanciando Estructuras Unitarias*

```rust
let cafe3 = CafeUnitario;
```

## 3. Acceso a Campos

Para acceder a los campos de una estructura, se utiliza la sintaxis de punto `.`.

```rust
println!("Nombre: {}", cafe1.nombre);
println!("Precio: {}", cafe1.precio);

if cafe1.disponible {
    println!("El café está disponible.");
} else {
    println!("El café no está disponible.");
}
```

## 4. Mutabilidad

Para poder modificar los campos de una estructura, se debe declarar la variable como mutable utilizando la palabra clave `mut`.

```rust
let mut cafe2 = Cafe {
    nombre: String::from("Latte"),
    precio: 3.0,
    disponible: true,
};

cafe2.precio = 3.5; // Modificando el precio.
cafe2.disponible = false; // Modificando la disponibilidad.
```

## 5. Sintaxis de Actualización de Campos

Rust permite crear una nueva instancia de una estructura basada en otra existente, copiando algunos campos y modificando otros.

```rust
let cafe3 = Cafe {
    nombre: String::from("Cappuccino"),
    ..cafe1 // Copiando los campos restantes de cafe1.
};
```

## 6. Directiva de Compilación

- Anotación que añadimos al código para que el compilador realice ciertas acciones específicas durante la compilación.

- Se coloca `#!` para aplicarse a todo el archivo, o `#` si solo se aplica a la línea siguiente.

- `#[derive(Debug)]` se utiliza para implementar automáticamente el trait `Debug` para la estructura, lo que permite imprimir la estructura usando `{:?}`.

## 7. Definir Estructura con Métodos

Los métodos son funciones que están definidas dentro del bloque `impl` de una estructura. Estos métodos pueden acceder a los campos de la estructura y realizar operaciones sobre ellos.

### *7.1. Parametro Inmutable `self`*

Un parametro inmutable `self` toma la propiedad de la estructura y permite que el método acceda a los campos de la estructura sin permitir modificaciones.

```rust
impl Cafe {
    fn mostrar_info(self) {
        println!("Nombre: {}", self.nombre);
    }
}
```

### *7.2. Parametro Mutable `self`*

Un parametro mutable `self` toma la propiedad de la estructura y permite que el método acceda a los campos de la estructura y los modifique.

```rust
impl Cafe {
    fn actualizar_precio(mut self, nuevo_precio: f32) {
        self.precio = nuevo_precio;
    }
}
```

### *7.3. Parametro de Referencia Inmutable `self`*

Un parametro de referencia inmutable `self` no toma la propiedad de la estructura, sino que toma una referencia inmutable de la estructura. Esto permite que el método acceda a los campos de la estructura sin permitir modificaciones y sin mover la propiedad de la estructura.

```rust
impl Cafe {
    fn mostrar_info_referencia(&self) {
        println!("Nombre: {}", self.nombre);
    }
}
```

### *7.4. Parametro de Referencia Mutable `self`*

Un parametro de referencia mutable `self` no toma la propiedad de la estructura, sino que toma una referencia mutable de la estructura. Esto permite que el método acceda a los campos de la estructura y los modifique sin mover la propiedad de la estructura.

```rust
impl Cafe {
    fn actualizar_precio_referencia(&mut self, nuevo_precio: f32) {
        self.precio = nuevo_precio;
    }
}
```

## 8. Funciones Asociadas

Las funciones asociadas son funciones que están definidas dentro del bloque `impl` de una estructura, pero no toman `self` como parámetro. Estas funciones se llaman directamente desde la estructura y no requieren una instancia de la misma.

```rust
impl Cafe {
    fn crear_cafe(nombre: String, precio: f32, disponible: bool) -> Cafe {
        Cafe {
            nombre,
            precio,
            disponible,
        }
    }
}
```

## 9. Patron de Diseño Builder

Un patron de diseño Builder es una forma de construir objetos complejos paso a paso. En Rust, se puede implementar un patrón Builder utilizando métodos encadenados para configurar los campos de una estructura antes de crear la instancia final.

```rust
struct CafeBuilder {
    nombre: String,
    precio: f32,
    disponible: bool,
}

impl CafeBuilder {
    fn new() -> Self {
        CafeBuilder {
            nombre: String::new(),
            precio: 0.0,
            disponible: false,
        }
    }

    fn nombre(&mut self, nombre: String) -> &mut Self {
        self.nombre = nombre;
        self
    }

    fn precio(&mut self, precio: f32) -> &mut Self {
        self.precio = precio;
        self
    }

    fn disponible(&mut self, disponible: bool) -> &mut Self {
        self.disponible = disponible;
        self
    }
}

fn main() {
    let cafe = CafeBuilder::new()
        .nombre(String::from("Mocha"))
        .precio(4.0)
        .disponible(true)
        .build();

    println!("Nombre: {}", cafe.nombre);
    println!("Precio: {}", cafe.precio);
    println!("Disponible: {}", cafe.disponible);
}
```

## 10. Tips

- Los parametros definidos después de `self` en los métodos son tratados como parámetros normales de la función que se le puede asignar un argumento al llamar al método.

- Se puede llamar un método desde otra función dentro del mismo bloque `impl` utilizando `self.metodo()`.

- La diferencia entre una tupla normal y una estructura de tupla es que la estructura de tupla tiene un nombre y puede tener métodos asociados, mientras que una tupla normal no tiene nombre y no puede tener métodos asociados.