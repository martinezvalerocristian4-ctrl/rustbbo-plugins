mod ficha;
mod interfaz;
mod modelo;

use plugins::prelude::*;

use self::ficha::{Toque, dibuja_ficha};
use self::interfaz::{Interfaz, imagen};
use self::modelo::{Amigo, Fila, Icono, Pulsado, Vista};

const LARGO: usize = 40;
const MAXIMO: usize = 50;
const MORADO: Color = Color::rgb(0x8E, 0x5B, 0xC0);
const GRIS: Color = Color::rgb(0x8A, 0x8A, 0x92);

#[saved]
struct Carpeta {
    id: u32,
    nombre: String,
    #[default(GRIS)]
    color: Color,
    icono: Icono,
    amigos: Vec<i32>,
    abierta: bool,
    es_otros: bool,
}

#[plugin]
struct Carpetas {
    carpetas: Vec<Carpeta>,
    nombre_nuevas: String,
    #[default(MORADO)]
    color_nuevas: Color,
    icono_nuevas: Icono,
    cerrar_demas: bool,
    #[skip]
    elegida: Option<u32>,
    #[skip]
    eligiendo: Option<Friend>,
    #[skip]
    interfaz: Interfaz,
}

#[events]
impl Events for Carpetas {
    fn settings_changed(&mut self) {
        FriendBar.arrange(|barra| self.ordena(barra));
    }

    fn friend_bar_clicked(&mut self, clic: &FriendBarClick) {
        self.alterna(clic.tab);
    }
}

impl Carpetas {
    fn ordena(&self, barra: &mut BarPlan) {
        for carpeta in &self.carpetas {
            let pestana = barra
                .tab(carpeta.id, &carpeta.nombre)
                .color(carpeta.color)
                .icon(imagen(carpeta.icono).0);
            let pestana = pestana.holding(&carpeta.amigos).open(carpeta.abierta);
            if carpeta.es_otros {
                pestana.holding_the_rest();
            }
        }
    }

    fn una(&mut self, id: u32) -> Option<&mut Carpeta> {
        self.carpetas.iter_mut().find(|carpeta| carpeta.id == id)
    }

    fn crea(&mut self, nombre: String, color: Color, es_otros: bool) -> Option<u32> {
        if self.carpetas.len() >= MAXIMO {
            return None;
        }
        let id = self
            .carpetas
            .iter()
            .map(|carpeta| carpeta.id)
            .max()
            .unwrap_or_default()
            + 1;
        let icono = if es_otros {
            Icono::Carpeta
        } else {
            self.icono_nuevas
        };
        self.carpetas.push(Carpeta {
            id,
            nombre,
            color,
            icono,
            amigos: Vec::new(),
            abierta: false,
            es_otros,
        });
        Some(id)
    }

    fn nombre_nueva(&self) -> String {
        if self.nombre_nuevas.trim().is_empty() {
            Hotel.translate("New folder")
        } else {
            self.nombre_nuevas.clone()
        }
    }

    fn mueve(&mut self, id: u32, a: u32) {
        let sitio = |id: u32| self.carpetas.iter().position(|carpeta| carpeta.id == id);
        if let (Some(desde), Some(hasta)) = (sitio(id), sitio(a)) {
            let carpeta = self.carpetas.remove(desde);
            self.carpetas.insert(hasta, carpeta);
        }
    }

    fn saca(&mut self, amigo: i32) {
        self.carpetas
            .iter_mut()
            .for_each(|carpeta| carpeta.amigos.retain(|&otro| otro != amigo));
    }

    fn mete(&mut self, amigo: i32, id: u32) {
        self.saca(amigo);
        if let Some(carpeta) = self.una(id).filter(|carpeta| !carpeta.es_otros) {
            carpeta.amigos.push(amigo);
        }
    }

    fn fila(carpeta: &Carpeta, conectados: usize) -> Fila {
        Fila {
            id: carpeta.id,
            nombre: carpeta.nombre.clone(),
            color: carpeta.color,
            icono: carpeta.icono,
            conectados,
            es_otros: carpeta.es_otros,
        }
    }

    fn alterna(&mut self, id: u32) {
        let abierta = self.una(id).is_some_and(|carpeta| !carpeta.abierta);
        for carpeta in &mut self.carpetas {
            if carpeta.id == id {
                carpeta.abierta = abierta;
            } else if abierta && self.cerrar_demas {
                carpeta.abierta = false;
            }
        }
    }

    fn elige(&mut self, id: u32) {
        self.elegida = (self.elegida != Some(id)).then_some(id);
    }

