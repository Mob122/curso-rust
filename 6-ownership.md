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