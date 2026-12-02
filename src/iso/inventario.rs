//! El panel de inventario (tickets 082 y 083, `docs/definiciones/combate-mouse-y-build.md` HU-4 y D6), a la derecha
//! como en Albion y con el arte del juego: obsidiana, oro, papel amate y grecas. Arriba el héroe y su poder de equipo;
//! en medio las casillas de equipo alrededor de su figura; abajo el cacao, la bolsa y los botones.
use std::collections::HashMap;

use macroquad::prelude::*;

use super::hud::{textura_recortada, CREAM, GOLD, JADE, MUTED};
use crate::font;
use crate::rpg::inventory::{equip_def, price_of, Ranura, CAPACITY};
use crate::rpg::world::World;

/// Una casilla de la cuadrícula de equipo: qué pieza va (o la asignación de consumible/comida) y su lugar (col, fila).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Casilla {
    Equipo(Ranura),
    Consumible,
    Comida,
}

/// La cuadrícula de 3 × 3 (el centro es la figura del héroe).
pub const CUADRICULA: [(Casilla, i32, i32); 8] = [
    (Casilla::Equipo(Ranura::Cabeza), 0, 0),
    (Casilla::Equipo(Ranura::Pectoral), 1, 0),
    (Casilla::Equipo(Ranura::Capa), 2, 0),
    (Casilla::Equipo(Ranura::Arma), 0, 1),
    (Casilla::Equipo(Ranura::Chimalli), 2, 1),
    (Casilla::Consumible, 0, 2),
    (Casilla::Equipo(Ranura::Sandalias), 1, 2),
    (Casilla::Comida, 2, 2),
];

const PAPEL: Color = Color::new(0.80, 0.70, 0.52, 0.97);
const PAPEL_OSCURO: Color = Color::new(0.62, 0.52, 0.37, 1.0);
const TINTA: Color = Color::new(0.20, 0.13, 0.09, 1.0);
const CASILLA: Color = Color::new(0.11, 0.10, 0.12, 1.0);
const ROJO: Color = Color::new(0.66, 0.16, 0.13, 1.0);

/// El panel: si está abierto y los iconos ya armados (texturas por id de objeto).
#[derive(Default)]
pub struct Panel {
    pub abierto: bool,
    iconos: HashMap<String, Texture2D>,
}

/// Lo que da una pieza en la tecla: la letra de la habilidad ("QWE", "R", "D", "F") o "P" si es pasiva.
fn que_da(id: &str) -> Option<&'static str> {
    let d = equip_def(id)?;
    if !d.habilidades.is_empty() {
        return Some("QWE");
    }
    if d.pasiva.is_some() {
        return Some("P");
    }
    d.habilidad.as_ref()?;
    Some(match d.ranura {
        Ranura::Pectoral => "R",
        Ranura::Cabeza => "D",
        Ranura::Sandalias => "F",
        _ => "",
    })
}

/// El poder de equipo (como el de Albion): la suma de lo que dan las piezas puestas y sus mejoras.
pub fn poder(w: &World) -> i32 {
    let inv = &w.hero.inv;
    let mut p = 0;
    for d in inv.worn.iter().flatten().filter_map(|id| equip_def(id)) {
        let b = d.bonos;
        p += 10 + (b.vida + b.fuerza + b.defensa + b.agilidad) * 6 + b.tonalli + inv.level_of(&d.id) as i32 * 12;
        p += if d.habilidades.is_empty() && d.habilidad.is_none() && d.pasiva.is_none() { 0 } else { 8 };
    }
    p
}

impl Panel {
    pub fn new(abierto: bool) -> Panel {
        Panel { abierto, ..Default::default() }
    }

    fn icono(&mut self, id: &str) -> &Texture2D {
        self.iconos.entry(id.to_string()).or_insert_with(|| textura_recortada(&super::model::sprite_icono(id)))
    }

