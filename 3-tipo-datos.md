# Tipo de Datos en Rust

## 1. Tipos de Datos

- `i8` : Entero con signo de 8 bits, que puede almacenar valores desde -128 hasta 127.
- `u8` : Entero sin signo de 8 bits, que puede almacenar valores desde 0 hasta 255.

- `i16` : Entero con signo de 16 bits, que puede almacenar valores desde -32,768 hasta 32,767.
- `u16` : Entero sin signo de 16 bits, que puede almacenar valores desde 0 hasta 65,535.

- `i32` : Entero con signo de 32 bits, que puede almacenar valores desde -2,147,483,648 hasta 2,147,483,647.
- `u32` : Entero sin signo de 32 bits, que puede almacenar valores desde 0 hasta 4,294,967,295.

- `isize` : Entero con signo cuyo tamaño depende de la arquitectura del sistema (32 bits o 64 bits).
- `usize` : Entero sin signo cuyo tamaño depende de la arquitectura del sistema (32 bits o 64 bits).

- `f32` : Número de punto flotante de 32 bits, que puede almacenar valores decimales con precisión simple.
- `f64` : Número de punto flotante de 64 bits, que puede almacenar valores decimales con precisión doble (este es el tipo de dato por defecto para números decimales en Rust).

- `bool` : Tipo de dato booleano que puede almacenar los valores `true` o `false`.

- `char` : Tipo de dato que representa un solo carácter Unicode, como 'a', '1', o '😊'.

- `array` : Tipo de dato que representa una colección de elementos del mismo tipo, con un tamaño fijo definido en tiempo de compilación.

- `tuple` : Tipo de dato que representa una colección de elementos de diferentes tipos, con un tamaño fijo definido en tiempo de compilación.

- `range` : Tipo de dato que representa un rango de valores, como `1..5` (que incluye los números 1, 2, 3 y 4).

## 2. Formas de Declarar Variables con Tipos de Datos

- Primera forma: `let variable = valor;` (Rust infiere el tipo de dato automáticamente).

- Segunda forma: `let variable: tipo_de_dato = valor;`

- Tercera forma: `let variable = valor(tipo_de_dato);` (Se especifica el tipo de dato al final del valor).

## 3. Métodos

Un método es una función asociada a un tipo de dato específico. Se invoca utilizando la sintaxis `variable.metodo()`. Algunos métodos comunes para tipos de datos numéricos incluyen:

- `abs()`: Devuelve el valor absoluto de un número.
- `pow(exponente)`: Eleva un número a la potencia especificada.
- `sqrt()`: Calcula la raíz cuadrada de un número.
- `trim()`: Elimina los espacios en blanco al inicio y al final de una cadena de texto.
- `floor()`: Redondea un número hacia abajo al entero más cercano.
- `ceil()`: Redondea un número hacia arriba al entero más cercano.
- `round()`: Redondea un número al entero más cercano (hacia arriba si el decimal es 0.5 o mayor, hacia abajo si es menor a 0.5).
- `is_positive()`: Devuelve `true` si el número es positivo, de lo contrario devuelve `false`.
- `is_negative()`: Devuelve `true` si el número es negativo, de lo contrario devuelve `false`.

- `is_alphabetic()`: Devuelve `true` si el carácter es una letra del alfabeto, de lo contrario devuelve `false`.
- `is_uppercase()`: Devuelve `true` si el carácter es una letra mayúscula, de lo contrario devuelve `false`.
- `is_lowercase()`: Devuelve `true` si el carácter es una letra minúscula, de lo contrario devuelve `false`.

- `len()`: Devuelve la longitud de una cadena de texto (número de caracteres) o la cantidad de elementos en un arreglo.

## 4. Casting con `as`

El casting permite convertir un valor de un tipo de dato a otro. En Rust, se utiliza la palabra clave `as` para realizar el casting. Por ejemplo:

```rust
let numero_entero: i32 = 42;
let numero_decimal: i8 = numero_entero as i8; // Convertir i32 a i8.
```

## 5. Operadores Aritméticos

Los operadores aritméticos permiten realizar operaciones matemáticas básicas entre valores numéricos. Algunos de los operadores más comunes incluyen:

- `+` : Suma.
- `-` : Resta.
- `*` : Multiplicación.
- `/` : División (nota: la división entre enteros redondea hacia abajo, si se desea obtener un resultado decimal, ambos operandos deben ser de tipo flotante).
- `%` : Módulo (resto de la división).


## 6. Operaciones de Comparación

