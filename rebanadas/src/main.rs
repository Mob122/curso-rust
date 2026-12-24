// fn main() {
//     let nombre_completo = String::from("Martin Abel Reyes Rojas");
//     let referencia_string: &str = &nombre_completo[0..6];
//     println!("Referencia a la cadena: {}", referencia_string);

//     let apellido = &nombre_completo[12..];
//     println!("Apellido: {}", apellido);
// }

// fn main() {    
//     let primer_nombre = {
//          let nombre_completo = "Martin Abel Reyes Rojas";
//          &nombre_completo[0..6]
//     };

//     println!("Primer nombre: {}", primer_nombre);
// }

// fn main() {
//     let comida = "pizza";
//     println!("Comida favorita: {} y tiene {} caracteres", comida, comida.len());

//     let rebana_pizza = &comida[0..3];
//     println!("Rebanada de pizza: {} y tiene {} caracteres", rebana_pizza, rebana_pizza.len());
// }

// fn hacer_un_aplauso(persona: &str) {
//     println!("{}: ¡Aplausos!", persona);
// }

// fn main() {
//     let persona = String::from("Martin Abel Reyes Rojas");
//     hacer_un_aplauso(&persona);

//     let otra_persona = "Milenka Gomez";
//     hacer_un_aplauso(&otra_persona);
// }

// fn main() {
//     let valores =[4, 8, 15, 16, 23, 42];

//     let rebanada = &valores[..4];
//     println!("Rebanada de valores: {:?}", rebanada);

//     let rebanada = &valores[2..4];
//     println!("Rebanada de valores: {:?}", rebanada);

//     let rebanda = &valores[2..];
//     println!("Rebanada de valores: {:?}", rebanda);

//     let rebanada = &valores[..];
//     println!("Rebanada de valores: {:?}", rebanada);

//     let rebanada = &valores;
//     println!("Rebanada de valores: {:?}", rebanada);
// }

// fn main() {
//     let valores = [4, 8, 15, 16, 23, 42];

//     let regular_referencia = &valores;
//     imprimir_cantidad_de_elementos(regular_referencia);

//     let rebanada_de_tres = &valores[..3];
//     imprimir_cantidad_de_elementos(rebanada_de_tres);
// }

// fn imprimir_cantidad_de_elementos(rebanada: &[i32]) {
//     println!("Cantidad de elementos en la rebanada: {}", rebanada.len());
// }

// fn main() {
//     let mut mi_arreglo = [10, 15, 20, 25, 30];
//     let rebanada = &mut mi_arreglo[2..4];

//     println!("Rebanada antes de la modificación: {rebanada:?}");    

//     rebanada[0] = 100;    

//     println!("Rebanada después de la modificación: {rebanada:?}");
//     println!("Arreglo después de la modificación: {:?}", mi_arreglo);
// }

fn main() {
    /*
    Define un arreglo `cereals` con 5 cadenas (Strings) almacenadas en el *heap*:
    - Cookie Crisp
    - Cinnamon Toast Crunch
    - Frosted Flakes
    - Cocoa Puffs
    - Captain Crunch

    Declara una variable `first_two` que extraiga un *slice*
    (segmento) de los dos primeros cereales. Imprime el *slice*.

    Declara una variable `mid_three` que extraiga un *slice*
    de los tres cereales centrales (desde "Cinnamon Toast Crunch"
    hasta "Cocoa Puffs", incluyéndolo). Imprime el *slice*.

    Declara una variable `last_three` que extraiga un *slice*
    de los tres últimos cereales. Imprime el *slice*.

    Utilizando el *slice* `last_three`, accede al último elemento
    ("Captain Crunch") y reemplázalo por "Lucky Charms".
    Imprime el arreglo `cereals` completo.

    Declara una variable `cookie_crisp` que haga referencia a la
    cadena "Cookie Crisp".

    Declara una variable `cookie` que extraiga un *slice*
    correspondiente al texto "Cookie" de dicha cadena. Imprime el *slice*.

    Declara una variable `cocoa_puffs`. Haz que sea una referencia
    a la cadena "Cocoa Puffs" (es decir, un `&String`).

    Declara una variable `puffs` que extraiga un *slice*
    correspondiente al texto "Puffs" de dicha cadena. Imprime el *slice*.
    */
    let mut cereales = [String::from("Cookie Crisp"), String::from("Cinnamon Toast Crunch"), String::from("Frosted Flakes"), String::from("Cocoa Puffs"), String::from("Captain Crunch")];    

    let primero_segundo = &cereales[..2];

    println!("{:?}", primero_segundo);

    let medio_tres = &cereales[1..4];
    println!("{medio_tres:?}");

    let ultimos_tres = &mut cereales[2..];
    println!("{:?}", ultimos_tres);

    ultimos_tres[2] = String::from("Lucky Charms");

    println!("{:?}", cereales);

    let cookie_crip = "Cookie Crsip";
    let cookie = &cookie_crip[..6];
    println!("Galleta: {}", cookie);

    let cocoa_puff = &cereales[3];
    let puffs = &cocoa_puff[6..];

    println!("Puffs: {}", puffs);
}