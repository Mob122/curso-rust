# Ownership en Rust (En español, propiedad)

Ownership es un conjunto de reglas que el compilador de Rust utiliza para administrar la memoria. Todas las variables en Rust tienen un propietario, y hay reglas estrictas sobre cómo se puede transferir la propiedad de una variable a otra. Esto ayuda a prevenir errores comunes de memoria, como fugas de memoria y referencias colgantes.

## 1. The Stack and the Heap (En español, La pila y el montón)

La pila y el montón son dos áreas de memoria que se utilizan para almacenar datos en un programa. La pila es una estructura de datos que sigue el principio LIFO (Last In, First Out), mientras que el montón es una región de memoria más grande y flexible que permite la asignación dinámica de memoria.

### *1.1 The Stack (En español, La pila)*

La pila es una estructura de datos que almacena variables de tamaño fijo y conocidas en tiempo de compilación. Cuando se declara una variable, se asigna un espacio en la pila para ella. Cuando la variable sale del alcance, su memoria se libera automáticamente.

### *1.2 The Heap (En español, El montón)*

El montón es una región de memoria que permite la asignación dinámica de memoria en tiempo de ejecución. A diferencia de la pila, el tamaño de los datos almacenados en el montón no necesita ser conocido en tiempo de compilación. Sin embargo, la memoria del montón debe ser gestionada manualmente, lo que puede llevar a errores si no se hace correctamente.

### *1.3. References (En español, Referencias)*

Las referencias son punteros que permiten acceder a los datos almacenados en la memoria sin tomar posesión de ellos. En Rust, las referencias pueden ser inmutables o mutables, y el compilador garantiza que no se puedan tener referencias mutables y referencias inmutables al mismo tiempo para el mismo dato.

## 2. Scope (En español, Alcance)

El alcance se refiere al contexto en el que una variable es válida y accesible. En Rust, las variables tienen un alcance determinado por el bloque de código en el que se declaran. Cuando una variable sale del alcance, su memoria se libera automáticamente.

## 3. Trait (En español, "Rasgos")

Un trait es una colección de métodos que definen un comportamiento común para diferentes tipos de datos. Los traits permiten la programación orientada a interfaces y facilitan la reutilización de código.

### *3.1. Copy Trait*

Un trait `Copy` permite que un tipo de dato sea copiado en lugar de movido. Los tipos que implementan el trait `Copy` pueden ser duplicados sin transferir la propiedad, lo que significa que se puede usar la variable original después de la copia.

## 4. Tipo String (En español, Tipo Cadena)

El tipo `String` en Rust es un tipo de dato que representa cadenas de texto dinámicas. A diferencia de los tipos de cadena de texto estáticos, como `&str`, las cadenas `String` pueden crecer y cambiar de tamaño durante la ejecución del programa. Sin embargo, debido a su naturaleza dinámica, las cadenas `String` no implementan el trait `Copy`, lo que significa que cuando se asigna una cadena `String` a otra variable, la propiedad se transfiere y la variable original ya no es válida.

### *4.1. String::new()*

El método `String::new()` se utiliza para crear una nueva instancia de una cadena `String` vacía. Esta cadena puede ser modificada y crecer dinámicamente a medida que se agregan caracteres.

### *4.2. String::from()*

El método `String::from()` se utiliza para crear una nueva instancia de una cadena `String` a partir de una cadena de texto literal. Este método toma un literal de cadena y devuelve una nueva cadena `String` que contiene el mismo contenido.

### *4.3. push_str()*

El método `push_str()` se utiliza para agregar una cadena de texto a una instancia existente de una cadena `String`. Este método toma una referencia a una cadena de texto y la agrega al final de la cadena `String` original, modificando su contenido.

### *4.4. clone()*

El método `clone()` se utiliza para crear una copia profunda de una instancia de una cadena `String`. A diferencia de la asignación simple, que transfiere la propiedad de la cadena original a la nueva variable, el método `clone()` crea una nueva instancia de la cadena con su propio espacio de memoria, lo que permite que ambas variables sean válidas y puedan ser utilizadas independientemente.

### *4.5. clear()*

El método `clear()` se utiliza para eliminar todo el contenido de una instancia de una cadena `String`, dejándola vacía. Este método modifica la cadena original y libera la memoria ocupada por su contenido, pero mantiene la capacidad de la cadena para crecer nuevamente si se agregan nuevos caracteres.

## 5. Moves (En español, Movimientos)

En Rust, cuando se asigna una variable a otra, la propiedad de los datos se transfiere de la variable original a la nueva variable. Este proceso se conoce como "movimiento" (move). Después de un movimiento, la variable original ya no es válida y no se puede utilizar.

El tipo `String` es un ejemplo de un tipo que no implementa el trait `Copy`, lo que significa que cuando se asigna una cadena `String` a otra variable, la propiedad se transfiere y la variable original ya no es válida.

La razón por la que el tipo `String` no implementa el trait `Copy` es que las cadenas `String` son tipos de datos dinámicos que pueden crecer y cambiar de tamaño durante la ejecución del programa. Si se permitiera copiar una cadena `String`, se podrían producir errores de memoria y referencias colgantes, ya que la memoria asignada para la cadena original podría ser liberada mientras la copia aún estaba en uso.

## 6. Drop (En español, Descartar)

La función `drop` se utiliza para liberar la memoria ocupada por una variable cuando ya no es necesaria. En Rust, cuando una variable sale del alcance, su memoria se libera automáticamente mediante el mecanismo de "destrucción" (drop). Esto garantiza que no haya fugas de memoria y que los recursos se liberen de manera eficiente.

## 7. References y Borrowing (En español, Referencias y Préstamos)

Las referencias y el préstamo son conceptos fundamentales en Rust que permiten acceder a los datos sin transferir la propiedad. Cuando se presta una variable, se crea una referencia a ella, lo que permite que otras partes del código accedan a los datos sin tomar posesión de ellos.

Para crear una referencia a una variable, se utiliza el operador `&`. Las referencias pueden ser inmutables o mutables, y el compilador garantiza que no se puedan tener referencias mutables y referencias inmutables al mismo tiempo para el mismo dato.

## 8. Operador de Dereference (En español, Operador de desreferenciación)

El operador de desreferenciación (`*`) se utiliza para acceder al valor al que apunta una referencia. Cuando se tiene una referencia a un valor, se puede utilizar el operador de desreferenciación para obtener el valor original y trabajar con él directamente.

## 10. Tips

- Los parametros de las funciones para tipos que implementan el trait `Copy` se pasan por valor, mientras que los parametros para tipos que no implementan el trait `Copy` se pasan por referencia, porque de lo contrario se movería la propiedad del valor y no se podría usar después de la llamada a la función.

- Se puede transferir la propiedad de un `propietario inmutable` a otro `propietario mutable`.