Los operadores de comparación permiten comparar valores y devuelven un valor booleano (`true` o `false`). Algunos de los operadores de comparación más comunes incluyen:

- `==` : Igual a.
- `!=` : Diferente de.
- `>` : Mayor que.
- `<` : Menor que.
- `>=` : Mayor o igual que.
- `<=` : Menor o igual que.

## 7. Operaciones Lógicas

Los operadores lógicos permiten combinar expresiones booleanas y devolver un valor booleano. Algunos de los operadores lógicos más comunes incluyen:

- `&&` : AND lógico (devuelve `true` si ambas expresiones son verdaderas).
- `||` : OR lógico (devuelve `true` si al menos una de las expresiones es verdadera).

## 9. Arreglos

Un arreglo es una colección de elementos del mismo tipo, almacenados en memoria de forma contigua. En Rust, los arreglos tienen un tamaño fijo que se define en tiempo de compilación.

Para declarar un arreglo, se utiliza la siguiente sintaxis:

```rust
let arreglo: [tipo_de_dato; tamaño] = [valor1, valor2, valor3, ...];
```

## 10. Tuplas

Una tupla es una colección de elementos de diferentes tipos, almacenados en memoria de forma contigua. A diferencia de los arreglos, las tuplas pueden contener elementos de distintos tipos y su tamaño también se define en tiempo de compilación.

Para declarar una tupla, se utiliza la siguiente sintaxis:

```rust
let tupla: (tipo1, tipo2, tipo3, ...) = (valor1, valor2, valor3, ...);
```

Para acceder a los elementos de una tupla, se puede utilizar la desestructuración o el acceso por índice. Por ejemplo:

```rust
let tupla = (1, "Hola", 3.14);

// Desestructuración.
let (numero, saludo, pi) = tupla;

// Acceso por índice.
let numero = tupla.0; // Accede al primer elemento (1)
let saludo = tupla.1; // Accede al segundo elemento ("Hola")
let pi = tupla.2; // Accede al tercer elemento (3.14)
```

## 11. Rango

Un rango es un tipo de dato que representa un conjunto de valores consecutivos. En Rust, los rangos se pueden crear utilizando la sintaxis `inicio..fin` o `inicio..=fin`, donde `inicio` es el valor inicial y `fin` es el valor final del rango. La diferencia entre `..` y `..=` es que el primero excluye el valor final, mientras que el segundo lo incluye.

## 12. Trait (En español, "Rasgos")

Un trait es una colección de métodos que definen un comportamiento común para diferentes tipos de datos. Los traits permiten la programación orientada a interfaces y facilitan la reutilización de código.

### *10.1. Display Trait*

El trait `Display` permite formatear un tipo de dato para su presentación en la consola. Para implementar el trait `Display`, se debe definir el método `fmt` que especifica cómo se debe formatear el tipo de dato.

### *10.2. Debug Trait*

El trait `Debug` permite imprimir un tipo de dato en la consola para fines de depuración. Para implementar el trait `Debug`.

- Para imprimir un tipo de dato que implementa el trait `Debug`, se puede utilizar la macro `println!` con el especificador de formato `{:?}`. por ejemplo:

    ```rust
    let arreglo = [1, 2, 3, 4, 5];
    println!("Arreglo: {:?}", arreglo); // Imprime: Arreglo: [1, 2, 3, 4, 5]
    ```

- Se puede usar `dbg!` para imprimir el valor de una variable en la consola, lo que es útil para depuración. Por ejemplo:

    ```rust
    let numero = 42;
    dbg!(numero); // Imprime: [src/main.rs:10] numero = 42
    ```

## 13. Tips

- Se pueden agregar `_` al final de los números para mejorar la legibilidad, por ejemplo: `let numero = 1_000_000;` es lo mismo que `let numero = 1000000;`.

- Especificador de formato: Se puede usar `{:?}` para imprimir variables en la consola, lo que es útil para depuración.

- Se puede usar la asignación operador `+=`, `-=`, `*=`, `/=`, y `%=` para modificar el valor de una variable en función de su valor actual. Por ejemplo:

    ```rust
    let mut numero = 10;
    numero += 5; // Ahora numero es 15.
    ```

- Se puede usar el operador `!` para negar un valor booleano. Por ejemplo, si `es_joven` es `true`, entonces `!es_joven` será `false`.

- Se puede declarar una arreglo de tamaño 0, por ejemplo: `let arreglo_vacio: [i32; 0] = [];`.