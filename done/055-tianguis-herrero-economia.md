# 055 — Tianguis, herrero y economía

## Objetivo
`docs/definiciones/rpg-cenital.md`. H7, HU-9. Compra y venta con cacao, mejora de equipo con materiales.

## Criterios de aceptación (TDD)
- Pruebas de compra, venta y mejora (precios y límites).
- Prueba: Tamoanchan muestra habitantes y edificios nuevos según banderas.
- Capturas.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Economía (`src/rpg/economy.rs`, reglas puras):**
  - **Comprar:** el stock del tianguis depende del acto; hacen falta cacao y lugar en la bolsa.
  - **Vender:** a la mitad del precio. Lo puesto y el equipo inicial no se venden.
  - **Mejorar:** hasta el nivel 3, con cacao creciente y el material de la ranura. Cada nivel suma a los atributos según la ranura.
- **Materiales nuevos (obsidiana, pluma de quetzal, jade):** en el catálogo, se apilan, se venden en el tianguis y salen de los cofres.
- **Tienda (`src/rpg/shop.rs`):**
  - **Tianguis:** Comprar y Vender.
  - **Artesano:** la mejora de cada pieza.
  - **Apertura:** se abre con el nuevo efecto del guion `Tienda`.
  - **Guardado:** las mejoras se guardan.
- **Habitantes y obras:**
  - el pochteca (tianguis) y el artesano de obsidiana (taller, desde el acto 2) en Tamoanchan;
  - los mapas declaran obras condicionales: el taller y las casas de la gente nueva, que aparecen según `acto` y `habitantes`.
- **Pruebas:**
  - en `economy`:
    - `buying_costs_the_catalogue_price_and_respects_cacao_bag_and_act`;
    - `selling_pays_half_and_never_sells_what_is_worn_or_starting_gear`;
    - `upgrading_costs_more_each_level_stops_at_three_and_adds_to_the_attributes`;
    - `everything_the_tianguis_sells_exists_and_has_a_price`;
  - `the_shop_navigates_tabs_and_turns_accept_into_an_action`;
  - `tamoanchan_grows_with_the_story` (incluye cargar la partida);
  - `talking_to_the_pochteca_and_the_artisan_opens_their_shops`;
  - el recorrido de regiones, con todas las obras levantadas.
- **Decisión para el PO:** el herrero es un "artesano de obsidiana" (anotado en `docs/PENDIENTES.md`).
- **Capturas:** `docs/capturas/055-tianguis.png`, `055-artesano.png` y `055-tamoanchan-crece.png`.
- 299 pruebas en verde; clippy limpio.
