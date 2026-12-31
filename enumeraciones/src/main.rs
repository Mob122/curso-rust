// // // #[derive(Debug)]
// // // enum CartaPalo {
// // //     Corazon,
// // //     Diamante,
// // //     Trebol,
// // //     Espada,
// // // }

// // // struct Card {
// // //     rango: String,
// // //     palo: CartaPalo,
// // // }

// // // fn main() {
// // //     let primera_carta = CartaPalo::Corazon;
// // //     let mut segunda_carta = CartaPalo::Espada;

// // //     segunda_carta = CartaPalo::Diamante;

// // //     println!("Primera carta: {:?}, Segunda carta: {:?}", primera_carta, segunda_carta);

    
// // //     let palos_cartas = [CartaPalo::Corazon, CartaPalo::Diamante];
// // //     let palos_cartas = (CartaPalo::Corazon, CartaPalo::Diamante);
// // // }

// // // #[derive(Debug)]
// // // enum TipoMetodoPago {
// // //     TarjetaCredito(String),
// // //     TarjetaDebito(String),
// // //     Paypal(String, String),
// // // }

// // // fn main() {
// // //     let visa = TipoMetodoPago::TarjetaCredito(String::from("0000-0000-0000-0000"));
// // //     let mastercard = TipoMetodoPago::TarjetaDebito(String::from("1111-1111-1111-1111"));
// // //     let paypal = TipoMetodoPago::Paypal(String::from("mario@paypal.com"), String::from("password"));

// // //     println!("Visa: {:?}, Mastercard: {:?} y Paypal: {:?}", visa, mastercard, paypal);
// // // }


// // #[derive(Debug)]
// // enum TipoMetodoPago {
// //     TarjetaCredito(String),
// //     TarjetaDebito(String),
// //     Paypal {
// //         usuario: String,
// //         contrasena: String,
// //     }
// // } 

// // fn main() {
// //     let paypal = TipoMetodoPago::Paypal {
// //         usuario: String::from("martin.reyes@libertad.com"),
// //         contrasena: String::from("123456"),
// //     };

// //     println!("Paypal: {:?}", paypal);
// // }

// // #[derive(Debug)]
// // enum Frijoles {
// //     Pinto,
// //     Negro,
// // }

// // #[derive(Debug)]
// // enum Carne {
// //     Pollo,
// //     Bife,
// // }

// // #[derive(Debug)]
// // enum CartaRestaurante {
// //     Burrito {
// //         carne: Carne,
// //         frijoles: Frijoles,
// //     },
// //     Tazon {
// //         carne: Carne,
// //         frijoles: Frijoles,
// //     },

// //     PlatoVegetariano,
// // }

// // fn main() {
// //     let almuerzo = CartaRestaurante::Burrito {
// //         carne: Carne::Bife,
// //         frijoles: Frijoles::Pinto,    
// //     };
// //     let cena = CartaRestaurante::Tazon {
// //         carne: Carne::Pollo,
// //         frijoles: Frijoles::Negro,
// //     };
// //     let comida_abandonada = CartaRestaurante::PlatoVegetariano;

// //     println!("Almuerzo: {:?}, Cena: {:?}, Comida abandonada: {:?}", almuerzo, cena, comida_abandonada);
// // }

// // #[derive(Debug)]
// // enum SistemaOperativo {
// //     Windows,
// //     MacOS,
// //     Linux
// // }

// // fn main() {
// //     let mi_computadora = SistemaOperativo::Linux;

// //     println!("Mi computadora es: {:?} y fue lanzado en el año {:?}", mi_computadora, anio_desde_el_estreno(&mi_computadora));
// // }

// // fn anio_desde_el_estreno(os: &SistemaOperativo) -> u32 {
// //     match os {
// //         SistemaOperativo::Windows => {
// //             println!("Sistema operativo bastante antiguo");
// //             1985
// //         },
// //         SistemaOperativo::MacOS => 1984,
// //         SistemaOperativo::Linux => 1991,
// //     }
// // }

// enum CicloRopa {
//     Frio,
//     Caliente {
//         temperatura: u32
//     },
//     Delicado(String)
// }

// impl CicloRopa {
//     fn lavar_ropa(&self) {
//         match  self {
//             CicloRopa::Frio => println!("Lavar con agua fria"),
//             CicloRopa::Caliente { temperatura } => println!("Lavar con agua caliente a {} grados", temperatura),
//             CicloRopa::Delicado(tipo) => println!("Lavar ropa delicada de tipo {}", tipo),
//         }
//     }
// }

// fn main() {
//     let ciclo_frio = CicloRopa::Frio;
//     let ciclo_caliente = CicloRopa::Caliente { temperatura: 40 };
//     let ciclo_delicado = CicloRopa::Delicado(String::from("algodon"));

//     ciclo_frio.lavar_ropa();
//     ciclo_caliente.lavar_ropa();
//     ciclo_delicado.lavar_ropa();
// }

