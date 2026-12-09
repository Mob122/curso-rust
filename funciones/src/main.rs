fn main() {
    abrir_tienda();
    hornear_pizza();
    valor_agregado();
    valor_agregado();
    valor_agregado();
}

fn abrir_tienda(barrio: &str) {
    println!("La tienda está abierta en el barrio: {}", barrio);
}

fn hornear_pizza() {
    println!("La pizza está horneándose");
}

fn valor_agregado() {
    println!("El valor agregado es la calidad del servicio");
}