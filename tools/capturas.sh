#!/bin/zsh
# Toma capturas de escenas de depuración con semilla fija (revisión visual de cada PR, D7 de
# docs/definiciones/rediseno-visual.md).
# uso: tools/capturas.sh <carpeta-salida> [escena ...]
# Sin escenas toma el juego completo: título, Tamoanchan, prólogo, los 9 niveles, jefes y pantallas.
# Usa un guardado temporal (QZ_SAVE) para no tocar el del jugador.
set -e
out=${1:?uso: tools/capturas.sh <carpeta-salida> [escena ...]}
shift
mkdir -p "$out"
root=${0:A:h:h}
scenes=($@)
if (( ${#scenes} == 0 )); then
  scenes=(title refugio aldea prologo nivel1 nivel2 nivel3 nivel4 nivel5 nivel6 nivel7 nivel8 nivel9 jefe3 jefe6 jefe9 puertas bendicion pacto resumen menu equip xolotl)
fi
cd "$root"
cargo build -q 2>/dev/null || ~/.cargo/bin/cargo build -q
tmp=$(mktemp -d)
for s in $scenes; do
  rm -f "$tmp/save.json"
  QZ_SAVE="$tmp/save.json" QZ_SEED=${QZ_SEED:-7} QZ_SCENE=$s QZ_SHOT="$out/$s.png" QZ_FRAMES=${QZ_FRAMES:-90} \
    ./target/debug/quetzalcoatl >/dev/null 2>&1 || echo "falló: $s"
done
rm -rf "$tmp"
ls "$out"
