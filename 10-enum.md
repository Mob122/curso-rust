# Enum en Rust

Los enums (o enumeraciones) en Rust son un tipo de dato que permite definir un conjunto de valores posibles. Son útiles para representar datos que pueden tener uno de varios estados conocidos.

## 1. Definición de un Enum

Para definir un enum en Rust, se utiliza la palabra clave `enum` seguida del nombre del enum y una lista de variantes separadas por comas. Por ejemplo:

```rust
#[derive(Debug)]
enum CartaPalo {
    Corazon,
    Diamante,
    Trebol,
    Espada,
}
```

## 2. Uso de un Enum

Una vez definido un enum, se pueden crear variables de ese tipo y asignarles una de sus variantes. Por ejemplo:

```rust
fn main() {
    let primera_carta = CartaPalo::Corazon;
    let segunda_carta = CartaPalo::Diamante;
}
```

## 3. Enum con Variantes

Los enums en Rust pueden tener variantes que contienen datos asociados. Esto permite que cada variante pueda almacenar información adicional.

### *3.1. Enum con Variantes con Valores Asociados (Tuplas)*

```rust
enum Carta {
    Numero(u8),
    Figura(String),
}

fn main() {
    let carta_numero = Carta::Numero(7);
    let carta_figura = Carta::Figura(String::from("Rey"));
}
```

### *3.2. Enum con Variantes con Estructuras*

```rust

enum Carta {
    Numero(u8),
    Figura { nombre: String, palo: CartaPalo },
}

fn main() {
    let carta_numero = Carta::Numero(7);
    let carta_figura = Carta::Figura { nombre: String::from("Rey"), palo: CartaPalo::Corazon };
}
```

## 4. `if let`, `let else`, y `match`

### *4.1. Uso de `if let`*

El `if let` permite hacer un patrón de coincidencia más conciso cuando solo nos interesa una variante específica del enum.

```rust
fn main() {
    let carta = Carta::Numero(7);

    if let Carta::Numero(valor) = carta {
        println!("La carta es un número: {}", valor);
    }
}
```

### *4.2. Uso de `let else`*

El `let else` permite manejar el caso en que la coincidencia no se cumple, proporcionando una forma de manejar errores o casos no deseados.

```rust
fn main() {
    let carta = Carta::Figura { nombre: String::from("Rey"), palo: CartaPalo::Corazon };

    let Carta::Figura { nombre, palo } = carta else {
        println!("La carta no es una figura.");
        return;
    };
    println!("La carta es una figura: {} de {:?}", nombre, palo);
}
```

### *4.3. Uso de `match`*

El `match` permite manejar todas las variantes de un enum de manera exhaustiva.

```rust
fn main() {
    let carta = Carta::Figura { nombre: String::from("Rey"), palo: CartaPalo::Corazon };

    match carta {
        Carta::Numero(valor) => println!("La carta es un número: {}", valor),
        Carta::Figura { nombre, palo } => println!("La carta es una figura: {} de {:?}", nombre, palo),
    }
}
```

## 5. Tips 

- Se pueden almacenar enums dentro de enums, enums dentro de structs, y structs dentro de enums.