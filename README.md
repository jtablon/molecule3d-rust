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
| Rotation 3D | Clic gauche + glisser (zone de droite) |
| Translation | Shift + clic gauche + glisser |
| Zoom | Molette de la souris (ou +/-) |
| Molécule suivante/précédente | ← / → |
| Pause / reprise de l'animation | Espace |
| Reset | R |

## Vues multi-modes de vibration

La zone de droite affiche **une molécule par mode de vibration interne**, disposées
en grille et animées simultanément. Chaque vue porte son numéro, son nom et sa
plage spectrale typique.

Le nombre de modes internes suit le comptage classique :

- molécule non linéaire : **3N − 6** modes
- molécule linéaire : **3N − 5** modes

où N est le nombre d'atomes (les 3 translations et 3 rotations rigides — 2 si
linéaire — sont retirées).

Modes représentés : élongations symétrique (νs) et asymétrique (νa),
élongation de liaison (ν), déformation angulaire (δ), et pour les molécules à
4 atomes ou plus : rocking (ρ), wagging (ω), twisting (τ), hors du plan (γ).

## Informations physiques affichées

### Géométrie

| Grandeur | Définition |
|---|---|
| angle X–Y–Z | angle entre deux liaisons partant du même atome |
| plan molécule / écran | angle entre la normale du plan moléculaire (moindres carrés) et l'axe de visée |
| longueur de liaison | distance interatomique en pm |

### Spectroscopie infrarouge (élongations)

Modèle harmonique de Hooke appliqué à chaque liaison :

$$\tilde{\nu} = \frac{1}{2\pi c}\sqrt{\frac{k}{\mu}}$$

avec :

- $\tilde{\nu}$ : nombre d'onde (cm⁻¹)
- $k$ : constante de force de la liaison (N·m⁻¹)
- $\mu = \dfrac{m_1 m_2}{m_1 + m_2}$ : masse réduite (uma)
- $c = 2{,}99792458\times10^{10}$ cm·s⁻¹

La longueur d'onde dans le vide se déduit par :

$$\lambda = \frac{1}{\tilde{\nu}}$$

et l'énergie du photon correspondant :

$$E = hc\tilde{\nu} = h\nu$$

### Rotation moléculaire

Moment d'inertie autour d'un axe passant par le centre de masse :

$$I = \sum_i m_i r_{\perp i}^{2}$$

Constante rotationnelle :

$$B = \frac{h}{8\pi^{2} I c}$$

Position des raies du spectre de rotation (approximation du rotateur rigide) :

$$\tilde{\nu}_{J\to J+1} = 2B(J+1)$$

Ordres de grandeur utilisés pour les constantes de force (N·m⁻¹) :
O–H ≈ 780, N–H ≈ 700, C–H ≈ 520, C–O ≈ 450, C=C ≈ 440, O=O ≈ 480,
liaisons lourdes ≈ 350 ; une liaison double est multipliée par ≈ 1,6.

> Ces valeurs sont des **estimations pédagogiques** destinées à situer les
> modes les uns par rapport aux autres. Un spectre réellement prédictif
> nécessiterait la matrice des constantes de force (analyse GF de Wilson)
> et un champ de force quantochimique.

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
