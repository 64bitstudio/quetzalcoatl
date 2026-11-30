//! Máquina de estados de alto nivel del juego (decisión técnica 1 de
//! `docs/definiciones/roguelite-mictlan.md`):
//! Título → Tamoanchan → Partida → Resumen → Tamoanchan …
//!
//! Es una función pura: `transition(escena, evento)` devuelve la escena siguiente o `None` si el
//! evento no aplica. Los efectos (crear la partida, armar el resumen) los hace `Game::go`.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    Titulo,
    Tamoanchan,
    Partida,
    Resumen,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    /// Presionar Enter en el título (con el prólogo ya jugado).
    Comenzar,
    /// Presionar Enter en el título la primera vez: se juega el prólogo.
    Prologo,
    /// Terminar o saltar el prólogo.
    FinPrologo,
    /// Entrar al portal del Mictlán desde el refugio.
    EntrarPortal,
    /// La partida terminó porque el jugador cayó.
    Murio,
    /// La partida terminó con la victoria sobre el jefe final.
    Vencio,
    /// Cerrar el resumen.
    Continuar,
    /// Volver al título desde el refugio.
    Salir,
}

pub fn transition(s: Scene, e: Event) -> Option<Scene> {
    use Event::*;
    use Scene::*;
    match (s, e) {
        (Titulo, Comenzar) => Some(Tamoanchan),
        (Titulo, Prologo) => Some(Partida),
        (Partida, FinPrologo) => Some(Tamoanchan),
        (Tamoanchan, EntrarPortal) => Some(Partida),
        (Tamoanchan, Salir) => Some(Titulo),
        (Partida, Murio) | (Partida, Vencio) => Some(Resumen),
        (Resumen, Continuar) => Some(Tamoanchan),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_loop_death_returns_to_refuge() {
        let s = transition(Scene::Titulo, Event::Comenzar).unwrap();
        assert_eq!(s, Scene::Tamoanchan);
        let s = transition(s, Event::EntrarPortal).unwrap();
        assert_eq!(s, Scene::Partida);
        let s = transition(s, Event::Murio).unwrap();
        assert_eq!(s, Scene::Resumen);
        let s = transition(s, Event::Continuar).unwrap();
        assert_eq!(s, Scene::Tamoanchan);
    }

    #[test]
    fn victory_also_goes_to_summary() {
        assert_eq!(transition(Scene::Partida, Event::Vencio), Some(Scene::Resumen));
    }

    #[test]
    fn refuge_can_return_to_title() {
        assert_eq!(transition(Scene::Tamoanchan, Event::Salir), Some(Scene::Titulo));
    }

    #[test]
    fn prologue_goes_from_title_to_refuge() {
        let s = transition(Scene::Titulo, Event::Prologo).unwrap();
        assert_eq!(s, Scene::Partida);
        assert_eq!(transition(s, Event::FinPrologo), Some(Scene::Tamoanchan));
        assert_eq!(transition(Scene::Tamoanchan, Event::FinPrologo), None);
        assert_eq!(transition(Scene::Tamoanchan, Event::Prologo), None);
    }

    #[test]
    fn invalid_transitions_are_rejected() {
        assert_eq!(transition(Scene::Titulo, Event::Murio), None);
        assert_eq!(transition(Scene::Titulo, Event::EntrarPortal), None);
        assert_eq!(transition(Scene::Partida, Event::EntrarPortal), None);
        assert_eq!(transition(Scene::Partida, Event::Continuar), None);
        assert_eq!(transition(Scene::Resumen, Event::Murio), None);
        assert_eq!(transition(Scene::Tamoanchan, Event::Murio), None);
    }
}
