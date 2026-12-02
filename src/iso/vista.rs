//! El mundo abierto dentro de la partida (ticket 067): dibuja el `World` del RPG con el motor isométrico, sus
//! personajes animados y la interfaz del 066 con los datos reales. Las posiciones del `World` están en píxeles
//! cenitales (16 por casilla); aquí, en vóxeles (8 por casilla): la mitad.
use std::collections::HashMap;
use std::sync::Arc;

use macroquad::prelude::*;

use super::model::{self, Anim, Personaje};
use super::{bake, compose, hud, project, Baker, IH, IW, UNIT};
use crate::mundo::{Mundo, LADO, VOX};
use crate::rpg::world::World;

/// Rumbo en el mundo de cada dirección cenital (abajo es +y): para cuando el personaje está quieto.
fn dir_de_mirada(f: crate::rpg::motion::Facing) -> i32 {
    use crate::rpg::motion::Facing as F;
    match f {
        F::Abajo => 0,
        F::Derecha => 2,
        F::Arriba => 4,
        F::Izquierda => 6,
    }
}

/// Lo que se recuerda de un personaje entre cuadros para animarlo: posición, dirección y tiempo caminando.
#[derive(Clone, Copy, Default)]
struct Paso {
    pos: Vec2,
    dir: i32,
    t: f32,
}

impl Paso {
    fn mover(&mut self, pos: Vec2, quieto_dir: Option<i32>, dt: f32) -> (Anim, f32, i32) {
        let d = pos - self.pos;
        self.pos = pos;
        if d.length() > 0.05 {
            self.dir = model::direccion(d.x, d.y);
            self.t += dt;
            (Anim::Caminar, self.t, self.dir)
        } else {
            self.t = 0.0;
            if let Some(q) = quieto_dir {
                self.dir = q;
            }
            (Anim::Quieto, 0.0, self.dir)
        }
    }
}

/// Un personaje a dibujar: clave para animarlo, tipo de modelo, posición en vóxeles, dirección si está quieto e id.
type Figura = (u64, i32, [f32; 2], Option<i32>, u32);

/// Lo que se dibuja: el mundo abierto o una sala de una dimensión (072).
enum Fuente {
    Mundo(Arc<Mundo>),
    Sala(Arc<super::zona::ZonaVox>),
}

impl Fuente {
    fn suelo_en(&self, x: f32, y: f32) -> f32 {
        match self {
            Fuente::Mundo(m) => m.suelo_en(x, y),
            Fuente::Sala(s) => s.suelo(x, y),
        }
    }

    fn vox(&self) -> &dyn super::Voxels {
        match self {
            Fuente::Mundo(m) => m.as_ref(),
            Fuente::Sala(s) => s.as_ref(),
        }
    }

    /// Unidades por lado.
    fn unidades(&self) -> i32 {
        match self {
            Fuente::Mundo(_) => LADO * VOX / UNIT,
            Fuente::Sala(s) => (s.lado() * 8 + UNIT - 1) / UNIT,
        }
    }
}

/// Cámara que dibuja en píxeles cenitales (16 por casilla) sobre el plano isométrico de altura `z` (072): la
/// proyección es afín, así que los círculos, líneas y flechas del combate caen en su lugar del piso.
pub struct PlanoCenital {
    m: Mat4,
}

impl PlanoCenital {
    fn new(cam: (i32, i32), (ox, oy, k): (f32, f32, f32), z: f32) -> PlanoCenital {
        // pantalla: sx = ox + k(2X − 2Y − cam.x), sy = oy + k(X + Y − 4z − cam.y); y luego a coordenadas normalizadas
        let (w, h) = (screen_width(), screen_height());
        let c1 = 2.0 * (ox - k * cam.0 as f32) / w - 1.0;
        let c2 = 1.0 - 2.0 * (oy - k * (4.0 * z + cam.1 as f32)) / h;
        let m = Mat4::from_cols(vec4(4.0 * k / w, -2.0 * k / h, 0.0, 0.0), vec4(-4.0 * k / w, -2.0 * k / h, 0.0, 0.0), vec4(0.0, 0.0, 1.0, 0.0), vec4(c1, c2, 0.0, 1.0));
        PlanoCenital { m }
    }
}

impl Camera for PlanoCenital {
    fn matrix(&self) -> Mat4 {
        self.m
    }
    fn depth_enabled(&self) -> bool {
        false
    }
    fn render_pass(&self) -> Option<macroquad::texture::RenderPass> {
        None
    }
    fn viewport(&self) -> Option<(i32, i32, i32, i32)> {
        None
    }
}

/// Tipo de modelo de un enemigo: los humanos son guerreros (jaguar o águila, 071); las criaturas y los dioses, su
/// modelo del Mictlán (072). Los guardianes van en otra escala (`+ GRANDE`).
fn tipo_de_enemigo(i: usize, f: &crate::rpg::foe::Foe) -> (i32, f32) {
    if f.humano {
        return (if i.is_multiple_of(2) { 100 } else { 101 }, 0.0);
    }
    let (k, escala, flota) = model::modelo_de(f.kind);
    (if escala < model::PEOPLE_SCALE { k + GRANDE } else { k }, flota)
}

