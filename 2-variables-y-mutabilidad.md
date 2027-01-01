# Variables y Mutabilidad en Rust

## 1. Variables

Una variable es un nombre asignado a un valor que puede cambiar durante la ejecución de un programa. En Rust, las variables son inmutables por defecto, lo que significa que una vez que se les asigna un valor, no se puede cambiar.

***Consideraciones importantes sobre las variables en Rust:***

- `let` es la palabra clave utilizada para declarar una variable.
    - `mut` se utiliza para declarar una variable mutable, lo que permite cambiar su valor después de la asignación inicial.

- `{variable}` se utiliza para interpolar variables dentro de cadenas de texto.

### *1.1. Variable Shadowing*

- la `variable shadowing` en español significa `sombra de variable`, permite declarar una nueva variable con el mismo nombre que una variable existente, ocultando la variable original.

### *1.2. Variable Constante*

- `const` se utiliza para declarar una variable constante, cuyo valor no puede cambiar durante la ejecución del programa y debe ser conocido en tiempo de compilación.

## 2. Alias del Tipo de Variable

- `type` se utiliza para crear un alias de tipo, lo que permite dar un nombre más significativo a un tipo de dato existente.

## 3. Directiva de Compilación

- Anotación que añadimos al código para que el compilador realice ciertas acciones específicas durante la compilación.

- Se coloca `#!` para aplicarse a todo el archivo, o `#` si solo se aplica a la línea siguiente.

- `#[allow(unused_variables)]` se utiliza para permitir variables no utilizadas sin generar advertencias del compilador.

- `#[warn(unused_variables)]` se utiliza para generar advertencias del compilador cuando hay variables no utilizadas.
