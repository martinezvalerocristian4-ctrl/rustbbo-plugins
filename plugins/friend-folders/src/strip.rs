use plugins::prelude::*;

use crate::interfaz::imagen;
use crate::modelo::{Amigo, Fila, Pulsado};

const VERDE: Color = Color::rgb(114, 138, 64);
const GRIS: Color = Color::rgb(0x8A, 0x8A, 0x92);
const ANCHO: i32 = 134;
const ALTO: i32 = 26;
const PASO: i32 = ALTO + 1;
const POR_COLUMNA: usize = 8;
const LETRAS: usize = 13;

pub enum Toque {
    Hace(Pulsado),
    Cierra,
}

fn recorta(nombre: &str, letras: usize) -> String {
    if nombre.chars().count() <= letras {
        return nombre.to_owned();
    }
    nombre.chars().take(letras - 1).chain(['…']).collect()
}

pub fn dibuja_ficha(ui: &mut Ui<'_>, amigo: &Amigo, destinos: &[Fila]) -> Option<Toque> {
    ui.frame(VERDE);
    ui.text(recorta(&amigo.nombre, LETRAS)).color(Color::WHITE);
    let mut pulsado = None;
    ui.popup(&mut true, |ui| pulsado = lista(ui, amigo, destinos));
    let cierra = ui.button("Cancel").clicked();
    pulsado.map(Toque::Hace).or(cierra.then_some(Toque::Cierra))
}

fn lista(ui: &mut Ui<'_>, amigo: &Amigo, destinos: &[Fila]) -> Option<Pulsado> {
    let filas = destinos.len().clamp(1, POR_COLUMNA) as i32;
    let columnas = destinos.len().div_ceil(POR_COLUMNA).max(1) as i32;
    let toque = ui
        .canvas(
            (columnas * (ANCHO + 1) - 1) as u32,
            (filas * PASO - 1) as u32,
            |lienzo| {
                for (en, carpeta) in destinos.iter().enumerate() {
                    let (x, y) = (
                        (en / POR_COLUMNA) as i32 * (ANCHO + 1),
                        (en % POR_COLUMNA) as i32 * PASO,
                    );
                    lienzo
                        .rect((x, y), (ANCHO as u32, ALTO as u32))
                        .color(carpeta.color)
                        .id(carpeta.id);
                    lienzo
                        .image(imagen(carpeta.icono).0, (x + 3, y + 1))
                        .id(carpeta.id);
                    lienzo
                        .text(recorta(&carpeta.nombre, LETRAS), (x + 31, y + 6))
                        .bold()
                        .color(Color::WHITE)
                        .id(carpeta.id);
                    if amigo.carpeta == Some(carpeta.id) {
                        lienzo
                            .image(image!("ico_marca.png"), (x + ANCHO - 18, y + 8))
                            .id(carpeta.id);
                    }
                }
                if destinos.is_empty() {
                    lienzo
                        .rect((0, 0), (ANCHO as u32, ALTO as u32))
                        .color(GRIS)
                        .id(1);
                    lienzo
                        .text("New folder", (8, 6))
                        .bold()
                        .color(Color::WHITE)
                        .id(1);
                }
            },
        )
        .touched()?;
    if toque.gesture != Gesture::Clicked {
        return None;
    }
    let id = toque.id?;
    Some(match amigo.carpeta {
        _ if destinos.is_empty() => Pulsado::Nueva,
        Some(suya) if suya == id => Pulsado::Sacar(amigo.id),
        _ => Pulsado::Meter {
            amigo: amigo.id,
            carpeta: id,
        },
    })
}