/// Escala de un tipo de modelo: el héroe (también con el atuendo de su rango) en la suya, los demás en la de la gente.
fn escala_de(tipo: i32) -> f32 {
    if tipo == model::HERO || (1001..=1009).contains(&tipo) {
        model::HERO_SCALE
    } else {
        model::PEOPLE_SCALE
    }
}

/// Desplazamiento del tipo de los modelos en escala de guardián.
const GRANDE: i32 = 10_000;

pub struct Vista {
    fuente: Fuente,
    baker: Baker,
    units: HashMap<(i32, i32), bake::Baked>,
    /// Personajes que se arman en segundo plano (los atuendos de los rangos y los guerreros, 076).
    preparando: std::sync::mpsc::Receiver<(i32, Personaje)>,
    /// Unidades del mundo anterior (antes de que cambiaran las obras): se dibujan mientras se hornean las nuevas (076).
    viejas: HashMap<(i32, i32), bake::Baked>,
    frame: compose::Frame,
    img: Image,
    tex: Texture2D,
    pjs: HashMap<i32, Personaje>,
    pasos: HashMap<u64, Paso>,
    pub hud: hud::Hud,
    /// Braseros de los templos (vóxeles): alumbran de noche (069).
    fuegos: Vec<[f32; 3]>,
    /// Cámara y escala del último cuadro, y lo que se puede apuntar en él: para el *picking* del mouse (077).
    encuadre: Option<Encuadre>,
    /// Lo que está bajo el cursor (079): se resalta y cambia el cursor.
    pub bajo_cursor: Option<crate::rpg::orden::Objetivo>,
    /// El panel de inventario (082).
    pub panel: super::inventario::Panel,
    /// La habilidad cuya tecla se mantiene (080): se dibuja su indicador.
    pub apuntando: Option<crate::rpg::orden::Tecla>,
}

/// Cómo quedó la pantalla en el último cuadro.
struct Encuadre {
    cam: (i32, i32),
    ox: f32,
    oy: f32,
    k: f32,
    blancos: Vec<crate::rpg::orden::Blanco>,
}

/// Dónde arde el fuego de cada obra con brasero.
fn fuegos_de(m: &Mundo) -> Vec<[f32; 3]> {
    use crate::mundo::cuenca::Dibujo as D;
    m.obras
        .dibujos
        .iter()
        .chain(&m.red.dibujos)
        .flat_map(|d| match *d {
            D::Templo { cx, cy, z0 } => vec![[(cx - 6) as f32, (cy + 8) as f32, (z0 + 31) as f32], [(cx + 6) as f32, (cy + 8) as f32, (z0 + 31) as f32]],
            D::TemploEtapa { cx, cy, z0 } => vec![[(cx - 6) as f32, (cy + 8) as f32, (z0 + 24) as f32], [(cx + 6) as f32, (cy + 8) as f32, (z0 + 24) as f32]],
            D::TemploTule { cx, cy, z0 } => vec![[cx as f32, (cy + 7) as f32, (z0 + 6) as f32]],
            _ => vec![],
        })
        .collect()
}

/// Tipo de modelo de un compañero del grupo.
fn tipo_de_aliado(k: crate::rpg::party::AllyKind) -> i32 {
    use crate::rpg::party::AllyKind as A;
    match k {
        A::Xolotl => model::XOLOTL,
        A::Aguila => 101,
        A::Cihuacoatl => 3,
        A::Mictecacihuatl => 5,
    }
}

/// Tipo de modelo de un habitante por su letra (Tenoch, 067; los demás, gente de la ciudad).
fn tipo_de_habitante(k: u8) -> i32 {
    match k {
        b't' => 0,
        b'x' => model::XOLOTL,
        b'g' => 101,
        // Mictlantecuhtli en su casa (073), en escala de dios
        b'd' => 210 + GRANDE,
        // la era de la fundación (074): señores y guerreros
        b'f' | b'O' => 0,
        b'+' => 100,
        b'=' => 101,
        _ => 1,
    }
}

impl Vista {
    pub fn new(mundo: Arc<Mundo>) -> Vista {
        let fuegos = fuegos_de(&mundo);
        let src: Arc<dyn super::Voxels> = mundo.clone();
        Self::con(Fuente::Mundo(mundo), src, fuegos)
    }

    /// Una sala de una dimensión (072).
    pub fn sala(z: &crate::rpg::zone::Zone) -> Vista {
        let s = Arc::new(super::zona::ZonaVox::new(z));
        let src: Arc<dyn super::Voxels> = s.clone();
        let fuegos = s.braseros();
        Self::con(Fuente::Sala(s), src, fuegos)
    }