    /// Dibuja el panel abierto en la pantalla (unidades de una maqueta de 1080 de alto).
    pub fn dibujar(&mut self, w: &World, retrato: Option<&Texture2D>) {
        if !self.abierto {
            return;
        }
        let (sw, sh) = (screen_width(), screen_height());
        let u = sh / 1080.0;
        let ancho = 540.0;
        let (x0, y0) = (sw / u - ancho - 24.0, 24.0);
        let alto = 1080.0 - 48.0;
        let r = |x: f32, y: f32, w: f32, h: f32, c: Color| draw_rectangle(x * u, y * u, w * u, h * u, c);
        let borde = |x: f32, y: f32, w: f32, h: f32, g: f32, c: Color| draw_rectangle_lines(x * u, y * u, w * u, h * u, g * u, c);
        let t = |s: &str, x: f32, y: f32, tam: f32, c: Color| font::draw_s(s, x * u, y * u, tam * u / 8.0, c);
        let ancho_de = |s: &str, tam: f32| font::text_width(s, tam * u / 8.0) / u;
        // el papel con marco de obsidiana y greca de oro
        r(x0 - 6.0, y0 - 6.0, ancho + 12.0, alto + 12.0, Color::new(0.07, 0.06, 0.08, 0.97));
        r(x0, y0, ancho, alto, PAPEL);
        borde(x0, y0, ancho, alto, 4.0, GOLD);
        for k in 0..((ancho - 40.0) / 24.0) as i32 {
            let gx = x0 + 20.0 + k as f32 * 24.0;
            for gy in [y0 + 10.0, y0 + alto - 22.0] {
                draw_line(gx * u, (gy + 12.0) * u, (gx + 6.0) * u, gy * u, 2.0 * u, ROJO);
                draw_line((gx + 6.0) * u, gy * u, (gx + 12.0) * u, (gy + 12.0) * u, 2.0 * u, ROJO);
            }
        }
        // cabecera: retrato, nombre, rango y poder de equipo; la X para cerrar
        let (rx, ry) = (x0 + 70.0, y0 + 92.0);
        draw_circle(rx * u, ry * u, 46.0 * u, Color::new(0.07, 0.06, 0.08, 1.0));
        draw_circle(rx * u, ry * u, 42.0 * u, JADE);
        if let Some(tex) = retrato {
            let k = 76.0 / tex.height().max(1.0);
            let (tw, th) = (tex.width() * k, tex.height() * k);
            draw_texture_ex(tex, (rx - tw / 2.0) * u, (ry - th / 2.0) * u, WHITE, DrawTextureParams { dest_size: Some(vec2(tw * u, th * u)), ..Default::default() });
        }
        draw_circle_lines(rx * u, ry * u, 44.0 * u, 3.0 * u, GOLD);
        let rango = crate::rpg::world::rango(w.cautivos()).nombre.clone();
        t(&format!("Ehécatl-Quetzalcóatl · {rango}"), x0 + 130.0, y0 + 48.0, 22.0, TINTA);
        t("Inventario", x0 + 130.0, y0 + 76.0, 40.0, TINTA);
        let poder = format!("Poder {}", poder(w));
        t(&poder, x0 + 132.0, y0 + 124.0, 24.0, ROJO);
        let (cx, cy) = (x0 + ancho - 44.0, y0 + 50.0);
        draw_circle(cx * u, cy * u, 24.0 * u, Color::new(0.07, 0.06, 0.08, 1.0));
        draw_circle_lines(cx * u, cy * u, 24.0 * u, 3.0 * u, GOLD);
        t("X", cx - 9.0, cy - 13.0, 28.0, GOLD);
        // las casillas de equipo alrededor de la figura del héroe
        let lado = 96.0;
        let paso = lado + 22.0;
        let gx0 = x0 + (ancho - (3.0 * lado + 2.0 * 22.0)) / 2.0;
        let gy0 = y0 + 160.0;
        if let Some(tex) = retrato {
            let k = (lado * 1.25) / tex.height().max(1.0);
            let (tw, th) = (tex.width() * k, tex.height() * k);
            let (fx, fy) = (gx0 + paso + lado / 2.0, gy0 + paso + lado / 2.0);
            draw_texture_ex(tex, (fx - tw / 2.0) * u, (fy - th / 2.0) * u, Color::new(0.2, 0.15, 0.1, 0.55), DrawTextureParams { dest_size: Some(vec2(tw * u, th * u)), ..Default::default() });
        }
        let inv = &w.hero.inv;
        for &(casilla, col, fila) in &CUADRICULA {
            let (x, y) = (gx0 + col as f32 * paso, gy0 + fila as f32 * paso);
            let (pieza, nombre_vacio) = match casilla {
                Casilla::Equipo(rn) => (inv.worn[rn.index()].clone(), rn.name()),
                Casilla::Consumible => (inv.rapido(false), "Consumible"),
                Casilla::Comida => (inv.rapido(true), "Comida"),
            };
            self.casilla(x, y, lado, pieza.as_deref(), nombre_vacio, u, w);
        }
        // cacao y valor de lo que se carga
        let fy = gy0 + 3.0 * paso + 4.0;
        draw_circle((x0 + 40.0) * u, (fy + 14.0) * u, 12.0 * u, Color::new(0.42, 0.24, 0.13, 1.0));
        draw_line((x0 + 40.0) * u, (fy + 4.0) * u, (x0 + 40.0) * u, (fy + 24.0) * u, 2.0 * u, Color::new(0.25, 0.13, 0.07, 1.0));
        t(&format!("{} cacao", w.hero.cacao), x0 + 62.0, fy + 2.0, 24.0, TINTA);
        let valor: u32 = inv.bag.iter().map(|s| price_of(&s.id) * s.count).sum::<u32>() + inv.worn.iter().flatten().map(|id| price_of(id)).sum::<u32>();
        let vt = format!("Valor de lo cargado {valor}");
        t(&vt, x0 + ancho - 30.0 - ancho_de(&vt, 22.0), fy + 4.0, 22.0, TINTA);
        // la bolsa
        let by0 = fy + 44.0;
        r(x0 + 20.0, by0 - 8.0, ancho - 40.0, 3.0, PAPEL_OSCURO);
        let bt = format!("Bolsa {}/{}", inv.bag.len(), CAPACITY);
        t(&bt, x0 + ancho / 2.0 - ancho_de(&bt, 22.0) / 2.0, by0 + 2.0, 22.0, TINTA);
        let blado = 70.0;
        let bpaso = blado + 9.0;
        let bx0 = x0 + (ancho - (6.0 * blado + 5.0 * 9.0)) / 2.0;
        for k in 0..CAPACITY {
            let (col, fila) = ((k % 6) as f32, (k / 6) as f32);
            let (x, y) = (bx0 + col * bpaso, by0 + 34.0 + fila * bpaso);
            let s = inv.bag.get(k).cloned();
            self.casilla(x, y, blado, s.as_ref().map(|s| s.id.as_str()), "", u, w);
            if let Some(s) = s.filter(|s| s.count > 1) {
                let n = format!("{}", s.count);
                font::draw_s(&n, (x + blado - 8.0 - ancho_de(&n, 18.0)) * u, (y + blado - 24.0) * u, 18.0 * u / 8.0, CREAM);
            }
        }
        // los botones
        let botones = ["Opciones", "Ordenar", "Apilar"];
        let (bw, bh) = (150.0, 46.0);
        let yb = y0 + alto - 84.0;
        for (i, b) in botones.iter().enumerate() {
            let x = x0 + 22.0 + i as f32 * (bw + 18.0);
            r(x, yb, bw, bh, Color::new(0.13, 0.11, 0.12, 1.0));
            borde(x, yb, bw, bh, 3.0, GOLD);
            t(b, x + bw / 2.0 - ancho_de(b, 22.0) / 2.0, yb + 12.0, 22.0, CREAM);
        }
    }

