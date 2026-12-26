# Comandos de Rust

## Comando 1: `cargo`

Cargo es una linea de comandos que se utiliza para gestionar proyectos de Rust. Permite compilar código, gestionar dependencias y ejecutar pruebas, entre otras funciones.

- `cargo new <nombre_del_proyecto>`: Crea un nuevo proyecto de Rust con el nombre especificado.

- `cargo fmt`: Formatea el código fuente del proyecto según las convenciones de estilo recomendadas.

- `cargo build|b`: Compila el proyecto y genera un ejecutable.

    - `--release`: Compila el proyecto en modo de lanzamiento, optimizando el código para un mejor rendimiento.

- `cargo clean`: Elimina los archivos generados durante la compilación, liberando espacio en disco.

- `cargo run`: Compila y ejecuta el proyecto en un solo comando.
    - --quiet: Ejecuta el proyecto sin mostrar la salida de compilación.

- `cargo check`: Verifica el código fuente del proyecto en busca de errores y advertencias sin generar un ejecutable.

## Comando 2: `rustfmt`

Rustfmt es una herramienta que se utiliza para formatear el código fuente de Rust según las convenciones de estilo recomendadas.

- `rustfmt <archivo.rs>`: Formatea el archivo especificado según las convenciones de estilo.

## Comando 3: `rustc`

Rustc es el compilador de Rust que se utiliza para compilar código fuente de Rust en ejecutables.

- `rustc <archivo.rs>`: Compila el archivo especificado y genera un ejecutable.

## Comando 4: `rustup`

Rustup es una herramienta que se utiliza para gestionar las versiones de Rust y sus componentes.

- `rustup update`: Actualiza Rust y sus componentes a la última versión disponible.