    fn hace(&mut self, pulsado: Pulsado) {
        match pulsado {
            Pulsado::Elegir(id) => self.elige(id),
            Pulsado::Nueva => {
                if let Some(id) = self.crea(self.nombre_nueva(), self.color_nuevas, false) {
                    self.elegida = Some(id);
                }
            }
            Pulsado::Borrar(id) => self.carpetas.retain(|carpeta| carpeta.id != id),
            Pulsado::Mover { carpeta, a } => self.mueve(carpeta, a),
            Pulsado::Nombre(id, nombre) => {
                if let Some(carpeta) = self.una(id) {
                    carpeta.nombre = nombre.chars().take(LARGO).collect();
                }
            }
            Pulsado::Color(id, color) => {
                if let Some(carpeta) = self.una(id) {
                    carpeta.color = color;
                }
            }
            Pulsado::Icono(id, icono) => {
                if let Some(carpeta) = self.una(id) {
                    carpeta.icono = icono;
                }
            }
            Pulsado::Meter { amigo, carpeta } => self.mete(amigo, carpeta),
            Pulsado::Sacar(amigo) => self.saca(amigo),
            Pulsado::NombreNuevas(nombre) => {
                self.nombre_nuevas = nombre.chars().take(LARGO).collect()
            }
            Pulsado::ColorNuevas(color) => self.color_nuevas = color,
            Pulsado::IconoNuevas(icono) => self.icono_nuevas = icono,
            Pulsado::UsarOtros(usar) => {
                self.carpetas.retain(|carpeta| !carpeta.es_otros);
                if usar {
                    self.crea(Hotel.translate("Others"), GRIS, true);
                }
            }
            Pulsado::CerrarDemas(cerrar) => {
                self.cerrar_demas = cerrar;
                if cerrar {
                    let primera = self.carpetas.iter().position(|carpeta| carpeta.abierta);
                    for (en, carpeta) in self.carpetas.iter_mut().enumerate() {
                        carpeta.abierta = Some(en) == primera;
                    }
                }
            }
        }
    }

    fn de(&self, amigo: i32) -> Option<&Carpeta> {
        let suya = self
            .carpetas
            .iter()
            .find(|carpeta| carpeta.amigos.contains(&amigo));
        suya.or_else(|| self.carpetas.iter().find(|carpeta| carpeta.es_otros))
    }

    fn amigo(&self, amigo: Friend) -> Amigo {
        let suya = self.de(amigo.id).filter(|carpeta| !carpeta.es_otros);
        Amigo {
            id: amigo.id,
            nombre: amigo.name,
            figura: amigo.look.figure,
            carpeta: suya.map(|carpeta| carpeta.id),
        }
    }

    fn vista(&self) -> Vista {
        let elegida = self
            .elegida
            .filter(|id| self.carpetas.iter().any(|carpeta| carpeta.id == *id));
        let mut todos = Friends.all();
        todos.sort_by_key(|amigo| !amigo.is_online);
        let conectados = |id| {
            todos
                .iter()
                .filter(|amigo| {
                    amigo.is_online && self.de(amigo.id).is_some_and(|carpeta| carpeta.id == id)
                })
                .count()
        };
        let carpetas = self
            .carpetas
            .iter()
            .map(|carpeta| Self::fila(carpeta, conectados(carpeta.id)));
        let carpetas = carpetas.collect();
        let amigos = todos.into_iter().map(|amigo| self.amigo(amigo));
        Vista {
            carpetas,
            elegida,
            amigos: amigos.collect(),
            nombre_nuevas: self.nombre_nuevas.clone(),
            color_nuevas: self.color_nuevas,
            icono_nuevas: self.icono_nuevas,
            usar_otros: self.carpetas.iter().any(|carpeta| carpeta.es_otros),
            cerrar_demas: self.cerrar_demas,
        }
    }
}

#[actions]
impl Carpetas {
    /// Creates and changes the folders of your friends.
    #[window("Friend folders", width = 520, height = 690, resizable = true)]
    #[toolbar("carpetas.png", "Friend folders")]
    #[command("carpetas")]
    fn panel(&mut self, ui: &mut Ui) {
        let vista = self.vista();
        if let Some(pulsado) = self.interfaz.dibujar(ui, &vista) {
            self.hace(pulsado);
        }
    }

    #[menu(Menu::Friend, "Put in a folder", icon = "ico_meter.png")]
    fn elegir(&mut self, amigo: Friend) {
        self.eligiendo = Some(amigo).filter(|amigo| {
            self.eligiendo
                .as_ref()
                .is_none_or(|otro| otro.id != amigo.id)
        });
    }

    #[panel(Panel::Bottom, "Put in a folder", if self.eligiendo.is_some())]
    fn ficha(&mut self, ui: &mut Ui) {
        let Some(amigo) = self.eligiendo.clone() else {
            return;
        };
        let destinos: Vec<_> = self
            .carpetas
            .iter()
            .filter(|carpeta| !carpeta.es_otros)
            .map(|carpeta| Self::fila(carpeta, 0))
            .collect();
        match dibuja_ficha(ui, &self.amigo(amigo), &destinos) {
            Some(Toque::Hace(pulsado)) => {
                if pulsado != Pulsado::Nueva {
                    self.eligiendo = None;
                }
                self.hace(pulsado);
            }
            Some(Toque::Cierra) => self.eligiendo = None,
            None => {}
        }
    }
}

#[cfg(test)]
mod tests;
