// #[derive(Debug)]
// struct CofreTesoro<T> {
//     capitan: String,
//     tesoro: T,
// }

// impl CofreTesoro<String> {
//     fn limpiar_tesoro(&mut self) {
//         self.tesoro = self.tesoro.trim().to_string();
//     }
// }

// impl CofreTesoro<[&str; 3]> {
//     fn tesoro_de_monto(&self) -> usize {
//         self.tesoro.len()
//     }
// }

// impl<T> CofreTesoro<T> {
//     fn capitan_mayuscula(&self) -> String {
//         self.capitan.to_uppercase()
//     }
// }

// fn main() {
//     let cofre_oro = CofreTesoro {
//         capitan: String::from("Jack Sparrow"),
//         tesoro: "Oro"
//     };
//     println!("{}", cofre_oro.capitan_mayuscula());

//     let mut cofre_plata = CofreTesoro {
//         capitan: String::from("Hector Barbossa"),
//         tesoro: String::from("    Plata      ")
//     };

//     cofre_plata.limpiar_tesoro();

//     println!("{:?}", cofre_plata);

//     let cofre_especial = CofreTesoro {
//         capitan: String::from("Davy Jones"),
//         tesoro: ["Perlas", "Rubíes", "Esmeraldas"]
//     };

//     println!("El cofre especial tiene {} tesoros.", cofre_especial.tesoro_de_monto());    
//     println!("{:?}", cofre_especial);
// }

enum Sandwich<T> {
    Simple,
    Ingredientes(T),
}

fn main() {
    let champinon = Sandwich::Ingredientes("Champinones");
    let cebolla = Sandwich::Ingredientes("Cebolla".to_string());

    let cubierta =  "Mayonesa".to_string();
    let tocino = Sandwich::Ingredientes(&cubierta);

    let mut simple: Sandwich<String> = Sandwich::Simple;
    simple = Sandwich::Ingredientes("Lechuga".to_string());
}