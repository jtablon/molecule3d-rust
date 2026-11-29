# Molecule3D — Reconstruction Rust

Visualiseur 3D interactif de molécules, reconstruction en Rust à partir du Flash **molecule3D.swf** (`CLASSE TERMINALE\STL 2015\espace animswf`).

## Source

Le SWF original est une application Flash 8 contenant un visualiseur de molécules en 3D avec :
- rotation à la souris,
- translation (Shift + souris),
- zoom,
- 31 molécules prédéfinies (eau, méthane, éthanol, benzène, etc.).

Les coordonnées 3D des atomes et la liste des liaisons ont été extraites du script ActionScript 2 via **JPEXS Free Flash Decompiler (FFDec)**.

## Technique

- Langage : Rust
- Moteur graphique : macroquad 0.4
- Cibles : `x86_64-pc-windows-gnu` (bureau) et `wasm32-unknown-unknown` (navigateur)
- Liaisons en représentation de Cram (wedge plein / wedge haché) selon la profondeur

## Fichiers

- `src/molecules.rs` : données des 31 molécules (atomes + liaisons) générées automatiquement
- `src/main.rs` : application interactive (rendu 3D, souris, clavier)
- `Cargo.toml` : dépendances
- `.cargo/config.toml` : configuration du linker MinGW
- `web/` : version WebAssembly prête à servir

## Contrôles

| Action | Contrôle |
|--------|----------|
| Rotation 3D | Clic gauche + glisser |
| Translation | Shift + clic gauche + glisser |
| Zoom | Molette de la souris (ou +/-) |
| Molécule suivante/précédente | ← / → |
| Reset | R |

## Compilation bureau

```bash
cd D:\Projects\molecule3d-rust
cargo build --release
D:\Projects\molecule3d-rust\target\release\molecule3d.exe
```

## Compilation Web (WASM)

```bash
cd D:\Projects\molecule3d-rust
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
copy target\wasm32-unknown-unknown\release\molecule3d.wasm web\
cd web
python -m http.server 8080
```

Puis ouvrir `http://127.0.0.1:8080` dans un navigateur.

## Molécules incluses

Eau, dioxyde de carbone, dioxygène, dioxyde de soufre, ammoniac, méthane, éthane, propène, méthylpropane, but-1-ène, (E)-but-2-ène, (Z)-but-2-ène, cyclohexane, méthanol, éthanol, propan-1-ol, propan-2-ol, 2-méthylbutan-2-ol, 2-méthylpropan-2-ol, 2-méthylpropan-1-ol, méthanal, éthanal, propanal, propanone, butanone, acide méthanoïque, acide éthanoïque, acide propanoïque, méthanoate de méthyle, éthanoate de méthyle, méthanoate d'éthyle.