    /// Una casilla: fondo de obsidiana con borde de oro, el icono, el nivel de mejora y lo que da.
    #[allow(clippy::too_many_arguments)]
    fn casilla(&mut self, x: f32, y: f32, lado: f32, pieza: Option<&str>, vacia: &str, u: f32, w: &World) {
        draw_rectangle(x * u, y * u, lado * u, lado * u, CASILLA);
        let mejora = pieza.map(|id| w.hero.inv.level_of(id)).unwrap_or(0);
        let oro = if mejora > 0 { Color::new(1.0, 0.86, 0.45, 1.0) } else { GOLD };
        draw_rectangle_lines(x * u, y * u, lado * u, lado * u, (3.0 + mejora as f32) * u, oro);
        let Some(id) = pieza else {
            if !vacia.is_empty() {
                let tam = 16.0;
                let tw = font::text_width(vacia, tam * u / 8.0) / u;
                font::draw_s(vacia, (x + lado / 2.0 - tw / 2.0) * u, (y + lado / 2.0 - 8.0) * u, tam * u / 8.0, MUTED);
            }
            return;
        };
        let tex = self.icono(id).clone();
        let k = (lado - 18.0) / tex.width().max(tex.height()).max(1.0);
        let (tw, th) = (tex.width() * k, tex.height() * k);
        draw_texture_ex(&tex, (x + lado / 2.0 - tw / 2.0) * u, (y + lado / 2.0 - th / 2.0) * u, WHITE, DrawTextureParams { dest_size: Some(vec2(tw * u, th * u)), ..Default::default() });
        if mejora > 0 {
            font::draw_s(&format!("+{mejora}"), (x + 6.0) * u, (y + 4.0) * u, 18.0 * u / 8.0, oro);
        }
        if let Some(letra) = que_da(id) {
            let tam = 16.0;
            let tw = font::text_width(letra, tam * u / 8.0) / u;
            draw_rectangle((x + lado - tw - 12.0) * u, (y + lado - 24.0) * u, (tw + 8.0) * u, 20.0 * u, CREAM);
            font::draw(letra, (x + lado - tw - 8.0) * u, (y + lado - 22.0) * u, tam * u / 8.0, TINTA);
        }
    }
}
