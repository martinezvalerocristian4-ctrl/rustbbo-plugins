use plugins::prelude::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Choice)]
pub enum Icono {
    #[default]
    Carpeta,
    Rayo,
    Flechas,
    Corazon,
    Estrella,
    Corona,
    Musica,
    Diamante,
}

impl Icono {
    pub const TODOS: [Self; 8] = [
        Self::Carpeta,
        Self::Rayo,
        Self::Flechas,
        Self::Corazon,
        Self::Estrella,
        Self::Corona,
        Self::Musica,
        Self::Diamante,
    ];
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fila {
    pub id: u32,
    pub nombre: String,
    pub color: Color,
    pub icono: Icono,
    pub conectados: usize,
    /// La carpeta automática "Otros": recoge sola a los que no tienen carpeta. No se borra ni se le meten amigos a mano.
    pub es_otros: bool,
}

impl plugins::ui::Named for Fila {
    fn name(&self) -> std::borrow::Cow<'_, str> {
        self.nombre.as_str().into()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Amigo {
    pub id: i32,
    pub nombre: String,
    pub figura: String,
    /// La carpeta en la que está. Vacío si no tiene o si solo le recoge "Otros".
    pub carpeta: Option<u32>,
}

/// Todo lo que la ventana enseña.
#[derive(Debug, Clone, PartialEq)]
pub struct Vista {
    pub carpetas: Vec<Fila>,
    pub elegida: Option<u32>,
    /// Todos los amigos: conectados primero, por nombre.
    pub amigos: Vec<Amigo>,
    pub nombre_nuevas: String,
    pub color_nuevas: Color,
    pub icono_nuevas: Icono,
    pub usar_otros: bool,
    pub cerrar_demas: bool,
}

/// Lo que el usuario acaba de hacer en la ventana.
#[derive(Debug, Clone, PartialEq)]
pub enum Pulsado {
    Elegir(u32),
    Nueva,
    Borrar(u32),
    /// Pone una carpeta en el sitio de otra.
    Mover {
        carpeta: u32,
        a: u32,
    },
    Nombre(u32, String),
    Color(u32, Color),
    Icono(u32, Icono),
    Meter {
        amigo: i32,
        carpeta: u32,
    },
    Sacar(i32),
    NombreNuevas(String),
    ColorNuevas(Color),
    IconoNuevas(Icono),
    UsarOtros(bool),
    CerrarDemas(bool),
}
