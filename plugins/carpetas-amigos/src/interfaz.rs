use crate::modelo::*;
use plugins::prelude::*;
use plugins::ui::SlotTouch;

const MAX_AMIGOS: usize = 60;
const AMIGOS_A_LA_VISTA: usize = 4;
// Los iconos usan los números del 1 al 8.
const ASAS: u32 = 1000;

// Ui recuerda la pestaña abierta. La selección y los ajustes vienen de Vista.
#[derive(Default)]
pub struct Interfaz {
    filtro: String,
}

impl Interfaz {
    pub fn dibujar(&mut self, ui: &mut Ui<'_>, vista: &Vista) -> Option<Pulsado> {
        let mut pulsado = None;
        ui.tab("My folders", |ui| {
            let posicion = vista
                .carpetas
                .iter()
                .position(|c| Some(c.id) == vista.elegida);
            if vista.carpetas.is_empty() {
                ui.text("Press New folder to create the first one.")
                    .centred();
            } else {
                pulsado = self.carpetas(ui, vista);
            }

            ui.row(|ui| {
                if ui.button("New folder").clicked() {
                    pulsado = Some(Pulsado::Nueva);
                }
                if posicion.is_none() && !vista.carpetas.is_empty() {
                    ui.text("Click a folder to change it.").small();
                }
            });

            if let Some(i) = posicion {
                let carpeta = &vista.carpetas[i];
                ui.id(("editar", carpeta.id), |ui| {
                    ui.group("Change the folder", |ui| {
                        if let Some(accion) = aspecto(
                            ui,
                            Some(carpeta.id),
                            &carpeta.nombre,
                            carpeta.color,
                            carpeta.icono,
                        ) {
                            pulsado = Some(accion);
                        }
                        if carpeta.es_otros {
                            ui.text("The friends without a folder come here by themselves.")
                                .small();
                        } else if ui
                            .button("Delete the folder")
                            .confirm("Do you want to delete this folder?")
                            .clicked()
                        {
                            pulsado = Some(Pulsado::Borrar(carpeta.id));
                        }
                    });
                });
            }

            ui.group("Your friends", |ui| {
                if let Some(accion) = self.amigos(ui, vista) {
                    pulsado = Some(accion);
                }
            });
        });
        ui.tab("Settings", |ui| {
            ui.group("For new folders", |ui| {
                pulsado = aspecto(
                    ui,
                    None,
                    &vista.nombre_nuevas,
                    vista.color_nuevas,
                    vista.icono_nuevas,
                );
            });
            let mut otros = vista.usar_otros;
            let mut cerrar = vista.cerrar_demas;
            if ui
                .toggle("Put those without a folder in Others", &mut otros)
                .changed()
            {
                pulsado = Some(Pulsado::UsarOtros(otros));
            }
            if ui
                .toggle("Opening a folder closes the others", &mut cerrar)
                .changed()
            {
                pulsado = Some(Pulsado::CerrarDemas(cerrar));
            }
        });
        pulsado
    }

    fn carpetas(&self, ui: &mut Ui<'_>, vista: &Vista) -> Option<Pulsado> {
        let mut pulsado = None;
        let filas = &vista.carpetas;
        ui.list(51 * filas.len().min(3) as u32, |ui| {
            for c in filas {
                ui.id(("carpeta", c.id), |ui| {
                    let activa = Some(c.id) == vista.elegida;
                    ui.row(|ui| {
                        let toque = ui
                            .slot(ASAS + c.id)
                            .image(image!("asa.png"))
                            .tip("Drag it to change the order")
                            .touched();
                        match toque {
                            Some(SlotTouch::Clicked) => pulsado = Some(Pulsado::Elegir(c.id)),
                            Some(SlotTouch::Moved(desde)) if desde > ASAS => {
                                pulsado = Some(Pulsado::Mover {
                                    carpeta: desde - ASAS,
                                    a: c.id,
                                })
                            }
                            _ => {}
                        }
                        let fila = ui.row(|ui| {
                            ui.image(imagen(c.icono).0);
                            ui.column(|ui| {
                                let nombre = ui.text(&c.nombre).tip(&c.nombre);
                                if activa {
                                    nombre.bold().color(Color::rgb(0, 98, 134));
                                }
                                if c.conectados == 1 {
                                    ui.text("1 online").small();
                                } else {
                                    ui.text(format!("{} online", c.conectados)).small();
                                }
                            });
                        });
                        if fila.clicked() {
                            pulsado = Some(Pulsado::Elegir(c.id));
                        }
                    });
                });
            }
        });
        pulsado
    }

    fn amigos(&mut self, ui: &mut Ui<'_>, vista: &Vista) -> Option<Pulsado> {
        ui.row(|ui| {
            ui.input("Search", &mut self.filtro)
                .placeholder("Name of the friend")
                .longest(60);
            if ui.link("Clear").clicked() {
                self.filtro.clear();
            }
        });
        let filtro = self.filtro.trim().to_lowercase();
        let visibles: Vec<_> = vista
            .amigos
            .iter()
            .filter(|a| filtro.is_empty() || a.nombre.to_lowercase().contains(filtro.as_str()))
            .collect();
        if visibles.is_empty() {
            ui.text(if vista.amigos.is_empty() {
                "You have no friends in the list."
            } else {
                "No friend matches the search."
            })
            .centred();
            return None;
        }
        if visibles.len() > MAX_AMIGOS {
            let faltan = visibles.len() - MAX_AMIGOS;
            ui.text(format!("{faltan} more. Write a name to see them."))
                .small();
        }
        let destinos: Vec<_> = vista
            .carpetas
            .iter()
            .filter(|c| !c.es_otros)
            .cloned()
            .collect();
        let mut pulsado = None;
        ui.id("amigos", |ui| {
            ui.list(68 * AMIGOS_A_LA_VISTA as u32 - 6, |ui| {
                for amigo in visibles.into_iter().take(MAX_AMIGOS) {
                    if let Some(accion) = ui.id(amigo.id, |ui| fila_amigo(ui, amigo, &destinos)) {
                        pulsado = Some(accion);
                    }
                }
            });
        });
        pulsado
    }
}