    fn con(fuente: Fuente, src: Arc<dyn super::Voxels>, fuegos: Vec<[f32; 3]>) -> Vista {
        let img = Image::gen_image_color(IW as u16, IH as u16, BLACK);
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        let mut pjs = HashMap::new();
        pjs.insert(model::HERO, Personaje::new(model::HERO, model::HERO_SCALE));
        let mut hud = hud::Hud::new();
        hud.retrato(pjs[&model::HERO].sprite(Anim::Quieto, 0.0, 1));
        // armar un personaje son decenas de milisegundos: los que llegarán con el juego se arman aparte (076)
        let (tx, preparando) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let tipos = (1..=5).map(model::heroe_con_rango).chain([100, 101]);
            for t in tipos {
                if tx.send((t, Personaje::new(t, escala_de(t)))).is_err() {
                    return;
                }
            }
        });
        Vista { preparando, fuente, baker: Baker::new(src), units: HashMap::new(), viejas: HashMap::new(), frame: compose::Frame::new(IW, IH), img, tex, pjs, pasos: HashMap::new(), hud, fuegos, encuadre: None, bajo_cursor: None, apuntando: None, panel: super::inventario::Panel::new(std::env::var("QZ_PANEL").is_ok()) }
    }

    /// Cambia el mundo que se dibuja sin rehacer la vista (076): los personajes ya armados se conservan. Si es el
    /// mismo mundo con otras obras, lo horneado sigue a la vista hasta que llega lo nuevo (sin tirón ni hueco).
    pub fn cambiar_mundo(&mut self, m: Arc<Mundo>) {
        let mismo_lugar = matches!(self.fuente, Fuente::Mundo(_));
        self.fuegos = fuegos_de(&m);
        let src: Arc<dyn super::Voxels> = m.clone();
        self.baker = Baker::new(src);
        self.fuente = Fuente::Mundo(m);
        let viejas = std::mem::take(&mut self.units);
        if mismo_lugar {
            self.viejas.extend(viejas);
            self.hud.refrescar_minimapa();
        } else {
            self.viejas.clear();
            self.reiniciar_hud();
        }
    }

    /// Cambia a una sala de una dimensión (o a otra sala) sin rehacer la vista (076).
    pub fn cambiar_sala(&mut self, z: &crate::rpg::zone::Zone) {
        let s = Arc::new(super::zona::ZonaVox::new(z));
        self.fuegos = s.braseros();
        let src: Arc<dyn super::Voxels> = s.clone();
        self.baker = Baker::new(src);
        self.fuente = Fuente::Sala(s);
        self.units.clear();
        self.viejas.clear();
        self.reiniciar_hud();
    }

    fn reiniciar_hud(&mut self) {
        self.hud = hud::Hud::new();
        self.hud.retrato(self.pjs[&model::HERO].sprite(Anim::Quieto, 0.0, 1));
    }

    fn personaje(&mut self, tipo: i32) {
        while let Ok((t, p)) = self.preparando.try_recv() {
            self.pjs.entry(t).or_insert(p);
        }
        self.pjs.entry(tipo).or_insert_with(|| if tipo >= GRANDE { Personaje::new(tipo - GRANDE, model::PEOPLE_SCALE * 0.7) } else { Personaje::new(tipo, escala_de(tipo)) });
    }

    /// El mundo abierto que dibuja, si es eso lo que dibuja.
    pub fn mundo(&self) -> Option<&Arc<Mundo>> {
        match &self.fuente {
            Fuente::Mundo(m) => Some(m),
            Fuente::Sala(_) => None,
        }
    }

    /// El id de la sala que dibuja, si es una sala.
    pub fn sala_id(&self) -> Option<&str> {
        match &self.fuente {
            Fuente::Sala(s) => Some(s.id()),
            Fuente::Mundo(_) => None,
        }
    }

    /// ¿Ya está horneado lo que se ve? (las capturas lo esperan)
    pub fn listo(&self) -> bool {
        self.baker.busy() == 0
    }

    /// Dibuja el mundo y la interfaz en la pantalla. `fx` dibuja los efectos cenitales (avisos de ataque, flechas,
    /// trampas, golpes) con la cámara que recibe, que lleva los píxeles cenitales al piso isométrico (072).
    pub fn dibujar(&mut self, w: &World, dt: f32, fx: impl FnOnce(&PlanoCenital)) {
        let a_vox = |p: Vec2| [p.x / 2.0, p.y / 2.0];
        let hc = a_vox(w.hero_center());
        // la cámara del mundo (la mueven las escenas), en vóxeles
        // en las salas la cámara sigue al héroe sin el tope del cuadro cenital, salvo que una escena la mueva (073)
        let escena_cam = w.scene.as_ref().is_some_and(|r| r.cam.is_some());
        let foco = if matches!(self.fuente, Fuente::Sala(_)) && !escena_cam { hc } else { a_vox(w.cam + vec2(crate::art::VW, crate::art::VH) / 2.0) };
        let fz = self.fuente.suelo_en(foco[0], foco[1]);
        let (cx, cy) = project(foco[0], foco[1], fz + 6.0);
        let cam = ((cx - IW as f32 / 2.0).round() as i32, (cy - IH as f32 / 2.0).round() as i32);
        // unidades visibles
        let (ux, uy) = ((foco[0] as i32) / UNIT, (foco[1] as i32) / UNIT);
        let mut want = compose::visible_units(cam, IW, IH, (ux, uy), self.fuente.unidades());
        want.sort_by_key(|&(x, y)| (x - ux).abs() + (y - uy).abs());
        self.units.retain(|&(x, y), _| (x - ux).abs() + (y - uy).abs() <= 16);
        for &k in &want {
            if !self.units.contains_key(&k) {
                self.baker.request(k.0, k.1);
            }
        }
        for b in self.baker.collect() {
            self.viejas.remove(&(b.ux, b.uy));
            self.units.insert((b.ux, b.uy), b);
        }
        if self.baker.busy() == 0 {
            self.viejas.clear();
        }
        let sala = matches!(self.fuente, Fuente::Sala(_));
        self.frame.clear(if sala { [0.03, 0.02, 0.04] } else { [0.20, 0.32, 0.16] });
        for k in &want {
            if let Some(u) = self.units.get(k).or_else(|| self.viejas.get(k)) {
                self.frame.blit_unit(u, cam);
            }
        }
        // personajes: (clave para animar, tipo, posición en vóxeles, dirección si está quieto, id)
        let mut gente: Vec<Figura> = vec![];
        for (i, a) in w.party.members.iter().enumerate() {
            if w.party.active.contains(&i) && !a.down() {
                gente.push((10 + i as u64, tipo_de_aliado(a.kind), a_vox(a.center()), None, 2 + i as u32));
            }
        }
        for (i, (k, p)) in w.npcs().iter().enumerate() {
            if w.party.members.iter().any(|m| crate::rpg::world::ally_npc(m.kind) == Some(*k)) {
                continue;
            }
            gente.push((100 + i as u64, tipo_de_habitante(*k), a_vox(*p), Some(0), 20 + i as u32));
        }
        // enemigos: los humanos, de rodillas si se rindieron (071); los que flotan, más arriba (072)
        let mut rendidos = vec![];
        let mut flotan: HashMap<u64, f32> = HashMap::new();
        for (i, f) in w.foes.iter().enumerate().filter(|(_, f)| (f.alive() && !f.hidden) || f.rendido()) {
            let (tipo, flota) = tipo_de_enemigo(i, f);
            if f.rendido() {
                rendidos.push((tipo, a_vox(f.center()), 60 + i as u32));
            } else {
                flotan.insert(1000 + i as u64, flota);
                gente.push((1000 + i as u64, tipo, a_vox(f.center()), None, 60 + i as u32));
            }
        }
        // los objetos del suelo de las salas: cofre, llave y ofrenda (072)
        for (i, p) in w.pickups.iter().enumerate() {
            let tipo = match p.kind {
                b'M' => 213,
                b'N' => 214,
                _ => 215,
            };
            gente.push((5000 + i as u64, tipo, a_vox(p.center()), Some(0), 200 + i as u32));
        }
        self.frame.ring([hc[0], hc[1], self.fuente.suelo_en(hc[0], hc[1])], cam);
        // el héroe al final, con su id (su silueta se trasluce) y el atuendo de su rango (071)
        let heroe = model::heroe_con_rango(crate::rpg::world::rango(w.cautivos()).atuendo);
        gente.push((1, heroe, hc, Some(dir_de_mirada(w.hero.facing)), compose::HERO_ID));
        for &(_, tipo, ..) in &gente {
            self.personaje(tipo);
        }
        for &(tipo, ..) in &rendidos {
            self.personaje(tipo);
        }
        let (pjs, frame, pasos, fuente) = (&self.pjs, &mut self.frame, &mut self.pasos, &self.fuente);
        let src = fuente.vox();
        for (tipo, p, id) in rendidos {
            let z = fuente.suelo_en(p[0], p[1]);
            frame.blit_sprite(pjs[&tipo].sprite(Anim::Rendido, 0.0, 1), [p[0], p[1], z], cam, id, src);
        }
        for (clave, tipo, p, quieto, id) in gente {
            let paso = pasos.entry(clave).or_insert(Paso { pos: vec2(p[0], p[1]), ..Default::default() });
            let (anim, t, d) = paso.mover(vec2(p[0], p[1]), quieto, dt);
            let z = fuente.suelo_en(p[0], p[1]) + flotan.get(&clave).copied().unwrap_or(0.0);
            frame.blit_sprite(pjs[&tipo].sprite(anim, t, d), [p[0], p[1], z], cam, id, src);
        }
        // la luz del día y, de noche, los braseros y el aura del héroe (069)
        // en el Mictlán no hay día: penumbra fija, con la luz del héroe y los braseros
        let sol = if sala { 0.45 } else { crate::rpg::world::luz_del_dia(w.hora()) };
        let mut luces: Vec<(f32, f32, f32, [f32; 3])> = vec![];
        if sol < 0.99 {
            let a = |p: [f32; 3]| {
                let (x, y) = project(p[0], p[1], p[2]);
                (x - cam.0 as f32, y - cam.1 as f32)
            };
            let (hx, hy) = a([hc[0], hc[1], self.fuente.suelo_en(hc[0], hc[1]) + 8.0]);
            luces.push((hx, hy, 70.0, [0.55, 0.62, 0.70]));
            for f in &self.fuegos {
                let (x, y) = a(*f);
                if (-200.0..IW as f32 + 200.0).contains(&x) && (-200.0..IH as f32 + 200.0).contains(&y) {
                    luces.push((x, y, 90.0, [0.95, 0.55, 0.20]));
                }
            }
        }
        self.frame.post_luz(&mut self.img.bytes, sol, &luces);
        self.tex.update(&self.img);
        let k = (screen_width() / IW as f32).min(screen_height() / IH as f32);
        let (sw, sh) = (IW as f32 * k, IH as f32 * k);
        let (ox, oy) = ((screen_width() - sw) / 2.0, (screen_height() - sh) / 2.0);
        draw_texture_ex(&self.tex, ox, oy, WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), ..Default::default() });
        self.encuadre = Some(Encuadre { cam, ox, oy, k, blancos: self.blancos(w, cam, (ox, oy, k)) });
        self.bajo_cursor = self.objetivo_en(crate::rpg::orden::posicion_raton());
        // los efectos del combate sobre el piso, a la altura del suelo del héroe
        let plano = PlanoCenital::new(cam, (ox, oy, k), self.fuente.suelo_en(hc[0], hc[1]));
        set_camera(&plano);
        fx(&plano);
        // la habilidad que se apunta (080, P1): su forma en el suelo hacia el cursor
        if let (Some(t), Some(destino)) = (self.apuntando, self.pantalla_a_mundo(crate::rpg::orden::posicion_raton())) {
            if let Some(h) = w.hero.inv.habilidad(t) {
                use crate::rpg::habilidades::Tipo;
                let c = w.hero_center();
                let dir = (destino - c).normalize_or(vec2(1.0, 0.0));
                let lista = w.enfriamientos[crate::rpg::habilidades::indice(t)] <= 0.0 && w.hero.tonalli >= h.costo;
                let (borde, relleno) = if lista { (Color::new(0.91, 0.75, 0.36, 0.9), Color::new(0.91, 0.75, 0.36, 0.18)) } else { (Color::new(0.85, 0.22, 0.18, 0.9), Color::new(0.85, 0.22, 0.18, 0.15)) };
                match h.tipo {
                    Tipo::Proyectil | Tipo::Embestida => {
                        let ancho = h.radio.max(6.0);
                        let n = vec2(-dir.y, dir.x) * ancho;
                        let fin = c + dir * h.alcance;
                        draw_triangle(c + n, c - n, fin - n, relleno);
                        draw_triangle(c + n, fin - n, fin + n, relleno);
                        draw_line(c.x, c.y, fin.x, fin.y, 1.2, borde);
                        draw_circle_lines(fin.x, fin.y, ancho, 1.2, borde);
                    }
                    Tipo::Cono => {
                        let half = (h.radio / 2.0).to_radians();
                        let base = dir.y.atan2(dir.x);
                        let pasos = 10;
                        for i in 0..pasos {
                            let (a0, a1) = (base - half + 2.0 * half * i as f32 / pasos as f32, base - half + 2.0 * half * (i + 1) as f32 / pasos as f32);
                            let (p0, p1) = (c + vec2(a0.cos(), a0.sin()) * h.alcance, c + vec2(a1.cos(), a1.sin()) * h.alcance);
                            draw_triangle(c, p0, p1, relleno);
                            draw_line(p0.x, p0.y, p1.x, p1.y, 1.2, borde);
                        }
                        for a in [base - half, base + half] {
                            let p = c + vec2(a.cos(), a.sin()) * h.alcance;
                            draw_line(c.x, c.y, p.x, p.y, 1.2, borde);
                        }
                    }
                    Tipo::Area => {
                        let centro = if h.alcance > 0.0 { c + (destino - c).clamp_length_max(h.alcance) } else { c };
                        if h.alcance > 0.0 {
                            draw_circle_lines(c.x, c.y, h.alcance, 1.0, Color::new(borde.r, borde.g, borde.b, 0.4));
                        }
                        draw_circle(centro.x, centro.y, h.radio, relleno);
                        draw_circle_lines(centro.x, centro.y, h.radio, 1.4, borde);
                    }
                    Tipo::Objetivo => {
                        draw_circle_lines(c.x, c.y, h.alcance, 1.0, Color::new(borde.r, borde.g, borde.b, 0.4));
                        draw_circle_lines(destino.x, destino.y, 10.0, 1.6, borde);
                    }
                    Tipo::Propia => draw_circle_lines(c.x, c.y, 14.0, 1.6, borde),
                }
            }
        }
        // el destello del área de la última habilidad
        if let Some((centro, r, t)) = w.fx_area {
            let a = (1.0 - t / 0.35).clamp(0.0, 1.0);
            draw_circle_lines(centro.x, centro.y, r * (0.6 + 0.4 * t / 0.35), 2.0, Color::new(0.96, 0.91, 0.80, a));
        }
        // lo apuntado (079): un anillo bajo el pie según lo que es, y el objetivo del ataque en rojo
        {
            use crate::rpg::orden::{Intencion, Objetivo};
            let anillo = |o: Objetivo, fijo: bool| {
                if let Some(p) = w.posicion_de(o) {
                    let col = match o {
                        Objetivo::Enemigo(_) => Color::new(0.85, 0.22, 0.18, if fijo { 0.95 } else { 0.7 }),
                        Objetivo::Rendido(_) => Color::new(0.91, 0.75, 0.36, 0.9),
                        _ => Color::new(0.96, 0.91, 0.80, 0.8),
                    };
                    draw_circle_lines(p.x, p.y + 2.0, if fijo { 11.0 } else { 9.0 }, if fijo { 2.0 } else { 1.2 }, col);
                }
            };
            if let Some(o) = self.bajo_cursor {
                anillo(o, false);
            }
            if let Some(Intencion::Atacar(id)) = w.orden {
                anillo(Objetivo::Enemigo(id), true);
            }
        }
        // a dónde va el héroe (078): un rombo dorado que late donde se hizo clic
        if let Some(crate::rpg::orden::Intencion::IrA(p)) = w.orden {
            let t = (w.time * 4.0).sin() * 0.5 + 0.5;
            let r = 9.0 + 3.0 * t;
            let oro = Color::new(0.91, 0.75, 0.36, 0.95);
            draw_poly_lines(p.x, p.y, 4, r, 45.0, 2.0, oro);
            draw_poly_lines(p.x, p.y, 4, r * 0.5, 45.0, 1.5, Color::new(0.96, 0.91, 0.80, 0.7 + 0.3 * t));
        }
        set_default_camera();
        if w.scene.is_none() {
            self.interfaz(w, dt, cam, (ox, oy, k));
            let retrato = self.hud.retrato_tex().cloned();
            self.panel.dibujar(w, retrato.as_ref());
        }
    }

    /// Lo que se puede apuntar con el mouse en este cuadro, con su rectángulo en pantalla (077): enemigos,
    /// rendidos, habitantes y compañeros, altares y bocas.
    fn blancos(&self, w: &World, cam: (i32, i32), (ox, oy, k): (f32, f32, f32)) -> Vec<crate::rpg::orden::Blanco> {
        use crate::rpg::orden::{Blanco, Objetivo};
        let ts = crate::rpg::motion::TS;
        let fuente = &self.fuente;
        // pies en píxeles del mundo → rectángulo en pantalla de `ancho` × `alto` píxeles internos sobre los pies
        let caja = |p: Vec2, ancho: f32, alto: f32, que: Objetivo| {
            let v = [p.x / 2.0, p.y / 2.0];
            let (px, py) = project(v[0], v[1], fuente.suelo_en(v[0], v[1]));
            let (sx, sy) = (ox + (px - cam.0 as f32) * k, oy + (py - cam.1 as f32) * k);
            Blanco { rect: Rect::new(sx - ancho / 2.0 * k, sy - alto * k, ancho * k, (alto + 4.0) * k), hondo: v[0] + v[1], que }
        };
        let mut v = vec![];
        for f in &w.foes {
            if f.rendido() {
                v.push(caja(f.center(), 16.0, 22.0, Objetivo::Rendido(f.id)));
            } else if f.alive() && !f.hidden {
                v.push(caja(f.center(), 16.0, 34.0, Objetivo::Enemigo(f.id)));
            }
        }
        for (l, p) in w.npcs() {
            v.push(caja(p, 16.0, 34.0, Objetivo::Habitante(l)));
        }
        let centro = |t: (usize, usize)| vec2(t.0 as f32 * ts + 8.0, t.1 as f32 * ts + 8.0);
        for t in w.zone.tiles_of(crate::rpg::zone::Cell::Altar) {
            v.push(caja(centro(t), 18.0, 14.0, Objetivo::Altar((t.0 as i32, t.1 as i32))));
        }
        if let Some(m) = self.mundo() {
            for b in m.bocas() {
                v.push(caja(centro((b.0 as usize, b.1 as usize)), 24.0, 24.0, Objetivo::Boca(b)));
            }
        }
        v
    }

    /// El punto del mundo (píxeles cenitales) bajo un punto de la pantalla, según el último cuadro (077).
    pub fn pantalla_a_mundo(&self, p: Vec2) -> Option<Vec2> {
        let e = self.encuadre.as_ref()?;
        let (ix, iy) = ((p.x - e.ox) / e.k + e.cam.0 as f32, (p.y - e.oy) / e.k + e.cam.1 as f32);
        let v = super::desproyectar(ix, iy, &|x, y| self.fuente.suelo_en(x, y));
        Some(vec2(v[0] * 2.0, v[1] * 2.0))
    }

    /// Dónde se ve en pantalla un blanco del último cuadro (el centro de su rectángulo), si se ve (079).
    pub fn pantalla_de(&self, o: crate::rpg::orden::Objetivo) -> Option<Vec2> {
        self.encuadre.as_ref()?.blancos.iter().find(|b| b.que == o).map(|b| b.rect.center())
    }

    /// Lo que hay bajo un punto de la pantalla (el más cercano a la cámara), si hay algo (077).
    pub fn objetivo_en(&self, p: Vec2) -> Option<crate::rpg::orden::Objetivo> {
        crate::rpg::orden::elegir(&self.encuadre.as_ref()?.blancos, p)
    }

    fn interfaz(&mut self, w: &World, dt: f32, cam: (i32, i32), (ox, oy, k): (f32, f32, f32)) {
        let ts = crate::rpg::motion::TS;
        let casilla = |p: Vec2| ((p.x / ts) as i32, (p.y / ts) as i32);
        let hc = casilla(w.hero_center());
        let mut lugares: Vec<(String, (i32, i32))> = vec![];
        match &self.fuente {
            Fuente::Mundo(m) => {
                self.hud.actualizar(m, hc, dt, &w.explorado);
                let cu = crate::mundo::cuenca::cuenca();
                lugares = cu.lugares.iter().filter(|l| !matches!(l.tipo, crate::mundo::cuenca::TipoLugar::Puerta)).map(|l| (l.nombre.clone(), crate::mundo::cuenca::Cuenca::en_mundo(l))).collect();
                lugares.extend(m.red.anclas.iter().map(|a| (a.nombre.clone(), (a.tx, a.ty))));
                let cerca = lugares.iter().filter(|(_, p)| (p.0 - hc.0).pow(2) + (p.1 - hc.1).pow(2) < 100).min_by_key(|(_, p)| (p.0 - hc.0).pow(2) + (p.1 - hc.1).pow(2));
                self.hud.lugar(cerca.map(|(n, _)| n.as_str()));
            }
            Fuente::Sala(_) => {
                // el nombre del nivel lo anuncia el aviso al entrar; sin letrero (no se encima con el del guardián)
                self.hud.actualizar_sala(&w.zone, hc, dt);
            }
        }
        // la misión activa: su objetivo y, si quien la dio está a la vista, la distancia hasta él
        let journal = crate::rpg::quests::journal(&w.quests);
        let activa = journal.iter().find(|e| e.objetivo.is_some());
        let npcs = w.npcs();
        // el rastreador apunta a quien diga el paso (074) o, si no dice, a quien dio la misión
        let objetivo = activa.and_then(|e| {
            let quien = match &e.hacia {
                Some(id) => crate::rpg::script::actor(id).map(|a| a.nombre.clone()).unwrap_or_default(),
                None => e.origen.split(" · ").next().unwrap_or("").to_string(),
            };
            npcs.iter().find(|(l, _)| crate::rpg::script::actor_of_letter(*l).is_some_and(|a| a.nombre == quien)).map(|(_, p)| (quien.clone(), casilla(*p)))
        });
        let mut marcas: Vec<((i32, i32), bool)> = lugares.iter().filter(|(_, p)| w.explorado.visto(p.0, p.1)).map(|(_, p)| (*p, false)).collect();
        if let Some((_, t)) = &objetivo {
            marcas.push((*t, true));
        }
        let pasos_txt: Vec<(String, bool)> = activa.and_then(|e| e.objetivo.clone()).map(|o| vec![(o, false)]).unwrap_or_default();
        let pasos: Vec<(&str, bool)> = pasos_txt.iter().map(|(s, b)| (s.as_str(), *b)).collect();
        let linea = objetivo.as_ref().map(|(n, t)| hud::rastreo(hc, *t, n));
        let grupo_txt: Vec<(String, f32)> = w.party.members.iter().map(|m| (m.kind.name().to_string(), m.hp as f32 / m.max_hp.max(1) as f32)).collect();
        let grupo: Vec<(&str, f32, Color)> = grupo_txt.iter().map(|(n, v)| (n.as_str(), *v, Color::new(0.30, 0.28, 0.34, 1.0))).collect();
        // la etiqueta del guerrero rendido o del habitante al alcance
        let en_pantalla = |p: Vec2, alto: f32| {
            let v = [p.x / 2.0, p.y / 2.0];
            let (px, py) = project(v[0], v[1], self.fuente.suelo_en(v[0], v[1]) + alto);
            vec2(ox + (px - cam.0 as f32) * k, oy + (py - cam.1 as f32) * k)
        };
        let etiqueta = w
            .rendido_al_alcance()
            .map(|i| ("Guerrero rendido", "Capturar", en_pantalla(w.foes[i].center(), 14.0)))
            .or_else(|| {
                // la boca del Mictlán cerca (072): se entra caminando o con E
                let (b, _) = w.boca_al_alcance()?;
                Some(("Boca del Mictlán", "Entrar", en_pantalla(vec2(b.0 as f32 * ts + 8.0, b.1 as f32 * ts + 8.0), 22.0)))
            })
            .or_else(|| {
                w.npc_in_reach().and_then(|l| {
                    let nombre = crate::rpg::script::actor_of_letter(l).map(|a| a.nombre.as_str())?;
                    let p = npcs.iter().find(|(k, _)| *k == l)?.1;
                    Some((nombre, "Hablar", en_pantalla(p, 22.0)))
                })
            })
            .or_else(|| {
                // el altar del viento al alcance (070)
                w.altar_in_reach().map(|(x, y)| ("Altar del viento", if w.altares.contains(&(x as i32, y as i32)) { "Orar o viajar" } else { "Orar" }, en_pantalla(vec2(x as f32 * ts + 8.0, y as f32 * ts + 8.0), 8.0)))
            });
        // la barra (080): Q W E R D F según el equipo, y 1 y 2 para el consumible y la comida
        use crate::rpg::habilidades::{indice, TECLAS};
        let letras = ["Q", "W", "E", "R", "D", "F"];
        let mut botones: Vec<hud::Boton> = TECLAS
            .iter()
            .map(|&t| {
                let k = indice(t);
                match w.hero.inv.habilidad(t) {
                    Some(h) => {
                        let mejoras: Vec<String> = crate::rpg::habilidades::mejoras_divinas().iter().filter(|m| w.efectos_de(t, h).len() > h.efectos.len() && w.efectos_de(t, h).contains(&m.efecto)).map(|m| m.texto.clone()).collect();
                        hud::Boton {
                            tecla: letras[k],
                            nombre: h.nombre.clone(),
                            recarga: if h.enfriamiento > 0.0 { w.enfriamientos[k] / h.enfriamiento } else { 0.0 },
                            bloqueada: w.hero.tonalli < h.costo,
                            ficha: format!("{}\n{}\nCosto {:.0} tonalli · {:.0} s{}", h.nombre, h.desc, h.costo, h.enfriamiento, mejoras.iter().map(|m| format!("\n{m}")).collect::<String>()),
                        }
                    }
                    None => hud::Boton { tecla: letras[k], nombre: "—".into(), recarga: 0.0, bloqueada: true, ficha: "Ninguna pieza da habilidad en esta tecla.".into() },
                }
            })
            .collect();
        let curas = w.hero.inv.bag.iter().filter(|s| crate::rpg::inventory::consum_def(&s.id).is_some()).map(|s| s.count).sum::<u32>();
        botones.push(hud::Boton { tecla: "1", nombre: "Consumible".into(), recarga: 0.0, bloqueada: curas == 0, ficha: format!("Usa un consumible de la bolsa ({curas}).") });
        botones.push(hud::Boton { tecla: "2", nombre: "Comida".into(), recarga: 0.0, bloqueada: true, ficha: "La casilla de comida llega con el panel de inventario.".into() });
        let titulo = activa.map(|e| e.nombre.clone()).unwrap_or_default();
        let nombre = format!("Ehécatl-Quetzalcóatl · {}", crate::rpg::world::rango(w.cautivos()).nombre);
        self.hud.dibujar(&hud::Datos {
            nombre: &nombre,
            vida: (w.hero.hp, w.hero.max_hp),
            tonalli: (w.hero.tonalli as i32, w.hero.tonalli_max() as i32),
            cautivos: w.cautivos(),
            grupo: &grupo,
            reloj: {
                let jdn = w.jdn();
                let veintena = crate::calendar::veintena(jdn).map(|(v, _)| v).unwrap_or("nemontemi");
                (crate::calendar::Tonalli::of(jdn).name(), format!("{veintena} · {}", crate::calendar::anio_nombre(w.anio as i64)), w.hora())
            },
            mision: activa.map(|e| (titulo.as_str(), if e.nombre == "Los huesos preciosos" { "Prólogo" } else { "Era I" }, pasos.as_slice(), linea)),
            habilidades: &botones,
            etiqueta,
            heroe: hc,
            marcas: &marcas,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hero_keeps_its_scale_with_every_rank_outfit() {
        for a in 0..=5 {
            assert_eq!(escala_de(model::heroe_con_rango(a)), model::HERO_SCALE, "atuendo {a}");
        }
        assert_eq!(escala_de(100), model::PEOPLE_SCALE);
    }
}