// // fn lavar_ropa(ciclo: CicloRopa) {
// //     match ciclo {
// //         CicloRopa::Frio => println!("Lavar con agua fria"),
// //         CicloRopa::Caliente { temperatura } => println!("Lavar con agua caliente a {} grados", temperatura),
// //         CicloRopa::Delicado(tipo) => println!("Lavar ropa delicada de tipo {}", tipo),
// //     }
// // }

// #[derive(Debug)]
// enum EstadoOrdenOnline {
//     Ordenado, 
//     Empaque,
//     Enviado,
//     Entregado,
// }

// impl EstadoOrdenOnline {
//     fn check(&self) {
//         match self {
//             // EstadoOrdenOnline::Ordenado | EstadoOrdenOnline::Empaque => {                
//             //     println!("Tu pedido está siendo preparado para el envío");
//             // },
//             EstadoOrdenOnline::Entregado => println!("La orden ha sido entregada"),
//             otro_estado => println!("Tu pedido es {otro_estado:?}"),
//         }
//     }
// }

// fn main() {
//     EstadoOrdenOnline::Empaque.check();
// }

// enum Leche {
//     BajoGrasa(i32),
//     Entera,
// }

// impl Leche {
//     fn beber(self) {
//         match self {
//             Leche::BajoGrasa(2) => {
//                 println!("Delicioso, 2% de leche es mi favorita")
//             }
//             Leche::BajoGrasa(porcentaje) => {
//                 println!("Tu leche es de {}% de grasa", porcentaje)
//             }
//             Leche::Entera => {
//                 println!("Delicioso, la leche entera es mi favorita")
//             }
//         }
//     }
// }

// fn main() {
//     Leche::BajoGrasa(2).beber();
//     Leche::Entera.beber();
// }

// enum Leche {
//     BajoGrasa(i32),
//     Entera,
//     NoLactosa { tipo: String},
// }

// fn main() {
//     let mi_bebida = Leche::Entera;

//     // if let Leche::Entera = mi_bebida {
//     //     println!("Delicioso, la leche entera es mi favorita");
//     // } else {
//     //     println!("No es mi favorita");
//     // }

//     // let mi_bebida = Leche::BajoGrasa(20);
//     // if let Leche::BajoGrasa(porcentaje) = mi_bebida {
//     //     println!("Delicioso, {}% de leche es mi favorita", porcentaje);
//     // }

//     let Leche::BajoGrasa(porcentaje) = mi_bebida else {
//         println!("La leche no es baja en grasa");
//         return;
//     };
//     println!("La leche es baja en grasa con un porcentaje de {}", porcentaje);
// }

#[derive(Debug)]
enum Nivel {
    Oro,
    Plata,
    Bronce,
}

#[derive(Debug)]
enum Suscripcion {
    Libre,
    Basico(f64, u32), // (precio mensual, cantidad meses).
    Premium {
        nivel: Nivel
    }
}

impl Suscripcion {
    fn resumen(self) {
        match self {
            Suscripcion::Libre => println!("Suscripcion libre tiene un acceso limitado al sitio"),
            Suscripcion::Basico(precio_mensual, cantidad_meses) => println!("Tienes acceso limitado a las funciones premium del sitio por {precio_mensual} durante {cantidad_meses} meses"),
            Suscripcion::Premium { nivel } => println!("Tienes acceso completo a las funciones premium del sitio. Tu nivel es {nivel:?}")
        }
    }
}

fn main() {
    /*
    Define una enumeración `Tier` con tres variantes: `Gold`, `Silver` y `Platinum`. Deriva una implementación de `Debug` para la enumeración `Tier`.

    Define una enumeración `Subscription` con tres variantes: `Free`, `Basic` y `Premium`. Deriva una implementación de `Debug` para la enumeración `Subscription`.

    La variante `Free` no debe tener datos asociados.

    La variante `Basic` debe ser una variante de tipo tupla con dos datos: el primero debe ser un `f64` (el precio mensual) y el segundo, un `u32` (la cantidad de meses).

    La variante `Premium` debe ser una variante de tipo estructura (`struct`) con un campo llamado `tier`. Este campo debe contener un valor de la enumeración `Tier`.

    Define un método llamado `summarize` en la enumeración `Subscription`.

    Si la suscripción es `Free`, muestra el texto: "You have limited access to the site".

    Si la suscripción es `Basic`, muestra el texto: "You have limited access to the site's premium features for {price} for {months} ​​months", donde `{price}` y `{months}` provienen de los datos asociados a la variante de tipo tupla.

    Si la suscripción es `Premium`, muestra el texto: "You have full access to the site's premium features. Your tier is {tier:?}", donde `{tier}` proviene del campo `tier` asociado a la variante de tipo estructura.

    En la función `main`, crea 3 instancias de `Subscription`, cada una con una variante distinta. Invoca el método `summarize` en cada instancia.
    */

    let libre = Suscripcion::Libre;
    let basico = Suscripcion::Basico(30.0, 2);
    let premium = Suscripcion::Premium { nivel: Nivel::Oro };

    libre.resumen();
    basico.resumen();
    premium.resumen();
}