fn fila_amigo(ui: &mut Ui<'_>, amigo: &Amigo, destinos: &[Fila]) -> Option<Pulsado> {
    let mut suya = destinos
        .iter()
        .find(|c| Some(c.id) == amigo.carpeta)
        .cloned();
    let mut ha_cambiado = false;
    ui.row(|ui| {
        if !amigo.figura.trim().is_empty() {
            let look = Look {
                figure: amigo.figura.clone(),
                ..Look::default()
            };
            ui.avatar(&look).head();
        }
        ha_cambiado = ui
            .pick(&amigo.nombre, &mut suya, destinos)
            .none("No folder")
            .tip("Choose the folder to move them to")
            .changed();
    });
    ha_cambiado.then(|| {
        suya.map_or(Pulsado::Sacar(amigo.id), |c| Pulsado::Meter {
            amigo: amigo.id,
            carpeta: c.id,
        })
    })
}

fn aspecto(
    ui: &mut Ui<'_>,
    id: Option<u32>,
    nombre: &str,
    mut color: Color,
    actual: Icono,
) -> Option<Pulsado> {
    let mut pulsado = None;
    let mut nombre = nombre.to_owned();
    ui.row(|ui| {
        if ui
            .input("Name", &mut nombre)
            .placeholder("New folder")
            .changed()
        {
            pulsado = Some(match id {
                Some(id) => Pulsado::Nombre(id, nombre),
                None => Pulsado::NombreNuevas(nombre),
            });
        }
        if ui.color("Colour", &mut color).changed() {
            pulsado = Some(match id {
                Some(id) => Pulsado::Color(id, color),
                None => Pulsado::ColorNuevas(color),
            });
        }
    });
    ui.text("Icon").small().bold();
    ui.row(|ui| {
        for (i, icono) in Icono::TODOS.iter().copied().enumerate() {
            let (foto, ayuda) = imagen(icono);
            let toque = ui
                .slot(i as u32 + 1)
                .image(foto)
                .active(icono == actual)
                .tip(ayuda)
                .touched();
            if let Some(SlotTouch::Clicked) = toque {
                pulsado = Some(match id {
                    Some(id) => Pulsado::Icono(id, icono),
                    None => Pulsado::IconoNuevas(icono),
                });
            }
        }
    });
    pulsado
}

pub fn imagen(icono: Icono) -> (Image, &'static str) {
    match icono {
        Icono::Carpeta => (image!("ico_carpeta.png"), "Folder"),
        Icono::Rayo => (image!("ico_rayo.png"), "Lightning"),
        Icono::Flechas => (image!("ico_flechas.png"), "Arrows"),
        Icono::Corazon => (image!("ico_corazon.png"), "Heart"),
        Icono::Estrella => (image!("ico_estrella.png"), "Star"),
        Icono::Corona => (image!("ico_corona.png"), "Crown"),
        Icono::Musica => (image!("ico_musica.png"), "Music"),
        Icono::Diamante => (image!("ico_diamante.png"), "Diamond"),
    }
}

pub fn elegir_carpeta(ui: &mut Ui<'_>, amigo: &Amigo, destinos: &[Fila]) -> Option<Pulsado> {
    let recortar = |nombre: &str, limite: usize| {
        let mut texto = nombre.chars().take(limite).collect::<String>();
        if texto.len() < nombre.len() {
            texto.pop();
            texto.push('…');
        }
        texto
    };

    ui.row(|ui| {
        if !amigo.figura.trim().is_empty() {
            let look = Look {
                figure: amigo.figura.clone(),
                ..Look::default()
            };
            ui.avatar(&look).head();
        }
        ui.text(recortar(&amigo.nombre, 16))
            .bold()
            .tip(&amigo.nombre);
    });

    if destinos.is_empty() {
        ui.text("You have no folders yet.");
        return ui.button("New folder").clicked().then_some(Pulsado::Nueva);
    }

    let mut pulsado = None;
    let mut filas = |ui: &mut Ui<'_>| {
        for c in destinos {
            let actual = amigo.carpeta == Some(c.id);
            let fila = ui.id((amigo.id, c.id), |ui| {
                ui.row(|ui| {
                    ui.image(imagen(c.icono).0);
                    let nombre = ui.text(recortar(&c.nombre, 15)).tip(&c.nombre);
                    if actual {
                        nombre.bold().color(Color::rgb(0, 98, 134));
                        ui.image(image!("ico_marca.png"));
                    }
                })
            });
            if fila.clicked() {
                pulsado = Some(if actual {
                    Pulsado::Sacar(amigo.id)
                } else {
                    Pulsado::Meter {
                        amigo: amigo.id,
                        carpeta: c.id,
                    }
                });
            }
        }
    };

    if destinos.len() > 6 {
        ui.list(6 * 24 + 5 * 6, filas);
    } else {
        filas(ui);
    }
    pulsado
}
